# hamza-comparison-gaps — نقاط القوة في الأطر الأخرى مقابل نقاط الضعف في Aether

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparison-gaps.md`
- role: framework-docs / kind: markdown / status: dated
- size: 16.0 KiB, 323 line(s), sha256 `84d0ace724fc`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED (كل claim مدعوم بأسطر كود دقيقة من الكود المصدري للطرفين) **Source:** Aether source (deep-read), ntex-service, xitca-web, xitca-router, axum, uWebSockets source - `framework/docs/engineering-research/hamza-comparison-gaps.md:3`

## Headings

- ### ضعف Aether (مؤكد من الكود)
- ### ما يمكن عمله
- ## 7. Extension Memory Pricing — Aether best-effort (قوة أثيرية، но gap)
- ### قوة Aether (مؤكدة من الكود)
- ### gap مقارنة بالمراجع
- ### ما يمكن عمله
- ## 8. HTTP/2 + HTTP/1 Same Core — Aether Strength (لا يوجد ضعف)
- ### قوة Aether (مؤكدة من الكود)
- ## 9. WebSocket Strict Frame Parsing — Aether Strength (لا يوجد ضعف)
- ### قوة Aether (مؤكدة من الكود)
- ## 10. Bearer Auth Sized Extension — Aether Strength (لا يوجد ضعف)
- ### قوة Aether (مؤكدة من الكود)
- ## ملخص الفجوات (Gaps) وأولوية المعالجة
- ## مستندات مرتبطة

## Key lines (verbatim)

- [decision] السطور 820-822: "The caller must bound this future with a timeout: a client that completes a TCP handshake and then dribbles ClientHello bytes holds a task and a buffer otherwise." — لا يوجد `tokio::time::timeout` داخل `accept()`. - `framework/docs/engineering-research/hamza-comparison-gaps.md:201`
- [number] `extensions.rs:451-480` (test): يثبت أن 1 MiB String غير مصرح به تُشحن كـ 24 بايت فقط + الحاوية. - `framework/docs/engineering-research/hamza-comparison-gaps.md:251`

## Decision coverage (verbatim)

### hamza-comparison-gaps — نقاط القوة في الأطر الأخرى مقابل نقاط الضعف في Aether - `framework/docs/engineering-research/hamza-comparison-gaps.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (كل claim مدعوم بأسطر كود دقيقة من الكود المصدري للطرفين)
**Source:** Aether source (deep-read), ntex-service, xitca-web, xitca-router, axum, uWebSockets source - `framework/docs/engineering-research/hamza-comparison-gaps.md:3`

### كيف lire هذا المستند - `framework/docs/engineering-research/hamza-comparison-gaps.md:10`

كل صف يقارن **قوة Framework X** (مصدر: كودها المصدري) مع **ضعف Aether المقابل** (مصدر: كود Aether المصدري)، ثم يقترح **ما يمكن عمله** (توصية源ة من الفجوة المدعومة بالأدلة). - `framework/docs/engineering-research/hamza-comparison-gaps.md:12`

### قوة ntex (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:18`

- `bind(ctx)` — ربط اتصالات الاستعداد - `framework/docs/engineering-research/hamza-comparison-gaps.md:21`

- `call(req, ctx)` — استدعاء الخدمة - `framework/docs/engineering-research/hamza-comparison-gaps.md:22`

- `ready(ctx)` — فحص استعداد قبل الإرسال - `framework/docs/engineering-research/hamza-comparison-gaps.md:23`

- `shutdown(ctx)` — إيقاف منسّق - `framework/docs/engineering-research/hamza-comparison-gaps.md:24`

`C:\tmp\ntex-src\ntex-service/src/pipeline.rs:73-102` `Pipeline` يمتلك الحالة والخدمة معًا وينسّق الاستعداد والمكالمات والإيقاف. الاستعداد يُعاد استخدامه بين كل bindings (`pipeline.rs:116-125`). - `framework/docs/engineering-research/hamza-comparison-gaps.md:29`

### ضعف Aether المقابل (مؤكد من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:31`

- `MiddlewareEntry = Arc<dyn Fn(...)>` — type-erased، لا إنlining، لا tower interop - `framework/docs/engineering-research/hamza-comparison-gaps.md:34`

- لا يوجد `ready()` / `poll_ready()` لكل وسيط — لا ضغط خلفي لكل وسيط - `framework/docs/engineering-research/hamza-comparison-gaps.md:35`

- middleware يُلف في `Vec<MiddlewareEntry>` — تسلسل ديناميكي، كل استدعاء يمر عبر `dyn` dispatch - `framework/docs/engineering-research/hamza-comparison-gaps.md:36`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\scheduling.rs`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:38`

- `Mutex<SchedulerEngine>` وحيد — جميع الطلبات تتسلسل على قفل واحد للقبول - `framework/docs/engineering-research/hamza-comparison-gaps.md:39`

### ما يمكن عمله - `framework/docs/engineering-research/hamza-comparison-gaps.md:41`

| الخطوة | العمل | المصدر المرجعي | الأثر | - `framework/docs/engineering-research/hamza-comparison-gaps.md:43`

|---|---|---|---| - `framework/docs/engineering-research/hamza-comparison-gaps.md:44`

| قصيرة | عرّف `Service` trait للوسيط مع `bind/call/ready/shutdown` | ntex `chain.rs:302-329` | إنlining، توافق tower | - `framework/docs/engineering-research/hamza-comparison-gaps.md:45`

| متوسطة | حول `MiddlewareEntry` من `Arc<dyn Fn>` إلى `Service` composition | ntex `ServiceChain` (`and_then`/`then`/`apply_fn`) | إزالة `dyn` dispatch لكل وسيط | - `framework/docs/engineering-research/hamza-comparison-gaps.md:46`

| متوسطة | أضف `Pipeline::ready()` مشترك بين 모든 middleware bindings | ntex `pipeline.rs:116-125` | استعداد مشترك، لا استنزاف لكل طلب | - `framework/docs/engineering-research/hamza-comparison-gaps.md:47`

| رئيسية | استبدل `Mutex<SchedulerEngine>` بحضن استعداد لكل Servicio أو شarding | ntex `Pipeline` + axum `poll_ready` | تقليل contention تحت الطلب المتزامن العالي | - `framework/docs/engineering-research/hamza-comparison-gaps.md:48`

### قوة xitca (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:54`

`C:\tmp\xitca-src/web/src/handler/types/params.rs:61-80`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:75`

### ضعف Aether المقابل (مؤكد من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:81`

- يُنسخ المعاملات إلى `HashMap<String, String>` — تخصيص لكل طلب + `String` لكل قيمة - `framework/docs/engineering-research/hamza-comparison-gaps.md:84`

- `param_map: HashMap<String, String>` — مملوك، ليس معارًا - `framework/docs/engineering-research/hamza-comparison-gaps.md:87`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\extract.rs:476-486` (`Path<T>::from_parts`): - `framework/docs/engineering-research/hamza-comparison-gaps.md:89`

- يستدعي `from_string_map(&ctx.params)` — يُ deserialize من `HashMap` مملوك - `framework/docs/engineering-research/hamza-comparison-gaps.md:90`

### ما يمكن عمله - `framework/docs/engineering-research/hamza-comparison-gaps.md:92`

| الخطوة | العمل | المصدر المرجعي | الأثر | - `framework/docs/engineering-research/hamza-comparison-gaps.md:94`

|---|---|---|---| - `framework/docs/engineering-research/hamza-comparison-gaps.md:95`

| قصيرة | أضف `Params<'req>(&'req [(Key, Value)])` مع `get(&str) -> Option<&str>` | xitca `params.rs:72-78` | صفر نسخ للقراءة فقط | - `framework/docs/engineering-research/hamza-comparison-gaps.md:96`

| قصيرة | أضف `PathRef<'a>(&'a str)` كمستخرج بديل لـ `Path<T>` | xitca `path.rs:8-26` | مسار معال، لا نسخ | - `framework/docs/engineering-research/hamza-comparison-gaps.md:97`

| متوسطة | أضف `LazyParams<'a, T>` لتأجيل التصغير | xitca `params.rs:34-59` | تصغير عند الحاجة فقط | - `framework/docs/engineering-research/hamza-comparison-gaps.md:98`

| متوسطة | استبدل `String` بـ `SmallStr` في `Param` للمفاتيح والقيم القصيرة | xitca `router/src/params.rs:12-16` | أقل تخصيص لكل طلب | - `framework/docs/engineering-research/hamza-comparison-gaps.md:99`

### قوة axum (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:105`

يحول `Handler` إلى tower `Service` للتوافق مع tower middleware. - `framework/docs/engineering-research/hamza-comparison-gaps.md:121`

### ضعف Aether المقابل (مؤكد من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:123`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\handler.rs:67-173`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:125`

- `Handler` trait يُنفذ لـ `()`، `(E1,)`، `(P1, E2)`، `(P1, P2, E3)`، `(P1, P2, P3, E4)` فقط - `framework/docs/engineering-research/hamza-comparison-gaps.md:126`

- السطر 8: "Handwritten impls (rather than a blanket macro) keep the trait auditable" - `framework/docs/engineering-research/hamza-comparison-gaps.md:127`

- لا يوجد 매كرو للتوليد 자동 - `framework/docs/engineering-research/hamza-comparison-gaps.md:128`

- المعالجون بـ 5+ وسائط يجب أن يعودوا إلى `RequestContext` اليدوي - `framework/docs/engineering-research/hamza-comparison-gaps.md:129`

### ما يمكن عمله - `framework/docs/engineering-research/hamza-comparison-gaps.md:131`

| الخطوة | العمل | المصدر المرجعي | الأثر | - `framework/docs/engineering-research/hamza-comparison-gaps.md:133`

|---|---|---|---| - `framework/docs/engineering-research/hamza-comparison-gaps.md:134`

| قصيرة | أضف 매كرو لتوليد `Handler` حتى 16 معامل (مثل axum) | axum `handler/mod.rs:148, 138-144` | معاملات غير محدودة، DX أفضل | - `framework/docs/engineering-research/hamza-comparison-gaps.md:135`

| متوسطة | حول `Handler` إلى tower `Service` عبر `HandlerService` | axum `handler/service.rs:22-26` | توافق tower middleware | - `framework/docs/engineering-research/hamza-comparison-gaps.md:136`

| متوسطة | استخدم `T` coherence workaround للـ blanket impls | axum `handler/mod.rs:138-144` | تجنب قيود الاتساق في Rust | - `framework/docs/engineering-research/hamza-comparison-gaps.md:137`

### قوة uWebSockets (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:143`

`C:\tmp\uwebsockets-src/src/WebSocket.h:105`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:163`

### ضعف Aether المقابل (مؤكد من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:168`

- `max_message_bytes: 16 MiB` - `framework/docs/engineering-research/hamza-comparison-gaps.md:171`

- `max_frame_bytes: 16 MiB` - `framework/docs/engineering-research/hamza-comparison-gaps.md:172`

- كل جلسة تُخصص `max_message_bytes + max_frame_bytes + 16KiB` (من previously deep-read `serve.rs` / `app.rs` WebSocket handling) - `framework/docs/engineering-research/hamza-comparison-gaps.md:173`

لا يوجد `PreparedMessage`، لا ضغط مسبق، كل رسالة تُضغط على حدة عند الإرسال. - `framework/docs/engineering-research/hamza-comparison-gaps.md:175`

### ضعف Aether (مؤكد من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:188`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\tls.rs:820-830`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:190`

السطور 820-822: "The caller must bound this future with a timeout: a client that completes a TCP handshake and then dribbles ClientHello bytes holds a task and a buffer otherwise." — لا يوجد `tokio::time::timeout` داخل `accept()`. - `framework/docs/engineering-research/hamza-comparison-gaps.md:201`

### ضعف Aether (مؤكد من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:214`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\tls.rs:757-768`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:216`

كل TLS handshake يكتسب `self.live.lock()` — قفل واحد يرتب جميع lookups SNI على الماقبل. - `framework/docs/engineering-research/hamza-comparison-gaps.md:228`

### ما يمكن عمله - `framework/docs/engineering-research/hamza-comparison-gaps.md:230`

| الخطوة | العمل | المصدر | الأثر | - `framework/docs/engineering-research/hamza-comparison-gaps.md:232`

|---|---|---|---| - `framework/docs/engineering-research/hamza-comparison-gaps.md:233`

| متوسطة | استبدل `Mutex<Arc<SharedCerts>>` بـ `Arc<Atomic<SharedCerts>>` أو قفل للقراءة فقط (RwLock) | لا يوجد في المراجع التي قرأتها (تصميم Aether الخاص) | عدم تسلسل 모든手shakes على قفل واحد | - `framework/docs/engineering-research/hamza-comparison-gaps.md:234`

| متوسطة | خزّن نتيجة `pick()` لكل SNI name مع invalidation عندreload | تصميم Aether الخاص | تقليل看 lock contention للاسماء المتكررة | - `framework/docs/engineering-research/hamza-comparison-gaps.md:235`

### قوة Aether (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:241`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\extensions.rs:136-141`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:243`

`extensions.rs:451-480` (test): يثبت أن 1 MiB String غير مصرح به تُشحن كـ 24 بايت فقط + الحاوية. - `framework/docs/engineering-research/hamza-comparison-gaps.md:251`

### gap مقارنة بالمراجع - `framework/docs/engineering-research/hamza-comparison-gaps.md:253`

لا يوجد مثيل مباشر في الن frameworks التي قرأتها —这是 تصميم Aether الخاص. لكن الفجوة هي أن `insert()` (بدون `sized`) يُمرر `owned_heap = 0` (السطر 125)، مما يجعل التخصيص غير مرئي للميزانية. - `framework/docs/engineering-research/hamza-comparison-gaps.md:255`

### ما يمكن عمله - `framework/docs/engineering-research/hamza-comparison-gaps.md:257`

| الخطوة | العمل | المصدر | الأثر | - `framework/docs/engineering-research/hamza-comparison-gaps.md:259`

|---|---|---|---| - `framework/docs/engineering-research/hamza-comparison-gaps.md:260`

| قصيرة | جعل `owned_heap` إلزامي للقيم > `size_of::<T>()` | Aether `extensions.rs:124-173` (الثغرة المعروفة) | ميزانية دقيقة، لا sous-reporting | - `framework/docs/engineering-research/hamza-comparison-gaps.md:261`

| متوسطة | أضف تحذير وقت التجميع (lint) للقيم الكبيرة غير المصرح بها | تصميم Aether الخاص | اكتشاف مبكر للمشكلة | - `framework/docs/engineering-research/hamza-comparison-gaps.md:262`

### قوة Aether (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:268`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\http2.rs:1-24, 282-283`:
"Both frontends answer one request identically because they call one implementation." - `framework/docs/engineering-research/hamza-comparison-gaps.md:270`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\serve.rs:55-95` — `ServiceCore` واحد يُشاركه HTTP/1 و HTTP/2. - `framework/docs/engineering-research/hamza-comparison-gaps.md:273`

هذه قوة، ليست ضعفًا. لا حاجة للتغيير. - `framework/docs/engineering-research/hamza-comparison-gaps.md:275`

### قوة Aether (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:281`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\websocket\src/lib.rs:51-126`: - `framework/docs/engineering-research/hamza-comparison-gaps.md:283`

- يرفض RSV bits المحجوزة - `framework/docs/engineering-research/hamza-comparison-gaps.md:284`

- يرفض opcodes المحجوزة (0x3-0x7, 0xB-0xF) - `framework/docs/engineering-research/hamza-comparison-gaps.md:285`

- يرفض أطر التحكم غير النهائية أو > 125 بايت - `framework/docs/engineering-research/hamza-comparison-gaps.md:286`

- يرفض أطوال غير محدودة (non-minimal length encoding) - `framework/docs/engineering-research/hamza-comparison-gaps.md:287`

- يرفض أطر العملاء غير المقنعة - `framework/docs/engineering-research/hamza-comparison-gaps.md:288`

هذه قوة، ليست ضعفًا. - `framework/docs/engineering-research/hamza-comparison-gaps.md:290`

### قوة Aether (مؤكدة من الكود) - `framework/docs/engineering-research/hamza-comparison-gaps.md:296`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\aether\src\auth.rs:59-71`:
`require_bearer()` يدعو `ctx.insert_extension_sized(principal, owned_heap)` — استخدام صحيح للتسعير المحدد. - `framework/docs/engineering-research/hamza-comparison-gaps.md:298`

هذه قوة، ليست ضعفًا. - `framework/docs/engineering-research/hamza-comparison-gaps.md:301`

### ملخص الفجوات (Gaps) وأولوية المعالجة - `framework/docs/engineering-research/hamza-comparison-gaps.md:305`

| # | الفجوة | قوة المرجعية | ضعف Aether | الأولوية | الجهد | ما يمكن فعله | - `framework/docs/engineering-research/hamza-comparison-gaps.md:307`

|---|---|---|---|---|---|---| - `framework/docs/engineering-research/hamza-comparison-gaps.md:308`

| 1 | Middleware `Service` trait | ntex-service | `Arc<dyn Fn>` type-erased | عالية | متوسط | عرّف `Service` للوسيط | - `framework/docs/engineering-research/hamza-comparison-gaps.md:309`

| 2 | Zero-copy params | xitca-router | `HashMap<String,String>` per request | عالية | متوسط | أضف `Params<'req>` مع `&str` | - `framework/docs/engineering-research/hamza-comparison-gaps.md:310`

| 3 | Handler arity macros | axum | محدودة لـ 4 معاملات فقط | عالية | منخفض | أضف 매كرو حتى 16 | - `framework/docs/engineering-research/hamza-comparison-gaps.md:311`

| 4 | WS PreparedMessage | uWebSockets | لا يوجد ضغط مسبق | متوسطة | متوسط | أضف `PreparedMessage` للبث | - `framework/docs/engineering-research/hamza-comparison-gaps.md:312`

| 5 | TLS accept deadline | (gap في Aether) | لا deadline داخلي | متوسطة | منخفض | أضف `tokio::time::timeout` | - `framework/docs/engineering-research/hamza-comparison-gaps.md:313`

| 6 | Cert resolution Mutex | (تصميم Aether) | قفل واحد لكل SNI | منخفضة | متوسط | RwLock أو Atomic | - `framework/docs/engineering-research/hamza-comparison-gaps.md:314`

| 7 | Extension pricing opt-in | (تصميم Aether) | `insert()` يمرر heap = 0 | متوسطة | منخفض | جعل `owned_heap` إلزامي | - `framework/docs/engineering-research/hamza-comparison-gaps.md:315`

### مستندات مرتبطة - `framework/docs/engineering-research/hamza-comparison-gaps.md:319`

- [hamza-findings-aether-confirmed.md](hamza-findings-aether-confirmed.md) — نتائج Aether المؤكدة من الكود المصدري - `framework/docs/engineering-research/hamza-comparison-gaps.md:321`

- [hamza-learning-cross-framework.md](hamza-learning-cross-framework.md) — أنماط قابلة للنقل من الأطر المرجعية - `framework/docs/engineering-research/hamza-comparison-gaps.md:322`

- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md) — خارطة التحسين مع التوصيات - `framework/docs/engineering-research/hamza-comparison-gaps.md:323`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparison-gaps — نقاط القوة في الأطر الأخرى مقابل نقاط الضعف في Aether | 1 | 4 |
| كيف lire هذا المستند | 10 | 1 |
| 1. Middleware Architecture — ntex-service vs Aether | 16 | 0 |
| قوة ntex (مؤكدة من الكود) | 18 | 5 |
| ضعف Aether المقابل (مؤكد من الكود) | 31 | 5 |
| ما يمكن عمله | 41 | 6 |
| 2. Zero-copy Params — xitca-router/xitca-web vs Aether | 52 | 0 |
| قوة xitca (مؤكدة من الكود) | 54 | 1 |
| ضعف Aether المقابل (مؤكد من الكود) | 81 | 4 |
| ما يمكن عمله | 92 | 6 |
| 3. Handler Arity — axum vs Aether | 103 | 0 |
| قوة axum (مؤكدة من الكود) | 105 | 1 |
| ضعف Aether المقابل (مؤكد من الكود) | 123 | 5 |
| ما يمكن عمله | 131 | 5 |
| 4. WebSocket Pre-compression — uWebSockets vs Aether | 141 | 0 |
| قوة uWebSockets (مؤكدة من الكود) | 143 | 1 |
| ضعف Aether المقابل (مؤكد من الكود) | 168 | 4 |
| ما يمكن عمله | 177 | 0 |
| 5. TLS Deadline — gap in Aether (لا يوجد يقابل في المراجع، مسجلة كثغرة) | 186 | 0 |
| ضعف Aether (مؤكد من الكود) | 188 | 2 |
| ما يمكن عمله | 203 | 0 |
| 6. Cert Resolution Mutex — Aether vs ntex/axum (لا يوجد 준비 في المراجع للمقارنة المباشرة، مسجلة كثغرة) | 212 | 0 |
| ضعف Aether (مؤكد من الكود) | 214 | 2 |
| ما يمكن عمله | 230 | 4 |
| 7. Extension Memory Pricing — Aether best-effort (قوة أثيرية، но gap) | 239 | 0 |
| قوة Aether (مؤكدة من الكود) | 241 | 2 |
| gap مقارنة بالمراجع | 253 | 1 |
| ما يمكن عمله | 257 | 4 |
| 8. HTTP/2 + HTTP/1 Same Core — Aether Strength (لا يوجد ضعف) | 266 | 0 |
| قوة Aether (مؤكدة من الكود) | 268 | 4 |
| 9. WebSocket Strict Frame Parsing — Aether Strength (لا يوجد ضعف) | 279 | 0 |
| قوة Aether (مؤكدة من الكود) | 281 | 7 |
| 10. Bearer Auth Sized Extension — Aether Strength (لا يوجد ضعف) | 294 | 0 |
| قوة Aether (مؤكدة من الكود) | 296 | 3 |
| ملخص الفجوات (Gaps) وأولوية المعالجة | 305 | 9 |
| مستندات مرتبطة | 319 | 3 |

per-file cap: 577 quoted decision lines

