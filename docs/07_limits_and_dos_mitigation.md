# 07. الحدود، المهلات، والأمان ضد هجمات الـ DoS (Limits & Slowloris Mitigation)

لحماية الخادم من هجمات استنزاف الموارد (Resource Exhaustion) والاتصالات المعلقة، يوفر Aether هيكل `ServerLimits` مع تطبيق فعلي على مستوى المقابس (Sockets).

---

## 1. بنية `ServerLimits`

```rust
pub struct ServerLimits {
    pub max_header_bytes: usize,     // الحد الأقصى لحجم الترويسات (افتراضياً 8 KB)
    pub max_body_bytes: usize,       // الحد الأقصى لحجم جسم الطلب (افتراضياً 2 MB)
    pub max_headers_count: usize,    // الحد الأقصى لعدد الترويسات (افتراضياً 100)
    pub max_concurrent_streams: u32, // أقصى عدد تدفقات HTTP/2 متزامنة لكل اتصال (افتراضياً 100)
    pub max_connections: usize,      // الحد الأقصى للاتصالات المتزامنة (افتراضياً 10,000)
    pub read_timeout: Duration,      // مهلة قراءة حزمة TCP (افتراضياً 5 ثوانٍ)
    pub write_timeout: Duration,     // مهلة كتابة الاستجابة (افتراضياً 10 ثوانٍ)
    pub keep_alive_timeout: Duration,// مهلة الحفاظ على الاتصال (افتراضياً 60 ثانية)
    pub request_timeout: Duration,   // مهلة تنفيذ المعالج (افتراضياً 30 ثانية)
    pub tls_handshake_timeout: Duration, // مهلة إتمام مصافحة TLS (افتراضياً 10 ثوانٍ)
}
```

---

## 2. آليات الحماية المطبقة

### 1. الحماية من هجمات Slowloris (Read Timeout):
يتم تغليف كل عملية قراءة بمهلة زمنية. الجسم أدناه من `framework/aether/src/app.rs:1936-1951`
(مع حذف التعليق): المهلة ليست ثابتاً واحداً — مقبس لم يُستلم منه طلب كامل بعد يخضع
لـ`read_timeout`، ومقبس فارغ بين طلبَي keep-alive يخضع لـ`keep_alive_timeout`:

```rust
let read_limit = if recv_started.is_some() || !served_any {
    limits_clone.read_timeout
} else {
    limits_clone.keep_alive_timeout
};
let read_result = tokio::select! {
    biased;
    _ = conn_shutdown.changed() => break,
    r = tokio::time::timeout(
        read_limit,
        stream.read(&mut temp_buf),
    ) => r,
};

match read_result {
    Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break, // إغلاق من العميل أو انتهاء المهلة
    Ok(Ok(n)) => { conn_buf.extend_from_slice(&temp_buf[..n]); /* ... */ }
}
```
(الفرع الأخير مبسَّط: في المصدر يُفحص سقف البافر أولاً عند `app.rs:1954` ثم يُضمّ المخزون عند
`app.rs:1969`.)
إذا حاول المهاجم فتح اتصال وإرسال بايت واحد كل دقيقة لإبقاء المقبس مفتوحاً، يتم إسقاط الاتصال فور
انتهاء `read_timeout` (5 ثوانٍ افتراضياً) وتحرير الموارد.

### 2. الحماية من بطء العميل (Write Timeout):
يتم تغليف كتابة الاستجابة أيضاً بمهلة `write_timeout` لمنع العميل البطيء من احتجاز الـ Worker Task.

### 3. سقف الاتصالات المتزامنة (Connection Limiting via Semaphore):
يتم تقييد حلقة الاستقبال `accept()` بـ `tokio::sync::Semaphore`. كما في
`framework/aether/src/app.rs:1377-1384`، الطلب على الـ permit داخل `select!` منافسٍ بإشارة
الإيقاف، وفشل الـ acquire يُنهي حلقة القبول ولا يفشل الخدمة بـ `unwrap`:

```rust
let permit = tokio::select! {
    biased;
    _ = shutdown_rx.changed() => break,
    p = conn_semaphore.clone().acquire_owned() => match p {
        Ok(p) => p,
        Err(_) => break,
    },
};
// يتم تمرير الـ permit لداخل الـ tokio task
// عند إغلاق الاتصال أو انتهائه، يتحرر الـ permit تلقائياً عبر Drop
```
يمنع هذا فتح أكثر من `max_connections` (10,000 افتراضياً) مما يحمي من هجمات الـ File Descriptor Exhaustion.

### 4. التحكم الصارم بأحجام الذاكرة:
إذا تجاوزت الترويسات 8 KB، يتم الرد بـ `431 Request Header Fields Too Large`.  
إذا تجاوز الجسم 2 MB، يتم الرد بـ `413 Payload Too Large`.
السقف المحسوب على المقبس هو مجموعهما: `conn_buf.len() + n > max_header_bytes + max_body_bytes`
(`app.rs:1953`) فيُجاب `413` مع `Connection: close` ويُغلق الاتصال قبل أن يكبر البافر أكثر.
