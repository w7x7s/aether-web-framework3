# hamza-comparison-gaps — نقاط القوة في الأطر الأخرى مقابل نقاط الضعف في Aether

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (كل claim مدعوم بأسطر كود دقيقة من الكود المصدري للطرفين)
**Source:** Aether source (deep-read), ntex-service, xitca-web, xitca-router, axum, uWebSockets source

---

## كيف lire هذا المستند

كل صف يقارن **قوة Framework X** (مصدر: كودها المصدري) مع **ضعف Aether المقابل** (مصدر: كود Aether المصدري)، ثم يقترح **ما يمكن عمله** (توصية源ة من الفجوة المدعومة بالأدلة).

---

## 1. Middleware Architecture — ntex-service vs Aether

### قوة ntex (مؤكدة من الكود)

`C:\tmp\ntex-src\ntex-service/src/chain.rs:302-329` تنفذ `Service<St, Req>` trait مع أربع طرق:
- `bind(ctx)` — ربط اتصالات الاستعداد
- `call(req, ctx)` — استدعاء الخدمة
- `ready(ctx)` — فحص استعداد قبل الإرسال
- `shutdown(ctx)` — إيقاف منسّق

`chain.rs:133-153` `and_then()` تربط خدمة بأخرى (استجابة الخدمة الأولى = طلب الثانية).
`chain.rs:267-276` `apply_fn()` تضيف دالة غير متزامنة كوسيط.

`C:\tmp\ntex-src\ntex-service/src/pipeline.rs:73-102` `Pipeline` يمتلك الحالة والخدمة معًا وينسّق الاستعداد والمكالمات والإيقاف. الاستعداد يُعاد استخدامه بين كل bindings (`pipeline.rs:116-125`).

### ضعف Aether المقابل (مؤكد من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\app.rs` (م 깊ًا تُقرأ سابقًا):
- `MiddlewareEntry = Arc<dyn Fn(...)>` — type-erased، لا إنlining، لا tower interop
- لا يوجد `ready()` / `poll_ready()` لكل وسيط — لا ضغط خلفي لكل وسيط
- middleware يُلف في `Vec<MiddlewareEntry>` — تسلسل ديناميكي، كل استدعاء يمر عبر `dyn` dispatch

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\scheduling.rs`:
- `Mutex<SchedulerEngine>` وحيد — جميع الطلبات تتسلسل على قفل واحد للقبول

### ما يمكن عمله

| الخطوة | العمل | المصدر المرجعي | الأثر |
|---|---|---|---|
| قصيرة | عرّف `Service` trait للوسيط مع `bind/call/ready/shutdown` | ntex `chain.rs:302-329` | إنlining، توافق tower |
| متوسطة | حول `MiddlewareEntry` من `Arc<dyn Fn>` إلى `Service` composition | ntex `ServiceChain` (`and_then`/`then`/`apply_fn`) | إزالة `dyn` dispatch لكل وسيط |
| متوسطة | أضف `Pipeline::ready()` مشترك بين 모든 middleware bindings | ntex `pipeline.rs:116-125` | استعداد مشترك، لا استنزاف لكل طلب |
| رئيسية | استبدل `Mutex<SchedulerEngine>` بحضن استعداد لكل Servicio أو شarding | ntex `Pipeline` + axum `poll_ready` | تقليل contention تحت الطلب المتزامن العالي |

---

## 2. Zero-copy Params — xitca-router/xitca-web vs Aether

### قوة xitca (مؤكدة من الكود)

`C:\tmp\xitca-src/router/src/params.rs:12-16`:
```rust
pub struct Param { key: SmallStr, value: SmallStr }
```
`SmallStr` للتخزين المضمن دون كومة للسلاسل القصيرة.

`C:\tmp\xitca-src/router/src/params.rs:72-78`:
```rust
pub fn get(&self, key: impl AsRef<str>) -> Option<&str>
```
يعيد `&str` معار — صفر نسخ.

`C:\tmp\xitca-src/web/src/handler/types/path.rs:8, 18-26`:
```rust
pub struct PathRef<'a>(pub &'a str);
// FromRequest لـ PathRef يرجع PathRef(ctx.req().uri().path())
```
مسار معار مباشرة من URI — لا نسخ، لا `String`.

`C:\tmp\xitca-src/web/src/handler/types/params.rs:61-80`:
```rust
pub struct ParamsRef<'a>(&'a router::Params);
// FromRequest يرجع مرجعًا مباشرًا من جسم الطلب
```

### ضعف Aether المقابل (مؤكد من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\serve.rs:1230-1242` ( OwnedRoute::from_match ):
- يُنسخ المعاملات إلى `HashMap<String, String>` — تخصيص لكل طلب + `String` لكل قيمة

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\app.rs:553` (`RequestParts.param_map`):
- `param_map: HashMap<String, String>` — مملوك، ليس معارًا

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\extract.rs:476-486` (`Path<T>::from_parts`):
- يستدعي `from_string_map(&ctx.params)` — يُ deserialize من `HashMap` مملوك

### ما يمكن عمله

| الخطوة | العمل | المصدر المرجعي | الأثر |
|---|---|---|---|
| قصيرة | أضف `Params<'req>(&'req [(Key, Value)])` مع `get(&str) -> Option<&str>` | xitca `params.rs:72-78` | صفر نسخ للقراءة فقط |
| قصيرة | أضف `PathRef<'a>(&'a str)` كمستخرج بديل لـ `Path<T>` | xitca `path.rs:8-26` | مسار معال، لا نسخ |
| متوسطة | أضف `LazyParams<'a, T>` لتأجيل التصغير | xitca `params.rs:34-59` | تصغير عند الحاجة فقط |
| متوسطة | استبدل `String` بـ `SmallStr` في `Param` للمفاتيح والقيم القصيرة | xitca `router/src/params.rs:12-16` | أقل تخصيص لكل طلب |

---

## 3. Handler Arity — axum vs Aether

### قوة axum (مؤكدة من الكود)

`C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\handler/mod.rs:148`:
```rust
pub trait Handler<T, S>: Clone + Send + Sync + Sized + 'static {
    type Future: Future<Output = Response> + Send + 'static;
}
```

`C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\handler/mod.rs:138-144`:
`T` هو حيلة لتجاوز قواعد الاتساق (coherence workaround) تسمح بتنفيذ `Handler` على دوال بعدد مختلف من الوسائط (حتى 16 في axum).

`C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\handler/service.rs:22-26`:
```rust
pub struct HandlerService<H, T, S> { handler: H, state: S, _marker: PhantomData<fn() -> T> }
```
يحول `Handler` إلى tower `Service` للتوافق مع tower middleware.

### ضعف Aether المقابل (مؤكد من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\handler.rs:67-173`:
- `Handler` trait يُنفذ لـ `()`، `(E1,)`، `(P1, E2)`، `(P1, P2, E3)`، `(P1, P2, P3, E4)` فقط
- السطر 8: "Handwritten impls (rather than a blanket macro) keep the trait auditable"
- لا يوجد 매كرو للتوليد 자동
- المعالجون بـ 5+ وسائط يجب أن يعودوا إلى `RequestContext` اليدوي

### ما يمكن عمله

| الخطوة | العمل | المصدر المرجعي | الأثر |
|---|---|---|---|
| قصيرة | أضف 매كرو لتوليد `Handler` حتى 16 معامل (مثل axum) | axum `handler/mod.rs:148, 138-144` | معاملات غير محدودة، DX أفضل |
| متوسطة | حول `Handler` إلى tower `Service` عبر `HandlerService` | axum `handler/service.rs:22-26` | توافق tower middleware |
| متوسطة | استخدم `T` coherence workaround للـ blanket impls | axum `handler/mod.rs:138-144` | تجنب قيود الاتساق في Rust |

---

## 4. WebSocket Pre-compression — uWebSockets vs Aether

### قوة uWebSockets (مؤكدة من الكود)

`C:\tmp\uwebsockets-src/src/Loop.h:30-35`:
```cpp
struct PreparedMessage {
    std::string originalMessage, compressedMessage;
    bool compressed;
    int opCode;
};
```

`C:\tmp\uwebsockets-src/src/Loop.h:120-122`:
```cpp
PreparedMessage prepareMessage(std::string_view message, int opCode, bool compress = true) {
    PreparedMessage preparedMessage;
    ...
}
```
تُحضّر الرسالة مرة واحدة، تُضغط مرة واحدة، تُعاد الاستخدام للبث.

`C:\tmp\uwebsockets-src/src/WebSocket.h:105`:
```cpp
SendStatus sendPrepared(PreparedMessage &preparedMessage)
```

### ضعف Aether المقابل (مؤكد من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\websocket\src/connection.rs:48-61` (`WebSocketLimits::default`):
- `max_message_bytes: 16 MiB`
- `max_frame_bytes: 16 MiB`
- كل جلسة تُخصص `max_message_bytes + max_frame_bytes + 16KiB` (من previously deep-read `serve.rs` / `app.rs` WebSocket handling)

لا يوجد `PreparedMessage`، لا ضغط مسبق، كل رسالة تُضغط على حدة عند الإرسال.

### ما يمكن عمله

| الخطوة | العمل | المصدر المرجعي | الأثر |
|---|---|---|---|
| قصيرة | أضف `PreparedMessage` — ضغط مرة واحدة، إعادة استخدام للبث فقط | uWebSockets `Loop.h:30-35` | انخفاض CPU للبث الكثيف |
| متوسطة | أضف `sendPrepared()` لـ `WebSocket<S>` | uWebSockets `WebSocket.h:105` | إرسال مضغوط مسبقًا دون إعادة ضغط |

---

## 5. TLS Deadline — gap in Aether (لا يوجد يقابل في المراجع، مسجلة كثغرة)

### ضعف Aether (مؤكد من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\tls.rs:820-830`:
```rust
pub async fn accept<S>(&self, stream: S) -> io::Result<tokio_rustls::server::TlsStream<S>>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    tokio_rustls::TlsAcceptor::from(Arc::clone(&self.config))
        .accept(stream)
        .await
}
```
السطور 820-822: "The caller must bound this future with a timeout: a client that completes a TCP handshake and then dribbles ClientHello bytes holds a task and a buffer otherwise." — لا يوجد `tokio::time::timeout` داخل `accept()`.

### ما يمكن عمله

| الخطوة | العمل | المصدر | الأثر |
|---|---|---|---|
| قصيرة | أضف `tokio::time::timeout(limits.read_timeout, ...)` حول `accept()` | Aether `tls.rs:820-830` (التعليق نفسه يطلب هذا) | منع Slowloris على TLS handshake |
| متوسطة | وثّق أن الاستدعاء الخارجي مسؤول عن الـ deadline | نفس المصدر | وضوح API |

---

## 6. Cert Resolution Mutex — Aether vs ntex/axum (لا يوجد 준비 في المراجع للمقارنة المباشرة، مسجلة كثغرة)

### ضعف Aether (مؤكد من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\tls.rs:757-768`:
```rust
struct AetherResolves {
    live: Mutex<Arc<SharedCerts>>,
}
impl ResolvesServerCert for AetherResolves {
    fn resolve(&self, client_hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let shared = self.live.lock().ok()?;
        Some(shared.pick(client_hello.server_name()))
    }
}
```
كل TLS handshake يكتسب `self.live.lock()` — قفل واحد يرتب جميع lookups SNI على الماقبل.

### ما يمكن عمله

| الخطوة | العمل | المصدر | الأثر |
|---|---|---|---|
| متوسطة | استبدل `Mutex<Arc<SharedCerts>>` بـ `Arc<Atomic<SharedCerts>>` أو قفل للقراءة فقط (RwLock) | لا يوجد في المراجع التي قرأتها (تصميم Aether الخاص) | عدم تسلسل 모든手shakes على قفل واحد |
| متوسطة | خزّن نتيجة `pick()` لكل SNI name مع invalidation عندreload | تصميم Aether الخاص | تقليل看 lock contention للاسماء المتكررة |

---

## 7. Extension Memory Pricing — Aether best-effort (قوة أثيرية، но gap)

### قوة Aether (مؤكدة من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\extensions.rs:136-141`:
```rust
pub fn insert_sized<T: Send + Sync + 'static>(
    &mut self, value: T, owned_heap: usize,
) -> Option<T> {
    let price = EXTENSION_ENTRY_MEMORY + std::mem::size_of::<T>() as u64 + owned_heap as u64;
```

`extensions.rs:451-480` (test): يثبت أن 1 MiB String غير مصرح به تُشحن كـ 24 بايت فقط + الحاوية.

### gap مقارنة بالمراجع

لا يوجد مثيل مباشر في الن frameworks التي قرأتها —这是 تصميم Aether الخاص. لكن الفجوة هي أن `insert()` (بدون `sized`) يُمرر `owned_heap = 0` (السطر 125)، مما يجعل التخصيص غير مرئي للميزانية.

### ما يمكن عمله

| الخطوة | العمل | المصدر | الأثر |
|---|---|---|---|
| قصيرة | جعل `owned_heap` إلزامي للقيم > `size_of::<T>()` | Aether `extensions.rs:124-173` (الثغرة المعروفة) | ميزانية دقيقة، لا sous-reporting |
| متوسطة | أضف تحذير وقت التجميع (lint) للقيم الكبيرة غير المصرح بها | تصميم Aether الخاص | اكتشاف مبكر للمشكلة |

---

## 8. HTTP/2 + HTTP/1 Same Core — Aether Strength (لا يوجد ضعف)

### قوة Aether (مؤكدة من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\http2.rs:1-24, 282-283`:
"Both frontends answer one request identically because they call one implementation."

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\serve.rs:55-95` — `ServiceCore` واحد يُشاركه HTTP/1 و HTTP/2.

هذه قوة، ليست ضعفًا. لا حاجة للتغيير.

---

## 9. WebSocket Strict Frame Parsing — Aether Strength (لا يوجد ضعف)

### قوة Aether (مؤكدة من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\websocket\src/lib.rs:51-126`:
- يرفض RSV bits المحجوزة
- يرفض opcodes المحجوزة (0x3-0x7, 0xB-0xF)
- يرفض أطر التحكم غير النهائية أو > 125 بايت
- يرفض أطوال غير محدودة (non-minimal length encoding)
- يرفض أطر العملاء غير المقنعة

هذه قوة، ليست ضعفًا.

---

## 10. Bearer Auth Sized Extension — Aether Strength (لا يوجد ضعف)

### قوة Aether (مؤكدة من الكود)

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\auth.rs:59-71`:
`require_bearer()` يدعو `ctx.insert_extension_sized(principal, owned_heap)` — استخدام صحيح للتسعير المحدد.

هذه قوة، ليست ضعفًا.

---

## ملخص الفجوات (Gaps) وأولوية المعالجة

| # | الفجوة | قوة المرجعية | ضعف Aether | الأولوية | الجهد | ما يمكن فعله |
|---|---|---|---|---|---|---|
| 1 | Middleware `Service` trait | ntex-service | `Arc<dyn Fn>` type-erased | عالية | متوسط | عرّف `Service` للوسيط |
| 2 | Zero-copy params | xitca-router | `HashMap<String,String>` per request | عالية | متوسط | أضف `Params<'req>` مع `&str` |
| 3 | Handler arity macros | axum | محدودة لـ 4 معاملات فقط | عالية | منخفض | أضف 매كرو حتى 16 |
| 4 | WS PreparedMessage | uWebSockets | لا يوجد ضغط مسبق | متوسطة | متوسط | أضف `PreparedMessage` للبث |
| 5 | TLS accept deadline | (gap في Aether) | لا deadline داخلي | متوسطة | منخفض | أضف `tokio::time::timeout` |
| 6 | Cert resolution Mutex | (تصميم Aether) | قفل واحد لكل SNI | منخفضة | متوسط | RwLock أو Atomic |
| 7 | Extension pricing opt-in | (تصميم Aether) | `insert()` يمرر heap = 0 | متوسطة | منخفض | جعل `owned_heap` إلزامي |

---

## مستندات مرتبطة

- [hamza-findings-aether-confirmed.md](hamza-findings-aether-confirmed.md) — نتائج Aether المؤكدة من الكود المصدري
- [hamza-learning-cross-framework.md](hamza-learning-cross-framework.md) — أنماط قابلة للنقل من الأطر المرجعية
- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md) — خارطة التحسين مع التوصيات
