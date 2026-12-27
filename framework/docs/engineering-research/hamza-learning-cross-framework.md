# hamza-learning-cross-framework — أنماط قابلة للنقل من الأطر المرجعية إلى Aether

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (every pattern backed by exact source line numbers from reference frameworks)
**Source:** Deep-read of ntex-service, xitca-web, xitca-router, axum, uWebSockets source

---

## 1. ntex-service — tower-compatible Service chains (Middleware architecture)

### ما يمكن لـ Aether تعلمه

ntex-service تعرّف `Service` trait مع أربع طرق: `bind`، `call`، `ready`، `shutdown`. السلاسل (ServiceChain) تComposition عبر `and_then`، `then`، `map`، `map_err`، `apply_fn`. الـ Pipeline يمتلك الحالة (state) والخدمة معًا وينسّق الاستعداد والطلبات والإيقاف.

### الأدلة من الكود المصدري

**`C:\tmp\ntex-src\ntex-service/src/chain.rs`:**
- خطوط 37-45: `service()` تبدأ سلسلة خدمة واحدة وتعيد `ServiceChain`
- خطوط 73-83: `factory()` تبدأ سلسلة معامل (ServiceFactory)
- خطوط 133-153: `and_then()` تربط خدمة بأخرى (استجابة الخدمة الأولى تصبح طلب الثانية)
- خطوط 165-175: `then()` تربط خدمة بأخرى وتستقبل نتيجة كاملة (`Result`)
- خطوط 182-191: `map()` تُchedil الاستجابة الناجحة بدالة متزامنة
- خطوط 199-208: `map_err()` تُchedil الأخطاء من الاستدعاء والفحص عن الاستعداد
- خطوط 223-235: `readiness()` تضيف فحص استعداد مخصص للسلسلة
- خطوط 246-255: `shutdown()` تضيف رد استدعاء يُنفّذ مرة واحدة عند الإيقاف
- خطوط 267-276: `apply_fn()` تضيف دالة غير متزامنة كوسيط (middleware) على الخدمة
- خطوط 302-329: تنفذ `Service<St, Req>` مع `bind`، `call`، `ready`، `shutdown`

**`C:\tmp\ntex-src\ntex-service/src/pipeline.rs`:**
- خطوط 73-75: `Pipeline<Req, Res, Err>` يمتلك `PipelineApi` الذي يربط الخدمة بالحالة
- خطوط 94-102: `Pipeline::new(st, service)` ينشئ خط أنابيب يملك الحالة والخدمة
- خطوط 116-125: `ready()` يُعيد عندما يكون الخط جاهزًا لمعالجة الطلبات (يعيد استخدام الاستعداد الصالح wspólnie)
- خطوط 141-143: `call()` ينتظر الاستعداد ثم يُطلب الخدمة
- خطوط 189-191: `shutdown()` يضع العلامة على الإيقاف ثم ينتظر إغلاق الخدمة
- خطوط 197-199: `bind()` يُعيدbinding جديدًا للخط

### ما يمكن لـ Aether تبنيه

| الميزة في Aether اليوم | البديل من ntex | الفائدة |
|---|---|---|
| `MiddlewareEntry = Arc<dyn Fn(...)>` (type-erased) | `Service` trait مع `bind/call/ready/shutdown` | tower ecosystem interop، `poll_ready` backpressure لكل وسيط |
| wrapped middleware في `Vec<MiddlewareEntry>` | `ServiceChain` compuesta من `and_then`/`then`/`apply_fn` | تركيب وسيط من النوع الثابت (monomorphized)، إنlining، أقل كلفة ديناميكية |
| لا يوجد ready/backpressure لكل وسيط | `Pipeline::ready()` و `poll_ready()` | ضغط خلفي لكل وسيط، عدم إفراغ الطلبات عندما يكون الوسيط ممتلئًا |
| `SchedulingLayer` ك `Mutex<SchedulerEngine>` وحيد | `Pipeline` مع استعداد مشترك بين كل bindings | استعداد مشترك، لا استنزاف لكل طلب |

### قرار التصميم

**تبنّي tower-compatible `Service` trait للوسيط** في إصدار رئيسي قادم. يوفر وصولاً إلى tower-http (trace، compression، timeout، CORS) وتوافق معhyper/tonic. تغيير كاسر لواجهة الوسيط — يحتاج مسارًا للترحيل.

---

## 2. xitca-web — Zero-copy params and extractors (Performance)

### ما يمكن لـ Aether تعلمه

xitca-web تقدم `PathRef<'a>(&'a str)` — مسار مُعير (borrowed) بدون نسخ، و `PathOwn(String)` — بديل مملوك. `ParamsRef<'a>(&'a router::Params)` — مرجع لمَعلمات المسار المعارة. `LazyParams<'a, T>` — تأخير فيuzione التصغير حتى الحاجة. `Params2<'de>` هو Deserializer يستعير `&'a router::Params` — تصغير صفر النسخ من serde. `WebContext<'a, C, B>` يستعير الطلب والجسم بالمرجع (ليس بالنقل).

### الأدلة من الكود المصدري

**`C:\tmp\xitca-src/web/src/handler/types/path.rs`:**
- خط 8: `pub struct PathRef<'a>(pub &'a str);` — مسار معار بصفر نسخ
- خطوط 18-26: `FromRequest` لـ `PathRef` يرجع `PathRef(ctx.req().uri().path())` — مرجع مباشر من مسار URI
- خطوط 28-29: `pub struct PathOwn(pub String);` — بديل مملوك
- خطوط 39-46: `FromRequest` لـ `PathOwn` يُنسخ المسار إلى `String`

**`C:\tmp\xitca-src/web/src/handler/types/params.rs`:**
- خط 16: `pub struct Params<T>(pub T);` — غلاف لمعاملات من أي نوع
- خطوط 34-46: `LazyParams<'a, T>` — تأخير فيuzione التصغير، يحتفظ بـ `Params2<'a>` ويعيد التصغير عند الطلب
- خطوط 61-70: `pub struct ParamsRef<'a>(&'a router::Params);` — مرجع لمعاملات المسار (صفر نسخ)
- خطوط 72-80: `FromRequest` لـ `ParamsRef` يرجع مرجعًا مباشرًا من جسم الطلب
- خطوط 116-118: `Params2<'de>` يحتفظ بـ `&'de router::Params` — deserializer يستعير المعاملات
- خطوط 130-138: `deserialize_str` يستخدم `visitor.visit_borrowed_str(v)` —zero-copy string استعارة

**`C:\tmp\xitca-src/web/src/context.rs`:**
- خط 15: `pub struct WebContext<'a, C = (), B = RequestBody>` — سياق يستعير الطلب والجسم بالمرجع
- خط 22: `pub(crate) fn new(req: &'a mut WebRequest<()>, body: &'a mut RefCell<B>, ctx: &'a C)`
- خط 75: `pub async fn extract<'r, T>(&'r self) -> Result<T, T::Error> where T: FromRequest<'r, Self>`
- خط 84: `pub fn state(&self) -> &C` — حالة معارة بالمرجع، ليس نسخًا

**`C:\tmp\xitca-src/router/src/params.rs`:**
- خطوط 12-16: `pub struct Param { key: SmallStr, value: SmallStr }` — SmallStr للتخزين المضمن دون كومة للسلاسل القصيرة
- خطوط 47-50: `pub struct Params { inner: Vec<Param> }` — قائمة المعاملات
- خطوط 72-78: `pub fn get(&self, key) -> Option<&str>` — يعيد `&str` معار (صفر نسخ)
- خطوط 172-192: `ParamStr(SmallStr)` مع Deref إلى `str` — العائد من `into_iter` معار

### ما يمكن لـ Aether تبنيه

| الميزة في Aether اليوم | البديل من xitca | الفائدة |
|---|---|---|
| `HashMap<String,String>` للمعاملات (نسخ لكل طلب) | `ParamsRef<'a>` + `&str` معارة | صفر نسخ للمعاملات للقراءة فقط |
| `Path<T>` يُنسخ إلى `HashMap` ثم يُ_deserialize | `PathRef<'a>` + `LazyParams` | مسار معار، تصغير متأخر عند الحاجة فقط |
| `RequestContext` يمتلك `params: HashMap<String,String>` | `WebContext` يستعير `&WebRequest` | नहीं داعي لامتلاك الطلب بالكامل لكل مستخرج |

### قرار التصميم

**دمج** — تقديم `Params<'req>` معار (`&str`) للمعاملات読-only مع الحفاظ على `HashMap<String,String>` للمتعاملين الذين يحتاجون Eigentum. اتبع نمط xitca للصفر نسخ.

---

## 3. axum — Handler → tower Service + Handler arity macros (DX + Middleware)

### ما يمكن لـ Aether تعلمه

axum تعرّف `Handler<T, S>` trait مع associated type `Future`. `HandlerService<H, T, S>` يحول Handler إلى tower `Service`. `Handler::with_state()` و `into_service()` تحوّله إلى tower Service للتوافق مع tower middleware. معامل النوع `T` هو حيلة لتجاوز قواعد الاتساق (coherence) تسمح بتنفيذ blanket على دوال بعدد مختلف من المعاملات.

### الأدلة من الكود المصدري

**`C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\handler/mod.rs`:**
- خط 148: `pub trait Handler<T, S>: Clone + Send + Sync + Sized + 'static` مع `type Future`
- خطوط 138-144: `T` هو حيلة لقواعد الاتساق، تسمح بتنفيذ دوال بعدد مختلف من الوسائط
- خط 62: `pub use self::service::HandlerService;` — المحول إلى tower Service

**`C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\handler/service.rs`:**
- خطوط 22-26: `pub struct HandlerService<H, T, S> { handler: H, state: S, _marker: PhantomData<fn() -> T> }`
- خطوط 63-65: `into_make_service()` يحول إلى `IntoMakeService` للخدمة مع tower
- خط 55: `use tower_service::Service;` — التوافق المباشر مع tower

### ما يمكن لـ Aether تبنيه

| الميزة في Aether اليوم | البديل من axum | الفائدة |
|---|---|---|
| `Handler` trait handwritten حتى 4 معاملات فقط | `Handler<T, S>` مع `T` coherence workaround + macros | معاملات غير محدودة (حتى 16 في axum)، توليد 매كرو |
| `HandlerEntry = Arc<dyn Fn>` type-erased | `HandlerService` يحول Handler إلى tower `Service` | توافق tower middleware، 인lining، monitor per-service |
| وسطاء مخصصون (`Arc<dyn Fn>`) | tower `Layer` + `Service` | tower-http (trace، compression، timeout، CORS) |

### قرار التصميم

**تبنّي** توليد 매كرو لـ `Handler` حتى 16 معامل (مقتبس من axum)، وتحويل `Handler` إلى tower `Service` للوسيط في إصدار رئيسي قادم.

---

## 4. uWebSockets — PreparedMessage pre-compression (WebSocket performance)

### ما يمكن لـ Aether تعلمه

uWebSockets تقدم `PreparedMessage` — رسالة مضغوطة مسبقًا تُعاد استخدامها للبث (broadcast). تُ Prepared مرة واحدة وتُرسل عدة مرات دون إعادة ضغط. كل حلقة (Loop) لكل خيط مع قوائم تأجيل (defer queues).

### الأدلة من الكود المصدري

**`C:\tmp\uwebsockets-src/src/Loop.h`:**
- خطوط 30-35: 
```cpp
struct PreparedMessage {
    std::string originalMessage, compressedMessage;
    bool compressed;
    int opCode;
};
```
- خط 120: `PreparedMessage prepareMessage(std::string_view message, int opCode, bool compress = true)` — تُحضّر الرسالة مرة واحدة

**`C:\tmp\uwebsockets-src/src/WebSocket.h`:**
- خط 105: `SendStatus sendPrepared(PreparedMessage &preparedMessage)` — تُرسل الرسالة المجهزة مسبقًا

### ما يمكن لـ Aether تبنيه

| الميزة في Aether اليوم | البديل من uWebSockets | الفائدة |
|---|---|---|
| تخصيص `max_message_bytes + max_frame_bytes + 16KiB` لكل جلسة WS | `PreparedMessage` — ضغط مرة واحدة، إعادة استخدام للبث | أقل وحدة معالَجة (CPU) للبث، أكثر كومة (نسخ مضغوطة مسبقًا) |
| عدم وجود ضغط مسبق للرسائل WS | `prepareMessage()` يضغط مرة واحدة | انخفاض CPU في حالات البث الكثيرة |

### قرار التصميم

**تبنّي** للسيناريوهات البث فقط (broadcast). تنازلي — المسار الحالي لا يتغير. انخفاض CPU للبث، زيادة ذاكرة (نسخ مضغوطة مسبقًا).

---

## 5. Xitca-router — SmallStr params + zero-copy `&str` get

### ما يمكن لـ Aether تعلمه

xitca-router تستخدم `SmallStr` لمفاتيح وقيم المعاملات — تخزين مضمن دون كومة للسلاسل القصيرة. `Params::get()` يعيد `Option<&str>` معار (صفر نسخ). `ParamStr` ينفذ Deref إلى `str`.

### الأدلة من الكود المصدري

**`C:\tmp\xitca-src/router/src/params.rs`:**
- خطوط 12-16: `pub struct Param { key: SmallStr, value: SmallStr }`
- خطوط 72-78: `pub fn get(&self, key: impl AsRef<str>) -> Option<&str>` — يعيد `&str` معار
- خطوط 172-192: `ParamStr(SmallStr)` مع `impl Deref<Target = str>`

### قرار التصميم

**تبنّي** `SmallStr` أو `&str` معار لمعاملات المسار في Aether — réduit التخصيص لكل طلب للمعاملات القصيرة.

---

## 6. Drogan/Trantor — Event loop thread pool (C++ reference)

### ما يمكن لـ Aether تعلمه

Drogon تستخدم `trantor::EventLoopThreadPool` مع عدد محدد من الخيوط. تفصل دورة حياة الاتصال عن منطق التطبيق بوضوح.

### قرار التصميم

**ملاحظة فقط** — Aether تستخدم Tokio بالفعل وتوفر نفس الفوائد. لا تغيير ضروري، لكن يمكن توثيق حدود الوحدات بوضوح أكبر (مثل Oat++).

---

## 7. Facil.io — fiobj refcounted objects (C reference)

### ما يمكن لـ Aether تعلمه

facil.io 0.7.x تستخدم `fiobj` — كائنات مرجعية العدّ (reference-counted) في C لأجسام HTTP، JSON، والسلاسل. Aether تستخدم بالفعل `Bytes` (مرجعي العدّ) و `Arc` — نفس النمط مع ضمانات آمان Rust.

### قرار التصميم

**تأكيد design موجود** — لا تغيير ضروري. facil.io تؤكد أن نمط المخازن المرجعية العداد هو تصميم سليم.

---

## جدول الأنماط القابلة للنقل (الأولوية)

| # | النمط | المصدر | الفائدة المتوقعة | التعقيد | كاسر؟ | first step |
|---|---|---|---|---|---|---|
| 1 | Zero-copy `Params<'req>` مع `&str` | xitca-router, xitca-web | صفر نسخ للمعاملات読-only | متوسط | لا | أضف `Params<'req>` إلى جانب `HashMap` |
| 2 | `PathRef<'a>` + `LazyParams` | xitca-web | مسار معار، تصغير متأخر | متوسط | لا | أضف `PathRef` مستخرج |
| 3 | tower `Service` للوسيط | ntex-service, axum | توافق tower، backpressure لكل وسيط | مرتفع | نعم | عرّف `Service` trait للوسيط |
| 4 | Handler arity macros حتى 16 | axum | معاملات غير محدودة، DX أفضل | متوسط | لا | أضف 매كرو لـ `Handler` |
| 5 | `PreparedMessage` WS pre-compression | uWebSockets | انخفاض CPU للبث | متوسط | لا | أضف خيار ضغط مسبق للبث فقط |
| 6 | `SmallStr` للمعاملات القصيرة | xitca-router | أقل تخصيص لكل طلب | منخفض | لا | استبدل `String` بـ `SmallStr` في `Param` |
| 7 | `WebContext` يستعير الطلب بالجسم | xitca-web | لا داعي لامتلاك الطلب لكل مستخرج | متوسط | لا | عرّف `WebContext<'a, C, B>` |

---

## مستندات مرتبطة

- [hamza-findings-aether-confirmed.md](hamza-findings-aether-confirmed.md) — نتائج Aether المؤكدة من الكود المصدري
- [hamza-findings-cross-framework-insights.md](hamza-findings-cross-framework-insights.md) — رؤى عبر الأطر (السابق، استنتاجي)
- [hamza-recommendations-alternative-designs.md](hamza-recommendations-alternative-designs.md) — التصاميم البديلة
- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md) — خارطة التحسين
