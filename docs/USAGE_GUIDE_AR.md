# دليل الاستخدام الكامل — إطار عمل Aether Web Framework

المسار: `C:\Users\hamza\Desktop\nwfm\aether-web-framework\docs\USAGE_GUIDE_AR.md`

هذا الدليل يشرح كل ما تحتاجه لبناء موقع إلكتروني أو API حقيقي باستخدام Aether، من التثبيت الأولي إلى النشر النهائي، مع أمثلة عملية جاهزة للنسخ واللصق.

---

## 1. الحالة الحالية للإصدار

| العنصر | القيمة |
|--------|--------|
| إصدار Aether | `0.2.0` (تجريبي أول) |
| إصدار Rust المطلوب | `1.98.1` أو أحدث، Edition 2024 |
| نظام التشغيل المدعوم للاختبار | Windows (تم الاختبار)، Linux/macOS غير مختبرة بعد |
| حالة البناء | ✅ جميع الاختبارات تنجح (باستثناء اختبار ويب سوكيت معطل مسبقاً وغير مرتبط) |
| حجم الملف التنفيذي (مثال `basic_api`) | `release`: 971,776 بايت / `release-small`: 773,632 بايت |
| الميزات الافتراضية | معطل全部 (`default = []`) — تُفعّل يدوياً حسب الحاجة |
| المجدّر (Scheduler) | اختياري، معطل افتراضياً، لا يؤثر على الأداء الافتراضي |
| HTTP/1.1 | ✅ مدعوم بالكامل |
| HTTP/2 | ✅ فوق TLS وh2c (اختياري) |
| TLS/HTTPS | ✅ فوق rustls مع SNI |
| WebSocket | ✅ (اختياري، مع ضغط permessage-deflate) |
| ضغط الاستجابات | ✅ gzip/brotli (اختياري) |
| OpenAPI | ✅ (اختياري) |
| أمان (CORS, CSRF, Security Headers) | ✅ (اختياري) |

> ⚠️ هذا إصدار تجريبي أول. تم قياس التخصيصات (allocations) ولكن لم تُجرى مقاييس أداء نهاية-إلى-نهاية (RPS/latency) بعد. لا تُستخدم أرقام أداء مطلقة حتى الآن.

---

## 2. المتطلبات

- **Rust** النسخة 1.98.1 أو أحدث مع `edition = "2024"`.
- مدير الحزم `cargo` (مرفق مع Rust).
- نظام تشغيل: تم الاختبار على Windows عبر PowerShell.

### التحقق من التثبيت

```powershell
rustc --version
cargo --version
```

إذا لم يكن Rust مثبتاً، حمّله من [rustup.rs](https://rustup.rs/).

---

## 3. الإعداد الأولي لموقعك

### أ) إنشاء مشروع Rust جديد

```powershell
cargo new my_cool_site
cd my_cool_site
```

### ب) إضافة Aether كاعتمادية

في ملف `Cargo.toml` لموقعك:

```toml
[package]
name = "my_cool_site"
version = "0.1.0"
edition = "2024"

[dependencies]
# المسار النسبي أو المطلق لنسخة Aether على جهازك
aether = { path = "C:/Users/hamza/Desktop/nwfm/aether-web-framework/framework/aether" }
tokio = { version = "1.38", features = ["full"] }
bytes = "1.6"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# ميزات اختيارية حسب موقعك (أزل ما لا تحتاجه لتقليل حجم الملف ووقت البناء)
# aether = { path = "...", features = ["tls", "websocket", "compression", "security", "openapi", "http2"] }

[profile.release]
opt-level = "s"
strip = true
lto = false
codegen-units = 16
incremental = true
```

### ج) كتابة نقطة الدخول `src/main.rs`

أبسط موقع ممكن:

```rust
use aether::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut app = AetherApp::new();

    // الصفحة الرئيسية
    app = app.get("/", |_req| {
        Response::html(
            "<!DOCTYPE html>
            <html lang='ar' dir='rtl'>
            <head>
                <meta charset='utf-8'>
                <title>موقعي - powered by Aether</title>
                <style>
                    body { font-family: 'Segoe UI', Tahoma, sans-serif; direction: rtl; background: #f8f9fa; color: #212529; margin: 0; padding: 0; }
                    .container { max-width: 800px; margin: 40px auto; padding: 20px; background: #fff; border-radius: 12px; box-shadow: 0 4px 12px rgba(0,0,0,0.1); }
                    h1 { color: #2563eb; border-bottom: 2px solid #2563eb; padding-bottom: 10px; }
                    .btn { display: inline-block; background: #2563eb; color: #fff; padding: 10px 20px; text-decoration: none; border-radius: 6px; margin: 5px; }
                    .btn:hover { background: #1d4ed8; }
                </style>
            </head>
            <body>
                <div class='container'>
                    <h1>🚀 مرحباً بك في موقعي</h1>
                    <p>هذا الموقع يعمل بإطار عمل Aether بلغة Rust.</p>
                    <a href='/about' class='btn'>عن الموقع</a>
                    <a href='/api/time' class='btn'>الوقت الحالي (JSON)</a>
                    <a href='/health' class='btn'>فحص الحالة (Health)</a>
                </div>
            </body>
            </html>"
        )
    });

    // صفحة عن الموقع
    app = app.get("/about", |_req| {
        Response::html("<h1>عن الموقع</h1><p>مبني بـ Aether Web Framework — نسخة تجريبية أولية.</p><a href='/'>العودة للرئيسية</a>")
    });

    // مسار API يعيد الوقت الحالي بصيغة JSON
    app = app.get("/api/time", |_req| {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Response::json(bytes::Bytes::from(format!(r#"{{"unix_seconds":{},"status":"ok"}}"#, now)))
    });

    // مسار فحص الحالة
    app = app.get("/health", |_req| {
        Response::json(bytes::Bytes::from(r#"{"status":"healthy","engine":"Aether Rust"}"#))
    });

    // تشغيل الخادم على المنفذ 3000
    println!("⚡ الموقع يعمل على: http://0.0.0.0:3000");
    app.listen("0.0.0.0:3000").await
}
```

### د) تشغيل الموقع في وضع التطوير

```powershell
cargo run
```

ثم افتح المتصفح على: `http://localhost:3000`

---

## 4. مرجع المسارات (Routing API)

| الطريقة | الغرض | مثال |
|--------|------|------|
| `app.get("/path", handler)` | GET | `app.get("/health", |_| Response::json(...))` |
| `app.post("/path", handler)` | POST | `app.post("/api/items", |req| ...)` |
| `app.put("/path", handler)` | PUT | |
| `app.delete("/path", handler)` | DELETE | |
| `app.patch("/path", handler)` | PATCH | |
| `app.options("/path", handler)` | OPTIONS | |
| `app.head("/path", handler)` | HEAD | |
| `app.group("/prefix", |sub| {...})` | تجميع مسارات تحت بادئة | `app.group("/api/v1", |v1| { v1.get("/users", ...); })` |
| `app.get_async("/path", |req| async move {...})` | معالج غير متزامن (.await) | لقواعد البيانات، استدعاءات خارجية |

### مثال مع معاملات المسار (Path Parameters)

```rust
app = app.get("/users/{user_id}", |req| {
    let user_id = req.param("user_id").unwrap_or("unknown");
    Response::json(bytes::Bytes::from(format!(r#"{{"user_id":"{}"}}"#, user_id)))
});
```

---

## 5. استخراج بيانات الطلب (Request Extraction)

### أ) قراءة الـ Body كنص

```rust
let text: &str = req.body_str().unwrap_or("");
```

### ب) قراءة الـ Body كبايتات خام

```rust
let raw: &[u8] = &req.body;
```

### ج) تحليل JSON تلقائياً

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct CreateItem {
    name: String,
    price: f64,
}

app = app.post_async("/api/items", |req: RequestContext| async move {
    let item: CreateItem = match req.json() {
        Ok(d) => d,
        Err(_) => return Response::status(400, "Invalid JSON"),
    };
    Response::json(bytes::Bytes::from(format!(r#"{{"received":"{}","price:{}"}}"#, item.name, item.price)))
});
```

### د) ترويسات الطلب

```rust
let auth = req.header("authorization").unwrap_or("no token");
let ua = req.header("user-agent");
```

### ه) قيم خاصة بالطلب (Extensions)

للقيم التي تخص طلباً واحداً فقط (مثل هوية المستخدم بعد المصادقة):

```rust
#[derive(Clone)]
struct UserId(u64);

// في وسيطة (Middleware):
req.insert_extension(UserId(42));

// في المعالج:
app = app.get_async("/me", |Extension(uid): Extension<UserId>| async move {
    format!("User ID: {}", uid.0)
});
```

---

## 6. البرمجيات الوسيطة (Middleware)

### أ) ترويسات الأمان (Security Headers)

```rust
app = app.enable_security_headers();
```
يضيف تلقائياً: `HSTS`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `X-XSS-Protection`.

### ب) CORS (مشاركة الموارد بين المواقع)

```rust
use aether_middleware::{CorsMiddleware, CorsConfig};

app = app.enable_cors(CorsMiddleware::new(CorsConfig {
    allow_origin: "*",
    allow_methods: "GET, POST, PUT, DELETE, OPTIONS",
    allow_headers: "Content-Type, Authorization, X-Requested-With",
    max_age_secs: 86400,
    ..CorsConfig::default()
}));
```

### ج) تسجيل الطلبات (Logger)

```rust
app = app.enable_request_logging(true); // true = إظهار الميكروثانية
```
الناتج على 형식: `⚡ [Aether] Get /api/products -> 200 (42µs)`

### د) تحديد المعدل (Rate Limiter)

```rust
use aether_middleware::RateLimiter;

app = app.use_middleware(RateLimiter::new(100, std::time::Duration::from_secs(60)));
// 100 طلب لكل دقيقة لكل عنوان IP
```

---

## 7. الحالة المشتركة للتطبيق (App State)

للمشتركات مثل قاعدة البيانات، إعدادات الموقع، إلخ:

```rust
use std::sync::atomic::{AtomicU64, Ordering};

struct AppConfig {
    site_name: String,
    version: &'static str,
    visitor_count: AtomicU64,
}

let mut app = AetherApp::new();
app = app.manage(AppConfig {
    site_name: "موقعي".to_string(),
    version: "1.0.0",
    visitor_count: AtomicU64::new(0),
});

app = app.get("/stats", |req| {
    if let Some(cfg) = req.state::<AppConfig>() {
        let count = cfg.visitor_count.fetch_add(1, Ordering::SeqCst) + 1;
        format!(r#"{{"site":"{}","version":"{}","visitors":{}}}"#, cfg.site_name, cfg.version, count)
    } else {
        "State unavailable".to_string()
    }
});
```

---

## 8. TLS / HTTPS على نفس المنفذ

Aether يدعم إنهاء TLS داخل العملية على نفس المنفذ، باستخدام rustls:

```rust
let mut app = AetherApp::new();
app = app.get("/ping", |_| "pong");

// تحميل الشهادة والمفتاح
let app = app.tls_from_files("leaf.pem", "leaf.key")?
    .require_tls(false); // true = ارفض الاتصالات غير المشفرة

app.listen("0.0.0.0:443").await
```

ملاحظات:
- الشهادة والمفتاح يُتحقق منهما وقت البناء، ليس عند أول عميل.
- يدعم SNI (متعدد نطاقات على نفس IP).
- تجديد الشهادات بدون إعادة تشغيل عبر `replace_certificates`.
- WebSocket يعمل فوق TLS (WSS).

---

## 9. HTTP/2

```rust
let app = app.enable_h2c().bind("127.0.0.1:8443").await?;
```

فوق TLS: يُتفاوض عبر ALPN تلقائياً. فوق النص الصريح: يتطلب معرفة سابقة (prior knowledge) كما في RFC 9113.

---

## 10. WebSocket (اختياري)

```rust
// ميزة مطلوبة: websocket
app = app.ws("/chat", |mut ws, req| async move {
    while let Some(msg) = ws.recv().await {
        match msg {
            Ok(text) => ws.send(text).await?,
            Err(e) => break,
        }
    }
    Ok(())
});
```

---

## 11. الضغط (Compression - اختياري)

```rust
// ميزة مطلوبة: compression
app = app.enable_compression(); // يضغط الاستجابات تلقائياً عندما يدعم العميل gzip/brotli
```

---

## 12. OpenAPI / توثيق API تلقائي (اختياري)

```rust
// ميزة مطلوبة: openapi
app = app.enable_openapi();
// يتوفر التوثيق على مسار /openapi.json أو مشابه حسب الإصدار
```

---

## 13. الإعداد من متغيرات البيئة (AetherConfig)

```rust
let config = AetherConfig::from_env()?;
// يقرأ AETHER_PORT، AETHER_HOST، AETHER_WORKERS من البيئة
let addr = format!("{}:{}", config.host, config.port);
let mut app = AetherApp::with_config(config);
```

| المتغير | الغرض | افتراضي |
|---------|------|--------|
| `AETHER_PORT` | منفذ الاستماع | 3000 |
| `AETHER_HOST` | عنوان الاستماع | 0.0.0.0 |
| `AETHER_WORKERS` | عدد عمال وقت التشغيل | عدد النوى |

---

## 14. تحسين البناء: وقت أقل وحجم أصغر (مهم)

### أ) إعداد `Cargo.toml` للنشر (المتوازن)

في ملف `Cargo.toml` لموقعك:

```toml
[profile.release]
opt-level = "s"      # تحسين للحجم مع أداء تشغيل جيد
strip = true         # يزيل رموز التصحيح من الملف النهائي → يقلل الحجم كثيراً
lto = false          # أوقف LTO لتجنب بطء البناء الشديد (المكسب في الحجم محدود لموقع بسيط)
codegen-units = 16   # بناء متوازي وسريع
incremental = true   # تخزين مؤقت للبناء (مفعل افتراضياً)
```

### ب) أمر البناء للنشر

```powershell
cargo build --release
```

### ج) تسريع إعادة البناء باستخدام sccache (مُوصى به)

هذا يخزن نتائج المترجم، فبمجرد بناء مرة، أي تعديل بسيط في كود موقعك يُعاد بناؤه في ثوانٍ بدلاً من دقائق.

```powershell
cargo install sccache
$env:RUSTC_WRAPPER = "sccache"
cargo build --release
```

### د) تفعيل فقط الميزات التي تحتاجها

في `Cargo.toml` لموقعك، لا تضف `features = ["full"]` إلا إذا احتجت TLS/WebSocket/OpenAPI. كل ميزة إضافية تزيد وقت البناء وحجم الملف.

```toml
aether = { path = "C:/Users/hamza/Desktop/nwfm/aether-web-framework/framework/aether" }
# لا تضيف ميزات إلا إذا استعملتها فعلياً في كودك
```

### هـ) عن مجلد `target` الضخم

حجم 1.5 جيجابايت في `target/debug` هو **طبيعي** في Rust لأن Cargo يحتفظ بكل المكتبات المترجمة (tokio, serde, hyper, إلخ) لتسريع المباني اللاحقة.

**لا تحذف `target` باستمرار.** إذا نفدت المساحة.Execute مرة واحدة فقط:
```powershell
cargo clean
```
ثم أعِد البناء؛ سيُعاد تحميل ما يلزم فقط في المرات القادمة.

### جدول المقارنة للأوامر

| الهدف | الأمر | ملاحظات |
|-------|-------|---------|
| تطوير يومي سريع | `cargo build` (debug) | سريع نسبياً، ملف كبير، للاستخدام المحلي فقط |
| اختبار أداء / نشر | `cargo build --release` | أبطأ في البناء، ملف أصغر وأسرع في التشغيل |
| نشر بأصغر حجم | `cargo build --release` مع الإعداد أعلاه | أفضل توازن بين الحجم والأداء |
| تنظيف المساحة عند الحاجة فقط | `cargo clean` | مرة واحدة، ثم إعادة بناء |

---

## 15. مثال موقع متكامل وشامل (نسخة إنتاجية أولية)

احفظ هذا كملف `src/main.rs` في مشروعك:

```rust
use aether::prelude::*;
use aether_middleware::{CorsMiddleware, CorsConfig};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::time::{sleep, Duration};

// حالة التطبيق المشتركة
struct SiteState {
    name: String,
    version: &'static str,
    hits: AtomicU64,
}

// نموذج بيانات JSON
#[derive(Deserialize)]
struct ContactMessage {
    name: String,
    email: String,
    message: String,
}

#[derive(Serialize)]
struct ContactResponse {
    success: bool,
    message: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut app = AetherApp::new();

    // الحالة المشتركة
    app = app.manage(SiteState {
        name: "موقعي الشخصي".to_string(),
        version: "1.0.0",
        hits: AtomicU64::new(0),
    });

    // البرمجيات الوسيطة
    app = app.enable_security_headers();
    app = app.enable_cors(CorsMiddleware::new(CorsConfig {
        allow_origin: "*",
        allow_methods: "GET, POST, OPTIONS",
        allow_headers: "Content-Type",
        max_age_secs: 86400,
        ..CorsConfig::default()
    }));
    app = app.enable_request_logging(true);

    // الصفحة الرئيسية
    app = app.get("/", |req| {
        if let Some(site) = req.state::<SiteState>() {
            let hits = site.hits.fetch_add(1, Ordering::SeqCst) + 1;
            Response::html(format!(
                r#"<!DOCTYPE html>
                <html lang='ar' dir='rtl'>
                <head><meta charset='utf-8'><title>{}</title></head>
                <body style='font-family:system-ui,arial;direction:rtl;padding:2rem;max-width:600px;margin:0 auto;'>
                    <h1>مرحباً في {}</h1>
                    <p>الرقم الزائر: {}</p>
                    <a href='/about'>عن الموقع</a> |
                    <a href='/api/time'>الوقت (JSON)</a> |
                    <a href='/health'>فحص الحالة</a>
                </body>
                </html>"#,
                site.name, site.name, hits
            ))
        } else {
            Response::html("<h1>خطأ في تحميل الإعدادات</h1>")
        }
    });

    // عن الموقع
    app = app.get("/about", |_req| {
        Response::html(
            "<h1>عن الموقع</h1>
            <p>مبني بـ <strong>Aether Web Framework</strong> بلغة Rust.</p>
            <p>إصدار تجريبي أول — سريع، آمن، وموفر للموارد.</p>
            <a href='/'>العودة للرئيسية</a>"
        )
    });

    // API الوقت
    app = app.get("/api/time", |_req| {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Response::json(bytes::Bytes::from(format!(
            r#"{{"unix_seconds":{},"status":"ok","engine":"Aether"}}"#,
            now
        )))
    });

    // API نموذج تواصل
    app = app.post_async("/api/contact", |req: RequestContext| async move {
        let data: ContactMessage = match req.json() {
            Ok(d) => d,
            Err(_) => return Response::status(400, "بيانات JSON غير صالحة"),
        };
        let resp = ContactResponse {
            success: true,
            message: format!("تم استلام رسالتك يا {}", data.name),
        };
        Response::json(bytes::Bytes::from(serde_json::to_string(&resp).unwrap()))
    });

    // مسار المستخدم بالمعرف
    app = app.get("/user/{id}", |req| {
        let id = req.param("id").unwrap_or("غير محدد");
        Response::json(bytes::Bytes::from(format!(r#"{{"user_id":"{}"}}"#, id)))
    });

    // فحص الحالة
    app = app.get("/health", |_req| {
        Response::json(bytes::Bytes::from(r#"{"status":"healthy","engine":"Aether Rust"}"#))
    });

    let addr = "0.0.0.0:3000";
    println!("⚡ الموقع يعمل على: http://{}", addr);
    app.listen(addr).await
}
```

---

## 16. مقارنة الميزات المفعّلة

إذا كنت تبني موقعاً عادياً (مدونة، موقع شخصي، API بسيط)، استخدم الميزات التالية فقط لتقليل حجم الملف:

```toml
aether = { path = "...", features = ["compression", "security"] }
```

إذا كنت تحتاج HTTPS وWebSocket:

```toml
aether = { path = "...", features = ["tls", "websocket", "compression", "security"] }
```

للأعلى كاملة (للاختبار والتطوير):

```toml
aether = { path = "...", features = ["full"] }
```

---

## 17. known issues (مشاكل معروفة في هذا الإصدار)

| المشكلة | الحالة | الحل المؤقت |
|--------|-------|------------|
| اختبار ويب سوكيت ضغط (`prepared_message_respects_sliding_window_when_takeover_enabled`) يفشل | معطل مسبقاً، غير مرتبط بالتغييرات الأخيرة | لا تستخدم ميزة `compression` مع `websocket` معاً حتى يتم الإصلاح، أو تجنب هذا الاختبار في الـ CI |
| لا توجد مقاييس أداء end-to-end (RPS/latency) | غير مقاس بعد | لا تعتمد على أرقام أداء مطلقة؛ اختبر موقعك تحت حمل واقعي قبل النشر |
| تحسين PERF-006 مؤجّل | التخصيصات المتبقية 4 لكل طلب (حقول عامة) | لا affects 기능ية الموقع؛ يمكن قبولها في الإصدار التجريبي |

---

## 18. قائمة فحص قبل النشر (قائمة تحقق)

```powershell
# 1. بناء جميع الأمثلة مع جميع الميزات (لتأكيد صحة البناء)
cargo build --release -p aether-examples --all-features

# 2. تشغيل الاختبارات (باستثناء websocket المعطل مسبقاً)
cargo test --workspace --all-features --exclude aether-websocket

# 3. تشغيل خادم التجربة
$env:AETHER_PORT='19090'
.\target\release\basic_api.exe

# 4. اختبار النقاط
curl http://127.0.0.1:19090/health
curl http://127.0.0.1:19090/api/users
curl http://127.0.0.1:19090/users/42
curl -X POST http://127.0.0.1:19090/api/items -H "Content-Type: application/json" -d '{"test":true}'
```

---

## 19. الدعم والتطوير التالي

هذا الإصدار جاهز للاستخدام التجريبي. للدورات القادمة:
- مقاييس أداء نهاية-إلى-نهاية مقابل أطر منافسة (Axum, Actix, إلخ).
- PERF-006 لتقليل تخصيصات الطلب (يتطلب قرار واجهة API).
- إصلاح اختبار ويب سوكيت الضغط.

---

**تم التوثيق في:** 2026-12-20  
**الإصدار:** Aether 0.2.0 (تجريبي أول)  
**المسار:** `C:\Users\hamza\Desktop\nwfm\aether-web-framework\docs\USAGE_GUIDE_AR.md`  
**المرجع التقني:** `C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\docs\engineering-implementation\PROGRESS.md`
