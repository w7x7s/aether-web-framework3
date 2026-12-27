# دليل المواصفات والوظائف الشامل لإطار عمل Aether (بالعربية)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/00_framework_specification_ar.md`
- role: docs / kind: markdown / status: live
- size: 21.8 KiB, 284 line(s), sha256 `6565f73222a8`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- توثيق هندسي ومعماري شامل لكافة وظائف، كائنات، دوال، وأنظمة أمان إطار عمل **Aether** المبني بلغة Rust لتطوير خدمات الويب فائقة الأداء والأمان. - `docs/00_framework_specification_ar.md:3`

## Headings

- ## 3. محلل HTTP فائق السرعة والأمان (Zero-Copy Parser & RFC 9112)
- ### آليات الحماية الصارمة (RFC 9112):
- ## 4. محرك التوجيه الراديكسي ومطابقة الأساليب بالـ Bitmask ($O(K)$ Router)
- ### الخوارزمية وهيكل البيانات:
- ## 5. سياق الطلب وإدارة الذاكرة (`RequestContext`)
- ### دوال الاستخراج المتاحة:
- ## 6. بناء الاستجابات والتسلسل المباشر للذاكرة (`Response`)
- ### دوال إنشاء الاستجابات:
- ### التحويل المباشر للبافر (`write_http1_to`):
- ## 7. حقن التبعيات وإدارة الحالة المشتركة (`AppStateContainer` / DI DAG)
- ## 8. منظومة البرمجيات الوسيطة (Middleware)
- ## 9. حدود الخادم ومكافحة هجمات Slowloris وحجب الخدمة (`ServerLimits`)
- ## 10. منظومة إدارة الأخطاء ورموز الحالة (`AetherError`)
- ## 11. أمثلة برمجية شاملة للمطورين (Production Examples)

## Key lines (verbatim)

- [decision] **`LoggerMiddleware`**: مبني بتجريد صفري التكلفة (`#[inline(always)]`) ومعطل افتراضياً على الـ Hot Path لمنع خنق الأداء بسبب أقفال `stdout` العامة. - `docs/00_framework_specification_ar.md:174`
- [verdict] حُصّر هذا المثال بالـ `cargo check` بتاريخ 2026-10-22 داخل مشروع مؤقت يعتمد على `aether` بالمسار (معه `serde` و`serde_json` و`tokio`)، وخرج بنتيجة exit 0 بلا تحذيرات. كان المثال السابق لا يُصرَّف ولا يمكن أن يُصرَّف: `aether::context` و`http::response::Response` ليستا مساراتنا (الـ prelude يعيد تصدير `aether_http::response::Response`)، و`Response::ok(body)` لا تقبل جسمًا، ولا وجود لـ `Response::json(&serializable)` ولا لـ `Response::status(..).with_json(..)`، وأن `/products/:id` مقطع **حرفي** لأن الـ trie يعتبر `{name}` فقط معلمة، و`app.get` مع `async move` مرفوضة — الصيغتان غير المتزامنتين هما `get_async` و`post_async`. نوع خطأ `main` هو `Box<dyn Error + Send + Sync>` لأن `listen` تُرجعه؛ `Box<dyn Error>` وحدها لا تُصرَّف مع `?`. - `docs/00_framework_specification_ar.md:277`

## Decision coverage (verbatim)

### دليل المواصفات والوظائف الشامل لإطار عمل Aether (بالعربية) - `docs/00_framework_specification_ar.md:1`

توثيق هندسي ومعماري شامل لكافة وظائف، كائنات، دوال، وأنظمة أمان إطار عمل **Aether** المبني بلغة Rust لتطوير خدمات الويب فائقة الأداء والأمان. - `docs/00_framework_specification_ar.md:3`

### 📑 فهرس الأنظمة والوظائف - `docs/00_framework_specification_ar.md:7`

1. [معمارية خط المعالجة غير المتزامن (Execution Pipeline)](#1-معمارية-خط-المعالجة-غير-المتزامن-execution-pipeline) - `docs/00_framework_specification_ar.md:9`

2. [طبقة المقابس والتأطير التراكمي لـ TCP (Adaptive Two-Tier TCP Framing)](#2-طبقة-المقابس-والتأطير-التراكمي-لـ-tcp-adaptive-two-tier-tcp-framing) - `docs/00_framework_specification_ar.md:10`

3. [محلل HTTP فائق السرعة والأمان (Zero-Copy Parser & RFC 9112)](#3-محلل-http-فائق-السرعة-والأمان-zero-copy-parser--rfc-9112) - `docs/00_framework_specification_ar.md:11`

4. [محرك التوجيه الراديكسي ومطابقة الأساليب بالـ Bitmask ($O(K)$ Router)](#4-محرك-التوجيه-الراديكسي-ومطابقة-الأساليب-بالـ-bitmask-ok-router) - `docs/00_framework_specification_ar.md:12`

5. [سياق الطلب وإدارة الذاكرة (`RequestContext`)](#5-سياق-الطلب-وإدارة-الذاكرة-requestcontext) - `docs/00_framework_specification_ar.md:13`

6. [بناء الاستجابات والتسلسل المباشر للذاكرة (`Response`)](#6-بناء-الاستجابات-والتسلسل-المباشر-للذاكرة-response) - `docs/00_framework_specification_ar.md:14`

7. [حقن التبعيات وإدارة الحالة المشتركة (`AppStateContainer` / DI DAG)](#7-حقن-التبعيات-وإدارة-الحالة-المشتركة-appstatecontainer--di-dag) - `docs/00_framework_specification_ar.md:15`

8. [منظومة البرمجيات الوسيطة (CORS، ترويسات الأمان، وتتبع الطلبات)](#8-منظومة-البرمجيات-الوسيطة-middleware) - `docs/00_framework_specification_ar.md:16`

9. [حدود الخادم ومكافحة هجمات Slowloris وحجب الخدمة (`ServerLimits`)](#9-حدود-الخادم-ومكافحة-هجمات-slowloris-وحجب-الخدمة-serverlimits) - `docs/00_framework_specification_ar.md:17`

10. [منظومة إدارة الأخطاء ورموز الحالة (`AetherError`)](#10-منظومة-إدارة-الأخطاء-ورموز-الحالة-aethererror) - `docs/00_framework_specification_ar.md:18`

11. [أمثلة برمجية شاملة للمطورين (Production Examples)](#11-أمثلة-برمجية-شاملة-للمطورين-production-examples) - `docs/00_framework_specification_ar.md:19`

### 1. معمارية خط المعالجة غير المتزامن (Execution Pipeline) - `docs/00_framework_specification_ar.md:23`

يعتمد Aether على خط معالجة مباشر غير متزامن (Fully Async Pipeline) بدون أي أقفال حابسة (Zero Global Contention): - `docs/00_framework_specification_ar.md:25`

### طبيعة التحدي في شبكات TCP: - `docs/00_framework_specification_ar.md:68`

بيانات طلبات الـ HTTP قد تصل مجزأة عبر حزم (Packets) متعددة، أو قد تصل عدة طلبات معاً في دفعة واحدة (HTTP Pipelining). - `docs/00_framework_specification_ar.md:69`

### الحل الهندسي المعتمد: - `docs/00_framework_specification_ar.md:71`

- **المسار السريع (Fast-Path Stack Buffer):** قراءة سريعة في مصفوفة 8KB على الـ Stack. - `docs/00_framework_specification_ar.md:72`

- **البافر التراكمي المستمر (`BytesMut`):** إذا رجّعت `parse_request_incremental` قيمة `Ok(None)` (طلب جزئي)، تُحفظ البايتات في `conn_buf` وتُنتظر الحزمة التالية (`app.rs:2987` لموضع النداء، و`app.rs:3376` للمهلة — وهي `keep_alive_timeout` ما إن يصبح المقبس ساكناً بين طلبين، لا `read_timeout`). - `docs/00_framework_specification_ar.md:73`

- **الاقتطاع الذري (`split_to`):** عند اكتمال طلب بحجم $N$ بايت، يتم اقتطاع الحجم بدقة $O(1)$ دون نسخ، وإعادة فحص الباقي فوراً للطلبات التالية في وضع Keep-Alive. - `docs/00_framework_specification_ar.md:74`

### 3. محلل HTTP فائق السرعة والأمان (Zero-Copy Parser & RFC 9112) - `docs/00_framework_specification_ar.md:78`

يقوم `RequestView` باستعارة بايتات الطلب ونصوص الترويسات مباشرة من بافر المقبس بدون أي تخصيص على الـ Heap: - `docs/00_framework_specification_ar.md:80`

### آليات الحماية الصارمة (RFC 9112): - `docs/00_framework_specification_ar.md:82`

1. **منع هجوم تكرار Content-Length (Dual CL):** رفض أي طلب يحتوي على أكثر من ترويسة أو قيم مفصولة بفواصل فوراً بـ `400 Bad Request`. - `docs/00_framework_specification_ar.md:83`

2. **منع هجوم الجمع بين Transfer-Encoding و Content-Length (CL.TE / TE.CL):** حظر فوري لأي محاولة دمج لضمان عدم اختراق الـ Reverse Proxies. - `docs/00_framework_specification_ar.md:84`

3. **التحقق من الحدود الحجمية:** فحص صارم لحجم الترويسات ضد `max_header_bytes` وحجم الجسم المفكوك ضد `max_body_bytes`. وHTTP/1.1 يرفض قبل ذلك على بايتات الأسلاك عند مجموع `max_header_bytes + max_body_bytes`، لذلك جسم chunked يبلغ سقف المقبس قبل أن يبلغ حدّ المحلّل (`docs/07` §4، ومثبَّت باختبار). - `docs/00_framework_specification_ar.md:85`

4. **أشكال هدف الطلب (RFC 9112 بند 3.2):** لا يوجَّه إلا هدفٌ يقع في أحد الأشكال الأربعة المعرّفة: `/path`، أو `http(s)://authority/path`، أو سلطة `CONNECT`، أو النجمة `*` لـ `OPTIONS` على مستوى الخادم. وكل ما عدّاها `400` لا مسار: قبل هذه القاعدة كان `GET hello` يطابق المسار `/hello`. والهدف المطلق هو الذي يعطي `Host` (بند 3.2.2) فيُستبدل الحقل الوارد به لتقرأ قائمةُ السماح بالـ `Host` وCORS والمعالِجون المضيفَ نفسه، مع بقاء غياب `Host` على HTTP/1.1 رفضاً بـ `400` وبقاء أكثر من حقل `Host` واحداً رفضاً في كل الإصدارات. وأما `CONNECT` الذي يحمل سلطةً صحيحة فيُجاب `501 Not Implemented`، لأن هذه الطبقة لا تقيم نفقاً وRFC 9110 بند 9.3.6 يخيّر بين `405` و`501` لمن لا يدعم النفق؛ وسبقَ قرارُ الأمان جوابَ القدرة، فـ `Host` خارج قائمة السماح تُجاب `400` قبله. والأشكال الأربعة هي ما يحلّ محلّها `:path` في HTTP/2 (RFC 9113 بند 8.3.1): `OPTIONS` على مستوى الخادم يصل بـ `:path` قيمتُها `*` فيُجاب `204` بـ `Allow` كما على HTTP/1، والنجمة على طريقةٍ أخرى تُجاب `400` ولا تُوجَّه كمسار، و`:path` الفارغة أو المطلقة أو التي لا تبدأ بـ `/` معطوبةٌ (بند 8.1.1) فلا تكلّف أكثر من إعادة ضبط `PROTOCOL_ERROR` على تدفقها، و`CONNECT` — الذي يُسقط `:scheme` و`:path` ويُغلق تدفقَه بعد قيام النفق فقط (بند 8.5) — يُجاب `501` من الرأس ولا ينتظر جسماً لا يرسله عميلٌ مطابق. وفرقٌ واحد لا تملكه هذه الطبقة: `h2` تحذف شظية `#` من `:path` قبل تسليم الطلب، فلا نظيرَ لرفض HTTP/1 لها هنا، والمورد المحدَّد يبقى واحداً للبروتوكولين. - `docs/00_framework_specification_ar.md:86`

### الخوارزمية وهيكل البيانات: - `docs/00_framework_specification_ar.md:92`

- **Radix Trie مع ترتيب العقد:** تخزين المسارات كشجرة مقاطع مفروزة حتمياً: - `docs/00_framework_specification_ar.md:93`

  1. **المسارات الثابتة (Static)** أولاً (مثل `/users/profile`). - `docs/00_framework_specification_ar.md:94`

  2. **المعلمات المتغيرة (Parameterized)** ثانياً (مثل `/users/{id}` — الأقواس المعقوفة هي الصيغة
     الوحيدة؛ `:id` مقطع حرفي). - `docs/00_framework_specification_ar.md:95`

  3. **المسارات الشاملة (Wildcard / Catch-All)** أخيراً (مثل `/static/*file`). - `docs/00_framework_specification_ar.md:97`

- **تجزئة بدون Heap Allocations:** استخدام `SmallVec<[&str; 8]>` على الـ Stack لمطابقة مقاطع المسار في $O(K)$ حيث $K$ هو عمق المسار فقط. - `docs/00_framework_specification_ar.md:98`

- **مطابقة أسلوب الطلب بتعليمة معالج واحدة (64-bit Bitmask):** يشغل كل أسلوب بتاً واحداً من حقل
  `u64` اسمه `allowed_methods` على عقدة الـ Trie، والفحص هو
  (`framework/http/src/method.rs:25-43` و`framework/router/src/node.rs:42-44`): - `docs/00_framework_specification_ar.md:99`

### 5. سياق الطلب وإدارة الذاكرة (`RequestContext`) - `docs/00_framework_specification_ar.md:108`

كائن `RequestContext` يوفر للمطور واجهة نظيفة مع إدارة ذاكرة منضبطة (تم إلغاء `Box::leak` بالكامل لضمان عدم حدوث أي تسريب ذاكرة): - `docs/00_framework_specification_ar.md:110`

### دوال إنشاء الاستجابات: - `docs/00_framework_specification_ar.md:131`

- `Response::ok()`: استجابة `200 OK` **فارغة** — لا تقبل جسمًا؛ دوال البناء بالأسفل هي التي تضبط
  `Content-Type` و`Content-Length`. - `docs/00_framework_specification_ar.md:132`

- `Response::text(&'static str)` و`Response::text_dynamic(impl Into<String>)`: نص `text/plain`. - `docs/00_framework_specification_ar.md:134`

- `Response::json(Bytes)` و`Response::json_status(u16, &'static str, impl Into<Bytes>)`: تضيف
  `Content-Type: application/json`. **لا تُسلسل شيئًا بنفسها** — المستدعي يمرر البايتات
  (`serde_json::to_string(&data).unwrap().into()`)، ولهذا لا وجود لدالة `Response::json(&serializable)`. - `docs/00_framework_specification_ar.md:135`

- `Response::status(code, text)`: إنشاء استجابة برمز حالة مخصص (مثل `201 Created` أو `404 Not Found`). - `docs/00_framework_specification_ar.md:138`

### التحويل المباشر للبافر (`write_http1_to`): - `docs/00_framework_specification_ar.md:140`

تتم كتابة الترويسات وجسم الاستجابة مباشرة إلى الـ `BytesMut` الخاص بالمقبس عبر `bytes::BufMut::writer` بدون إنشاء أي `String` مؤقتة أو استدعاء `format!()` على الـ Heap. - `docs/00_framework_specification_ar.md:141`

### 7. حقن التبعيات وإدارة الحالة المشتركة (`AppStateContainer` / DI DAG) - `docs/00_framework_specification_ar.md:145`

يوفر Aether حاوية حقن تبعيات آمنة للـ Threads تعتمد على `TypeId` لاسترجاع الخدمات في $O(1)$.
التسجيل عبر `app.manage(...)` والقراءة داخل أي معالج عبر `ctx.state::<T>()` الذي يعيد `Arc<T>`: - `docs/00_framework_specification_ar.md:147`

لا وجود لحقل عام باسم `app.state_container` ولا لدالة `AetherApp::with_state(..)`؛ `manage` هي طريق
التسجيل الوحيدة. - `docs/00_framework_specification_ar.md:165`

### 8. منظومة البرمجيات الوسيطة (Middleware) - `docs/00_framework_specification_ar.md:170`

- **`CorsMiddleware`**: ضبط سياسات النطاقات المسموحة، الأساليب، والترويسات. - `docs/00_framework_specification_ar.md:172`

- **`SecurityHeadersMiddleware`**: تفعيل ترويسات الحماية (HSTS, Frame-Options `DENY`, Content-Type `nosniff`, CSP). - `docs/00_framework_specification_ar.md:173`

- **`LoggerMiddleware`**: مبني بتجريد صفري التكلفة (`#[inline(always)]`) ومعطل افتراضياً على الـ Hot Path لمنع خنق الأداء بسبب أقفال `stdout` العامة. - `docs/00_framework_specification_ar.md:174`

### 10. منظومة إدارة الأخطاء ورموز الحالة (`AetherError`) - `docs/00_framework_specification_ar.md:197`

أصناف التعداد هي `HeaderTooLarge` و`BodyLimitExceeded` و`MalformedRequest` و`RouteNotFound` و
`MethodNotAllowed` و`ValidationFailed(String)` و`DependencyCycleDetected(String)` و`Timeout` و`Io`
و`Serialization(String)` و`Custom(String)` (`framework/core/src/error.rs:5-19`)، ولا وجود لصنف
`PayloadTooLarge`. أما ما تفعله حلقة التحليل بها فهو مطابق بثلاثة فروع في
`framework/aether/src/app.rs:3291`: - `docs/00_framework_specification_ar.md:199`

- `AetherError::HeaderTooLarge` -> ينتج `431 Request Header Fields Too Large`. - `docs/00_framework_specification_ar.md:205`

- `AetherError::BodyLimitExceeded` -> ينتج `413 Content Too Large`. - `docs/00_framework_specification_ar.md:206`

- أي خطأ تحليل آخر -> ينتج `400 Bad Request`. - `docs/00_framework_specification_ar.md:207`

- الثلاثة تُكتب مع `Connection: close` (`app.rs:3291`) فلا يُعاد استخدام المقبس بعد خطأ تأطير. - `docs/00_framework_specification_ar.md:208`

- `AetherError::Timeout` لا يمرّ عبر هذا المطابقة: المعالج الذي يتجاوز `request_timeout` يُجاب
  `504 Gateway Timeout` مع `Connection: close` من طبقة الخدمة (`framework/aether/src/serve.rs:990-1001`)
  ويُسقَط مستقبل المعالج فيتوقف عمله عند نقطة انتظاره التالية. - `docs/00_framework_specification_ar.md:209`

### 11. أمثلة برمجية شاملة للمطورين (Production Examples) - `docs/00_framework_specification_ar.md:215`

حُصّر هذا المثال بالـ `cargo check` بتاريخ 2026-10-22 داخل مشروع مؤقت يعتمد على `aether` بالمسار
(معه `serde` و`serde_json` و`tokio`)، وخرج بنتيجة exit 0 بلا تحذيرات. كان المثال السابق لا يُصرَّف
ولا يمكن أن يُصرَّف: `aether::context` و`http::response::Response` ليستا مساراتنا (الـ prelude يعيد
تصدير `aether_http::response::Response`)، و`Response::ok(body)` لا تقبل جسمًا، ولا وجود لـ
`Response::json(&serializable)` ولا لـ `Response::status(..).with_json(..)`، وأن `/products/:id`
مقطع **حرفي** لأن الـ trie يعتبر `{name}` فقط معلمة، و`app.get` مع `async move` مرفوضة —
الصيغتان غير المتزامنتين هما `get_async` و`post_async`. نوع خطأ `main` هو
`Box<dyn Error + Send + Sync>` لأن `listen` تُرجعه؛ `Box<dyn Error>` وحدها لا تُصرَّف مع `?`. - `docs/00_framework_specification_ar.md:277`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| دليل المواصفات والوظائف الشامل لإطار عمل Aether (بالعربية) | 1 | 1 |
| 📑 فهرس الأنظمة والوظائف | 7 | 11 |
| 1. معمارية خط المعالجة غير المتزامن (Execution Pipeline) | 23 | 1 |
| 2. طبقة المقابس والتأطير التراكمي لـ TCP (Adaptive Two-Tier TCP Framing) | 66 | 0 |
| طبيعة التحدي في شبكات TCP: | 68 | 1 |
| الحل الهندسي المعتمد: | 71 | 3 |
| 3. محلل HTTP فائق السرعة والأمان (Zero-Copy Parser & RFC 9112) | 78 | 1 |
| آليات الحماية الصارمة (RFC 9112): | 82 | 4 |
| 4. محرك التوجيه الراديكسي ومطابقة الأساليب بالـ Bitmask ($O(K)$ Router) | 90 | 0 |
| الخوارزمية وهيكل البيانات: | 92 | 9 |
| 5. سياق الطلب وإدارة الذاكرة (`RequestContext`) | 108 | 1 |
| دوال الاستخراج المتاحة: | 112 | 0 |
| 6. بناء الاستجابات والتسلسل المباشر للذاكرة (`Response`) | 129 | 0 |
| دوال إنشاء الاستجابات: | 131 | 7 |
| التحويل المباشر للبافر (`write_http1_to`): | 140 | 1 |
| 7. حقن التبعيات وإدارة الحالة المشتركة (`AppStateContainer` / DI DAG) | 145 | 4 |
| 8. منظومة البرمجيات الوسيطة (Middleware) | 170 | 3 |
| 9. حدود الخادم ومكافحة هجمات Slowloris وحجب الخدمة (`ServerLimits`) | 178 | 0 |
| 10. منظومة إدارة الأخطاء ورموز الحالة (`AetherError`) | 197 | 12 |
| 11. أمثلة برمجية شاملة للمطورين (Production Examples) | 215 | 8 |

per-file cap: 577 quoted decision lines

