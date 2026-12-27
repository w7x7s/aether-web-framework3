# hamza-learning-cross-framework — أنماط قابلة للنقل من الأطر المرجعية إلى Aether

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-learning-cross-framework.md`
- role: framework-docs / kind: markdown / status: live
- size: 15.6 KiB, 230 line(s), sha256 `392d37cb4198`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED (every pattern backed by exact source line numbers from reference frameworks) **Source:** Deep-read of ntex-service, xitca-web, xitca-router, axum, uWebSockets source - `framework/docs/engineering-research/hamza-learning-cross-framework.md:3`

## Headings

- ### ما يمكن لـ Aether تبنيه
- ### قرار التصميم
- ## 5. Xitca-router — SmallStr params + zero-copy `&str` get
- ### ما يمكن لـ Aether تعلمه
- ### الأدلة من الكود المصدري
- ### قرار التصميم
- ## 6. Drogan/Trantor — Event loop thread pool (C++ reference)
- ### ما يمكن لـ Aether تعلمه
- ### قرار التصميم
- ## 7. Facil.io — fiobj refcounted objects (C reference)
- ### ما يمكن لـ Aether تعلمه
- ### قرار التصميم
- ## جدول الأنماط القابلة للنقل (الأولوية)
- ## مستندات مرتبطة

## Decision coverage (verbatim)

### hamza-learning-cross-framework — أنماط قابلة للنقل من الأطر المرجعية إلى Aether - `framework/docs/engineering-research/hamza-learning-cross-framework.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (every pattern backed by exact source line numbers from reference frameworks)
**Source:** Deep-read of ntex-service, xitca-web, xitca-router, axum, uWebSockets source - `framework/docs/engineering-research/hamza-learning-cross-framework.md:3`

### ما يمكن لـ Aether تعلمه - `framework/docs/engineering-research/hamza-learning-cross-framework.md:12`

ntex-service تعرّف `Service` trait مع أربع طرق: `bind`، `call`، `ready`، `shutdown`. السلاسل (ServiceChain) تComposition عبر `and_then`، `then`، `map`، `map_err`، `apply_fn`. الـ Pipeline يمتلك الحالة (state) والخدمة معًا وينسّق الاستعداد والطلبات والإيقاف. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:14`

### الأدلة من الكود المصدري - `framework/docs/engineering-research/hamza-learning-cross-framework.md:16`

- خطوط 37-45: `service()` تبدأ سلسلة خدمة واحدة وتعيد `ServiceChain` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:19`

- خطوط 73-83: `factory()` تبدأ سلسلة معامل (ServiceFactory) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:20`

- خطوط 133-153: `and_then()` تربط خدمة بأخرى (استجابة الخدمة الأولى تصبح طلب الثانية) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:21`

- خطوط 165-175: `then()` تربط خدمة بأخرى وتستقبل نتيجة كاملة (`Result`) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:22`

- خطوط 182-191: `map()` تُchedil الاستجابة الناجحة بدالة متزامنة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:23`

- خطوط 199-208: `map_err()` تُchedil الأخطاء من الاستدعاء والفحص عن الاستعداد - `framework/docs/engineering-research/hamza-learning-cross-framework.md:24`

- خطوط 223-235: `readiness()` تضيف فحص استعداد مخصص للسلسلة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:25`

- خطوط 246-255: `shutdown()` تضيف رد استدعاء يُنفّذ مرة واحدة عند الإيقاف - `framework/docs/engineering-research/hamza-learning-cross-framework.md:26`

- خطوط 267-276: `apply_fn()` تضيف دالة غير متزامنة كوسيط (middleware) على الخدمة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:27`

- خطوط 302-329: تنفذ `Service<St, Req>` مع `bind`، `call`، `ready`، `shutdown` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:28`

**`C:\tmp\ntex-src\ntex-service/src/pipeline.rs`:** - `framework/docs/engineering-research/hamza-learning-cross-framework.md:30`

- خطوط 73-75: `Pipeline<Req, Res, Err>` يمتلك `PipelineApi` الذي يربط الخدمة بالحالة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:31`

- خطوط 94-102: `Pipeline::new(st, service)` ينشئ خط أنابيب يملك الحالة والخدمة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:32`

- خطوط 116-125: `ready()` يُعيد عندما يكون الخط جاهزًا لمعالجة الطلبات (يعيد استخدام الاستعداد الصالح wspólnie) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:33`

- خطوط 141-143: `call()` ينتظر الاستعداد ثم يُطلب الخدمة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:34`

- خطوط 189-191: `shutdown()` يضع العلامة على الإيقاف ثم ينتظر إغلاق الخدمة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:35`

- خطوط 197-199: `bind()` يُعيدbinding جديدًا للخط - `framework/docs/engineering-research/hamza-learning-cross-framework.md:36`

### قرار التصميم - `framework/docs/engineering-research/hamza-learning-cross-framework.md:47`

**تبنّي tower-compatible `Service` trait للوسيط** في إصدار رئيسي قادم. يوفر وصولاً إلى tower-http (trace، compression، timeout، CORS) وتوافق معhyper/tonic. تغيير كاسر لواجهة الوسيط — يحتاج مسارًا للترحيل. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:49`

### ما يمكن لـ Aether تعلمه - `framework/docs/engineering-research/hamza-learning-cross-framework.md:55`

xitca-web تقدم `PathRef<'a>(&'a str)` — مسار مُعير (borrowed) بدون نسخ، و `PathOwn(String)` — بديل مملوك. `ParamsRef<'a>(&'a router::Params)` — مرجع لمَعلمات المسار المعارة. `LazyParams<'a, T>` — تأخير فيuzione التصغير حتى الحاجة. `Params2<'de>` هو Deserializer يستعير `&'a router::Params` — تصغير صفر النسخ من serde. `WebContext<'a, C, B>` يستعير الطلب والجسم بالمرجع (ليس بالنقل). - `framework/docs/engineering-research/hamza-learning-cross-framework.md:57`

### الأدلة من الكود المصدري - `framework/docs/engineering-research/hamza-learning-cross-framework.md:59`

- خط 8: `pub struct PathRef<'a>(pub &'a str);` — مسار معار بصفر نسخ - `framework/docs/engineering-research/hamza-learning-cross-framework.md:62`

- خطوط 18-26: `FromRequest` لـ `PathRef` يرجع `PathRef(ctx.req().uri().path())` — مرجع مباشر من مسار URI - `framework/docs/engineering-research/hamza-learning-cross-framework.md:63`

- خطوط 28-29: `pub struct PathOwn(pub String);` — بديل مملوك - `framework/docs/engineering-research/hamza-learning-cross-framework.md:64`

- خطوط 39-46: `FromRequest` لـ `PathOwn` يُنسخ المسار إلى `String` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:65`

- خط 16: `pub struct Params<T>(pub T);` — غلاف لمعاملات من أي نوع - `framework/docs/engineering-research/hamza-learning-cross-framework.md:68`

- خطوط 34-46: `LazyParams<'a, T>` — تأخير فيuzione التصغير، يحتفظ بـ `Params2<'a>` ويعيد التصغير عند الطلب - `framework/docs/engineering-research/hamza-learning-cross-framework.md:69`

- خطوط 61-70: `pub struct ParamsRef<'a>(&'a router::Params);` — مرجع لمعاملات المسار (صفر نسخ) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:70`

- خطوط 72-80: `FromRequest` لـ `ParamsRef` يرجع مرجعًا مباشرًا من جسم الطلب - `framework/docs/engineering-research/hamza-learning-cross-framework.md:71`

- خطوط 116-118: `Params2<'de>` يحتفظ بـ `&'de router::Params` — deserializer يستعير المعاملات - `framework/docs/engineering-research/hamza-learning-cross-framework.md:72`

- خطوط 130-138: `deserialize_str` يستخدم `visitor.visit_borrowed_str(v)` —zero-copy string استعارة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:73`

- خط 15: `pub struct WebContext<'a, C = (), B = RequestBody>` — سياق يستعير الطلب والجسم بالمرجع - `framework/docs/engineering-research/hamza-learning-cross-framework.md:76`

- خط 22: `pub(crate) fn new(req: &'a mut WebRequest<()>, body: &'a mut RefCell<B>, ctx: &'a C)` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:77`

- خط 75: `pub async fn extract<'r, T>(&'r self) -> Result<T, T::Error> where T: FromRequest<'r, Self>` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:78`

- خط 84: `pub fn state(&self) -> &C` — حالة معارة بالمرجع، ليس نسخًا - `framework/docs/engineering-research/hamza-learning-cross-framework.md:79`

**`C:\tmp\xitca-src/router/src/params.rs`:** - `framework/docs/engineering-research/hamza-learning-cross-framework.md:81`

- خطوط 12-16: `pub struct Param { key: SmallStr, value: SmallStr }` — SmallStr للتخزين المضمن دون كومة للسلاسل القصيرة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:82`

- خطوط 47-50: `pub struct Params { inner: Vec<Param> }` — قائمة المعاملات - `framework/docs/engineering-research/hamza-learning-cross-framework.md:83`

- خطوط 72-78: `pub fn get(&self, key) -> Option<&str>` — يعيد `&str` معار (صفر نسخ) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:84`

- خطوط 172-192: `ParamStr(SmallStr)` مع Deref إلى `str` — العائد من `into_iter` معار - `framework/docs/engineering-research/hamza-learning-cross-framework.md:85`

### قرار التصميم - `framework/docs/engineering-research/hamza-learning-cross-framework.md:95`

**دمج** — تقديم `Params<'req>` معار (`&str`) للمعاملات読-only مع الحفاظ على `HashMap<String,String>` للمتعاملين الذين يحتاجون Eigentum. اتبع نمط xitca للصفر نسخ. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:97`

### ما يمكن لـ Aether تعلمه - `framework/docs/engineering-research/hamza-learning-cross-framework.md:103`

axum تعرّف `Handler<T, S>` trait مع associated type `Future`. `HandlerService<H, T, S>` يحول Handler إلى tower `Service`. `Handler::with_state()` و `into_service()` تحوّله إلى tower Service للتوافق مع tower middleware. معامل النوع `T` هو حيلة لتجاوز قواعد الاتساق (coherence) تسمح بتنفيذ blanket على دوال بعدد مختلف من المعاملات. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:105`

### الأدلة من الكود المصدري - `framework/docs/engineering-research/hamza-learning-cross-framework.md:107`

- خط 148: `pub trait Handler<T, S>: Clone + Send + Sync + Sized + 'static` مع `type Future` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:110`

- خطوط 138-144: `T` هو حيلة لقواعد الاتساق، تسمح بتنفيذ دوال بعدد مختلف من الوسائط - `framework/docs/engineering-research/hamza-learning-cross-framework.md:111`

- خط 62: `pub use self::service::HandlerService;` — المحول إلى tower Service - `framework/docs/engineering-research/hamza-learning-cross-framework.md:112`

**`C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\handler/service.rs`:** - `framework/docs/engineering-research/hamza-learning-cross-framework.md:114`

- خطوط 22-26: `pub struct HandlerService<H, T, S> { handler: H, state: S, _marker: PhantomData<fn() -> T> }` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:115`

- خطوط 63-65: `into_make_service()` يحول إلى `IntoMakeService` للخدمة مع tower - `framework/docs/engineering-research/hamza-learning-cross-framework.md:116`

- خط 55: `use tower_service::Service;` — التوافق المباشر مع tower - `framework/docs/engineering-research/hamza-learning-cross-framework.md:117`

### قرار التصميم - `framework/docs/engineering-research/hamza-learning-cross-framework.md:127`

**تبنّي** توليد 매كرو لـ `Handler` حتى 16 معامل (مقتبس من axum)، وتحويل `Handler` إلى tower `Service` للوسيط في إصدار رئيسي قادم. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:129`

### ما يمكن لـ Aether تعلمه - `framework/docs/engineering-research/hamza-learning-cross-framework.md:135`

uWebSockets تقدم `PreparedMessage` — رسالة مضغوطة مسبقًا تُعاد استخدامها للبث (broadcast). تُ Prepared مرة واحدة وتُرسل عدة مرات دون إعادة ضغط. كل حلقة (Loop) لكل خيط مع قوائم تأجيل (defer queues). - `framework/docs/engineering-research/hamza-learning-cross-framework.md:137`

### الأدلة من الكود المصدري - `framework/docs/engineering-research/hamza-learning-cross-framework.md:139`

- خطوط 30-35: - `framework/docs/engineering-research/hamza-learning-cross-framework.md:142`

- خط 120: `PreparedMessage prepareMessage(std::string_view message, int opCode, bool compress = true)` — تُحضّر الرسالة مرة واحدة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:150`

**`C:\tmp\uwebsockets-src/src/WebSocket.h`:** - `framework/docs/engineering-research/hamza-learning-cross-framework.md:152`

- خط 105: `SendStatus sendPrepared(PreparedMessage &preparedMessage)` — تُرسل الرسالة المجهزة مسبقًا - `framework/docs/engineering-research/hamza-learning-cross-framework.md:153`

### قرار التصميم - `framework/docs/engineering-research/hamza-learning-cross-framework.md:162`

**تبنّي** للسيناريوهات البث فقط (broadcast). تنازلي — المسار الحالي لا يتغير. انخفاض CPU للبث، زيادة ذاكرة (نسخ مضغوطة مسبقًا). - `framework/docs/engineering-research/hamza-learning-cross-framework.md:164`

### ما يمكن لـ Aether تعلمه - `framework/docs/engineering-research/hamza-learning-cross-framework.md:170`

xitca-router تستخدم `SmallStr` لمفاتيح وقيم المعاملات — تخزين مضمن دون كومة للسلاسل القصيرة. `Params::get()` يعيد `Option<&str>` معار (صفر نسخ). `ParamStr` ينفذ Deref إلى `str`. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:172`

### الأدلة من الكود المصدري - `framework/docs/engineering-research/hamza-learning-cross-framework.md:174`

**`C:\tmp\xitca-src/router/src/params.rs`:** - `framework/docs/engineering-research/hamza-learning-cross-framework.md:176`

- خطوط 12-16: `pub struct Param { key: SmallStr, value: SmallStr }` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:177`

- خطوط 72-78: `pub fn get(&self, key: impl AsRef<str>) -> Option<&str>` — يعيد `&str` معار - `framework/docs/engineering-research/hamza-learning-cross-framework.md:178`

- خطوط 172-192: `ParamStr(SmallStr)` مع `impl Deref<Target = str>` - `framework/docs/engineering-research/hamza-learning-cross-framework.md:179`

### قرار التصميم - `framework/docs/engineering-research/hamza-learning-cross-framework.md:181`

**تبنّي** `SmallStr` أو `&str` معار لمعاملات المسار في Aether — réduit التخصيص لكل طلب للمعاملات القصيرة. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:183`

### ما يمكن لـ Aether تعلمه - `framework/docs/engineering-research/hamza-learning-cross-framework.md:189`

Drogon تستخدم `trantor::EventLoopThreadPool` مع عدد محدد من الخيوط. تفصل دورة حياة الاتصال عن منطق التطبيق بوضوح. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:191`

### قرار التصميم - `framework/docs/engineering-research/hamza-learning-cross-framework.md:193`

**ملاحظة فقط** — Aether تستخدم Tokio بالفعل وتوفر نفس الفوائد. لا تغيير ضروري، لكن يمكن توثيق حدود الوحدات بوضوح أكبر (مثل Oat++). - `framework/docs/engineering-research/hamza-learning-cross-framework.md:195`

### ما يمكن لـ Aether تعلمه - `framework/docs/engineering-research/hamza-learning-cross-framework.md:201`

facil.io 0.7.x تستخدم `fiobj` — كائنات مرجعية العدّ (reference-counted) في C لأجسام HTTP، JSON، والسلاسل. Aether تستخدم بالفعل `Bytes` (مرجعي العدّ) و `Arc` — نفس النمط مع ضمانات آمان Rust. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:203`

### قرار التصميم - `framework/docs/engineering-research/hamza-learning-cross-framework.md:205`

**تأكيد design موجود** — لا تغيير ضروري. facil.io تؤكد أن نمط المخازن المرجعية العداد هو تصميم سليم. - `framework/docs/engineering-research/hamza-learning-cross-framework.md:207`

### جدول الأنماط القابلة للنقل (الأولوية) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:211`

| # | النمط | المصدر | الفائدة المتوقعة | التعقيد | كاسر؟ | first step | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:213`

|---|---|---|---|---|---|---| - `framework/docs/engineering-research/hamza-learning-cross-framework.md:214`

| 1 | Zero-copy `Params<'req>` مع `&str` | xitca-router, xitca-web | صفر نسخ للمعاملات読-only | متوسط | لا | أضف `Params<'req>` إلى جانب `HashMap` | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:215`

| 2 | `PathRef<'a>` + `LazyParams` | xitca-web | مسار معار، تصغير متأخر | متوسط | لا | أضف `PathRef` مستخرج | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:216`

| 3 | tower `Service` للوسيط | ntex-service, axum | توافق tower، backpressure لكل وسيط | مرتفع | نعم | عرّف `Service` trait للوسيط | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:217`

| 4 | Handler arity macros حتى 16 | axum | معاملات غير محدودة، DX أفضل | متوسط | لا | أضف 매كرو لـ `Handler` | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:218`

| 5 | `PreparedMessage` WS pre-compression | uWebSockets | انخفاض CPU للبث | متوسط | لا | أضف خيار ضغط مسبق للبث فقط | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:219`

| 6 | `SmallStr` للمعاملات القصيرة | xitca-router | أقل تخصيص لكل طلب | منخفض | لا | استبدل `String` بـ `SmallStr` في `Param` | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:220`

| 7 | `WebContext` يستعير الطلب بالجسم | xitca-web | لا داعي لامتلاك الطلب لكل مستخرج | متوسط | لا | عرّف `WebContext<'a, C, B>` | - `framework/docs/engineering-research/hamza-learning-cross-framework.md:221`

### مستندات مرتبطة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:225`

- [hamza-findings-aether-confirmed.md](hamza-findings-aether-confirmed.md) — نتائج Aether المؤكدة من الكود المصدري - `framework/docs/engineering-research/hamza-learning-cross-framework.md:227`

- [hamza-findings-cross-framework-insights.md](hamza-findings-cross-framework-insights.md) — رؤى عبر الأطر (السابق، استنتاجي) - `framework/docs/engineering-research/hamza-learning-cross-framework.md:228`

- [hamza-recommendations-alternative-designs.md](hamza-recommendations-alternative-designs.md) — التصاميم البديلة - `framework/docs/engineering-research/hamza-learning-cross-framework.md:229`

- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md) — خارطة التحسين - `framework/docs/engineering-research/hamza-learning-cross-framework.md:230`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-learning-cross-framework — أنماط قابلة للنقل من الأطر المرجعية إلى Aether | 1 | 4 |
| 1. ntex-service — tower-compatible Service chains (Middleware architecture) | 10 | 0 |
| ما يمكن لـ Aether تعلمه | 12 | 1 |
| الأدلة من الكود المصدري | 16 | 17 |
| ما يمكن لـ Aether تبنيه | 38 | 0 |
| قرار التصميم | 47 | 1 |
| 2. xitca-web — Zero-copy params and extractors (Performance) | 53 | 0 |
| ما يمكن لـ Aether تعلمه | 55 | 1 |
| الأدلة من الكود المصدري | 59 | 19 |
| ما يمكن لـ Aether تبنيه | 87 | 0 |
| قرار التصميم | 95 | 1 |
| 3. axum — Handler → tower Service + Handler arity macros (DX + Middleware) | 101 | 0 |
| ما يمكن لـ Aether تعلمه | 103 | 1 |
| الأدلة من الكود المصدري | 107 | 7 |
| ما يمكن لـ Aether تبنيه | 119 | 0 |
| قرار التصميم | 127 | 1 |
| 4. uWebSockets — PreparedMessage pre-compression (WebSocket performance) | 133 | 0 |
| ما يمكن لـ Aether تعلمه | 135 | 1 |
| الأدلة من الكود المصدري | 139 | 4 |
| ما يمكن لـ Aether تبنيه | 155 | 0 |
| قرار التصميم | 162 | 1 |
| 5. Xitca-router — SmallStr params + zero-copy `&str` get | 168 | 0 |
| ما يمكن لـ Aether تعلمه | 170 | 1 |
| الأدلة من الكود المصدري | 174 | 4 |
| قرار التصميم | 181 | 1 |
| 6. Drogan/Trantor — Event loop thread pool (C++ reference) | 187 | 0 |
| ما يمكن لـ Aether تعلمه | 189 | 1 |
| قرار التصميم | 193 | 1 |
| 7. Facil.io — fiobj refcounted objects (C reference) | 199 | 0 |
| ما يمكن لـ Aether تعلمه | 201 | 1 |
| قرار التصميم | 205 | 1 |
| جدول الأنماط القابلة للنقل (الأولوية) | 211 | 9 |
| مستندات مرتبطة | 225 | 4 |

per-file cap: 577 quoted decision lines

