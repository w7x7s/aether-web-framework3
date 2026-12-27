# 07. الحدود، المهلات، والأمان ضد هجمات الـ DoS (Limits & Slowloris Mitigation)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/07_limits_and_dos_mitigation.md`
- role: docs / kind: markdown / status: live
- size: 9.2 KiB, 128 line(s), sha256 `6babb0e1d9f6`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- لحماية الخادم من هجمات استنزاف الموارد (Resource Exhaustion) والاتصالات المعلقة، يوفر Aether هيكل `ServerLimits` مع تطبيق فعلي على مستوى المقابس (Sockets). - `docs/07_limits_and_dos_mitigation.md:3`

## Headings

- # 07. الحدود، المهلات، والأمان ضد هجمات الـ DoS (Limits & Slowloris Mitigation)
- ## 1. بنية `ServerLimits`
- ## 2. آليات الحماية المطبقة
- ### 1. الحماية من هجمات Slowloris (Read Timeout):
- ### 2. الحماية من بطء العميل (Write Timeout):
- ### 3. سقف الاتصالات المتزامنة (Connection Limiting via Semaphore):
- ### 4. التحكم الصارم بأحجام الذاكرة:

## Key lines (verbatim)

- [number] إذا تجاوزت الترويسات 8 KB، يتم الرد بـ `431 Request Header Fields Too Large`. هناك حدّان مطبَّقان ولا يجوز قراءة أحدهما مكان الآخر: - `docs/07_limits_and_dos_mitigation.md:109`
- [number] الفرق بينهما هو الترويسات (framing): جسم chunked مقطّع بقطع من بايت واحد يكلّف 6 بايت أسلاك مقابل كل بايت محتوى، لذلك أقصى محتوى ينفّذه حدّ الأسلاك على الإعدادات الافتراضية هو **350,879 بايت** (350,880 تُرفض) — أي **16.7 %** من الـ 2 MB المعلنة. هذا مقاس وليس محسوباً: `a_chunked_upload_crosses_the_connection_budget_on_its_wire_bytes` (`framework/tests/tests/http_e2e.rs`) يقدّم الطرفين على المقبس ويرفض نصفهما، ويتحرّك إذا تحرّك الحارس. رفع بـ `Content-Length` لا يرى هذا الفرق لأن إطاره ثابت. - `docs/07_limits_and_dos_mitigation.md:123`

## Decision coverage (verbatim)

### 07. الحدود، المهلات، والأمان ضد هجمات الـ DoS (Limits & Slowloris Mitigation) - `docs/07_limits_and_dos_mitigation.md:1`

لحماية الخادم من هجمات استنزاف الموارد (Resource Exhaustion) والاتصالات المعلقة، يوفر Aether هيكل `ServerLimits` مع تطبيق فعلي على مستوى المقابس (Sockets). - `docs/07_limits_and_dos_mitigation.md:3`

### 1. بنية `ServerLimits` - `docs/07_limits_and_dos_mitigation.md:7`

```rust
pub struct ServerLimits {
    pub max_header_bytes: usize,     // الحد الأقصى لحجم الترويسات (افتراضياً 8 KB)
    pub max_body_bytes: usize,       // الحد الأقصى لحجم جسم الطلب المفكوك (افتراضياً 2 MB) —
                                     // وHTTP/1.1 يرفض أولاً على بايتات الأسلاك (§4)
    pub max_headers_count: usize,    // الحد الأقصى لعدد الترويسات (افتراضياً 100)
    pub max_concurrent_streams: u32, // أقصى عدد تدفقات HTTP/2 متزامنة لكل اتصال (افتراضياً 100)
    pub max_connections: usize,      // الحد الأقصى للاتصالات المتزامنة (افتراضياً 10,000)
    pub read_timeout: Duration,      // مهلة قراءة حزمة TCP (افتراضياً 5 ثوانٍ)
    pub write_timeout: Duration,     // مهلة كتابة الاستجابة (افتراضياً 10 ثوانٍ)
    pub keep_alive_timeout: Duration,// مهلة الحفاظ على الاتصال (افتراضياً 60 ثانية)
    pub request_timeout: Duration,   // مهلة تنفيذ المعالج (افتراضياً 30 ثانية)
    pub receive_timeout: Duration,   // مهلة استقبال الطلب كاملاً — ترويسة+جسم — على الواجهتين (افتراضياً 30 ثانية)
    pub tls_handshake_timeout: Duration, // مهلة إتمام مصافحة TLS (افتراضياً 10 ثوانٍ)
}
```

- source: `docs/07_limits_and_dos_mitigation.md:9`

### 1. الحماية من هجمات Slowloris (Read Timeout): - `docs/07_limits_and_dos_mitigation.md:30`

يتم تغليف كل عملية قراءة بمهلة زمنية. الجسم أدناه من `framework/aether/src/app.rs:3376`
(مع حذف التعليق): المهلة ليست ثابتاً واحداً — مقبس لم يُستلم منه طلب كامل بعد يخضع
لـ`read_timeout` مقتطعاً بما تبقّى من ميزانية الاستقبال، ومقبس فارغ بين طلبَي keep-alive
يخضع لـ`keep_alive_timeout`: - `docs/07_limits_and_dos_mitigation.md:31`

(الفرع الأخير مبسَّط: في المصدر يُفحص سقف البافر أولاً عند `app.rs:3435-3448` ثم يُضمّ المخزون بعد
خدمة الطلب عند `app.rs:3169`.)
إذا حاول المهاجم فتح اتصال وإرسال بايت واحد كل دقيقة لإبقاء المقبس مفتوحاً، فإن انتظار القراءة
الواحدة لا يتجاوز `read_timeout` (5 ثوانٍ افتراضياً)، ويُقتطع منه ما تبقّى من ميزانية الاستقبال؛
فالطلب الذي بدأ وصوله ولم يكتمل يُجاب بـ`408` ويُغلق الاتصال، وتُحرَّر الموارد. - `docs/07_limits_and_dos_mitigation.md:67`

وفوق مهلة القراءة المفردة، تُقيَّد مرحلة الاستقبال كاملةً (الترويسة والجسم معاً) بـ`receive_timeout`،
وهو **مستقل** عن `request_timeout` الذي يقيس تنفيذ المعالج فقط: رفعٌ بطيء لكن مشروع لا يُرفض إلا
بتجاوز ميزانية الاستقبال، ومعالج بطيء لا يُمدَّد له وقت الاستقبال. والانتظار لا يتجاوز الأقصر من
`read_timeout` وما تبقّى من الميزانية، فالطلب الذي بدأ وصوله ثم توقف — ترويسة ناقصة، أو جسم لم
يبدأ، أو جسم توقف في منتصفه، أو جسم chunked توقف قبل ختامه — يُجاب بـ`408` ويُغلق الاتصال،
وينتهي جسم التدفّق المتوقف على HTTP/2 بالمهلة نفسها. أما مقبس keep-alive خامل بين طلبين فلا
طلب له يُجاب، فيُغلق صامتًا وهو الفرق الوحيد بين الحالتين. يثبت الفصل
اختباران: `slow_trickle_receives_408_within_the_total_receive_deadline` و
`a_slow_upload_is_not_bounded_by_the_handler_timeout`؛ وتثبت حدود الميزانية هذه ثلاثة اختبارات:
`a_request_that_stops_arriving_is_answered_408_by_the_receive_budget` و
`a_stopped_body_waits_no_longer_than_the_budget_it_started_with` و
`an_idle_keep_alive_connection_is_closed_without_an_answer`. - `docs/07_limits_and_dos_mitigation.md:73`

### 2. الحماية من بطء العميل (Write Timeout): - `docs/07_limits_and_dos_mitigation.md:86`

يتم تغليف كتابة الاستجابة أيضاً بمهلة `write_timeout` لمنع العميل البطيء من احتجاز الـ Worker Task. - `docs/07_limits_and_dos_mitigation.md:87`

### 3. سقف الاتصالات المتزامنة (Connection Limiting via Semaphore): - `docs/07_limits_and_dos_mitigation.md:89`

يتم تقييد حلقة الاستقبال `accept()` بـ `tokio::sync::Semaphore`. كما في
`framework/aether/src/app.rs:2585-2592`، الطلب على الـ permit داخل `select!` منافسٍ بإشارة
الإيقاف، وفشل الـ acquire يُنهي حلقة القبول ولا يفشل الخدمة بـ `unwrap`: - `docs/07_limits_and_dos_mitigation.md:90`

يمنع هذا فتح أكثر من `max_connections` (10,000 افتراضياً) مما يحمي من هجمات الـ File Descriptor Exhaustion. - `docs/07_limits_and_dos_mitigation.md:106`

### 4. التحكم الصارم بأحجام الذاكرة: - `docs/07_limits_and_dos_mitigation.md:108`

إذا تجاوزت الترويسات 8 KB، يتم الرد بـ `431 Request Header Fields Too Large`.
هناك حدّان مطبَّقان ولا يجوز قراءة أحدهما مكان الآخر: - `docs/07_limits_and_dos_mitigation.md:109`

- **المفكوك (decoded):** المحلّل يفحص حجم الجسم بعد فك الترميز ضد `max_body_bytes` (2 MB
  افتراضياً) — للـ chunked التراكمي (`framework/http/src/parser.rs:1067`، `:1084`)، وللـ DATA على
  HTTP/2 (`framework/aether/src/http2.rs:893`). أما `Content-Length` المعلن فيُرفض ضد السقف الذي
  يسمّيه المنفذ: المسارات المخزَّنة (buffered) تفحصه ضد `max_body_bytes`
  (`framework/http/src/parser.rs:465`)، ومنفذ البثّ لا يفرض سقفاً عند قراءة الـ head لأن السقف
  قرارٌ يُعرف بعد التوجيه، فيطبّق المسار `max_stream_body_bytes` (64 MB افتراضياً) قبل الإرسال. - `docs/07_limits_and_dos_mitigation.md:111`

- **الأسلاك (wire):** HTTP/1.1 يرفض قبل ذلك بمجرد أن يتجاوز عدد البايتات التي استلمها المقبس
  مجموع الحدّين: `conn_buf.len() + n > max_header_bytes + max_body_bytes` = 2,105,344
  (`framework/aether/src/app.rs:3435-3448`) فيُجاب `413` مع `Connection: close` ويُغلق الاتصال قبل
  أن يكبر البافر أكثر. هذا هو الحدّ الذي يحمي الذاكرة، لأن البايتات على الأسلاك والإسخة المفكوكة
  كلاهما مقيم في الطلب حتى يكتمل. - `docs/07_limits_and_dos_mitigation.md:117`

الفرق بينهما هو الترويسات (framing): جسم chunked مقطّع بقطع من بايت واحد يكلّف 6 بايت أسلاك
مقابل كل بايت محتوى، لذلك أقصى محتوى ينفّذه حدّ الأسلاك على الإعدادات الافتراضية هو **350,879
بايت** (350,880 تُرفض) — أي **16.7 %** من الـ 2 MB المعلنة. هذا مقاس وليس محسوباً:
`a_chunked_upload_crosses_the_connection_budget_on_its_wire_bytes`
(`framework/tests/tests/http_e2e.rs`) يقدّم الطرفين على المقبس ويرفض نصفهما، ويتحرّك إذا تحرّك
الحارس. رفع بـ `Content-Length` لا يرى هذا الفرق لأن إطاره ثابت. - `docs/07_limits_and_dos_mitigation.md:123`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 07. الحدود، المهلات، والأمان ضد هجمات الـ DoS (Limits & Slowloris Mitigation) | 1 | 1 |
| 1. بنية `ServerLimits` | 7 | 16 |
| 2. آليات الحماية المطبقة | 28 | 0 |
| 1. الحماية من هجمات Slowloris (Read Timeout): | 30 | 21 |
| 2. الحماية من بطء العميل (Write Timeout): | 86 | 1 |
| 3. سقف الاتصالات المتزامنة (Connection Limiting via Semaphore): | 89 | 4 |
| 4. التحكم الصارم بأحجام الذاكرة: | 108 | 19 |

per-file cap: 577 quoted decision lines

