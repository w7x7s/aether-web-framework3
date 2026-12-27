# 📚 التوثيق الشامل والرسمي لإطار عمل Aether Web Framework ⚡

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md`
- role: framework-docs / kind: markdown / status: live
- size: 71.3 KiB, 1129 line(s), sha256 `cd57d36c3002`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- **ملاحظة تدقيق (2026-10-18):** هذا المستند يصف التصميم المقصود، وليس كل ما ورد فيه مُنفَّذاً. `aether-http` لا يدعم HTTP/2 (الخادم HTTP/1.1 فقط)؛ `RequestArena` موجودة ومُختبرة لكنها غير مستخدمة في مسار الخادم؛ معاملات المسارات تُفكّ وتُنسخ إلى `String`، والجسم يُنسخ إلى `Bytes` قبل تنفيذ المعالج. أُضيف لاحقاً دعم WebSocket كامل (handshake + connection driver + `app.ws`)، ومحلل `multipart/form-data`، ودعم `Range` للملفات الثابتة. **تحديث (2026-10-20):** إنهاء TLS أصبح مُنفَّذاً ومُختَبَراً داخل العملية (`aether::tls` على rustls)، على نفس المنفذ الذي يخدم `http://`، مع SNI وإعادة تحميل الشهادات بدون إعادة تشغيل (§18). **تحديث (2026-10-21):** HTTP/2 أصبح مُنفَّذاً فوق TLS عبر ALPN `h2`، وفوق النص الصريح على منفذ يختار ذلك بـ `AetherApp::enable_h2c` (§19)؛ `Upgrade: h2c` غير مُنفَّذ وعن قصد، وHTTP/3 ما زال غير مُنفَّذ. راجع [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:3`

## Headings

- ### محرك التشخيص الملون للطرفية (Rich Terminal Diagnostics):
- ## 15. خدمة الملفات الثابتة والأصول (Static Files & Asset Serving)
- ### أ) خدمة أصل برمجي من الذاكرة مباشرة (`app.static_asset`):
- ### ب) خدمة ملف مباشرة من القرص الصلب (`app.static_file`):
- ## 16. دمج محركات القوالب (Tera / Askama Template Engines)
- ## 17. مشروع إنتاجي متكامل شامل لجميع العناصر (Full Production Blueprint)
- ## 18. إنهاء TLS على نفس المنفذ (`aether::tls`) 🔒
- ### أ) أسماء متعددة على منفذ واحد (SNI)
- ### ب) إعادة تحميل الشهادات بدون إعادة تشغيل
- ### ج) حدود هذه الطبقة (لا تُوصف كميزة موجودة)
- ## 19. الواجهة الأمامية HTTP/2 (`aether::http2`) 🧵
- ### أ) متى يُخدم HTTP/2
- ### ب) ما يملكه الخادم
- ### ج) حدود هذه الطبقة (لا تُوصف كميزة موجودة)

## Key lines (verbatim)

- [verdict] هذه الكتلة فُحصت بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether` بالمسار (exit 0 بلا تحذيرات). نصّها السابق كان `let limits = ServerLimits { max_headers: 64, max_header_bytes: 8192, max_body_bytes: ... };` ولا يمكن أن يترجم لثلاثة أسباب: `ServerLimits` ليس مُصدَّرًا من `aether` إطلاقًا — هو في `aether-http` والـ prelude لا يعيد تصديره —، اسم الحقل الصحيح `max_headers_count` لا `max_headers`، وبناؤها كمُنشئ جزئي ناقص سبعة حقول. والأهم: المتغيّر كان يُبنى ولا يُمرَّر إلى أي شيء، فالخادم يعمل بالافتراضات أيًا كانت. `AetherConfig` هي الطريق العامة: كل حقولها تُترجَم عبر اشتقاق واحد (`AetherApp::limits_for`) إلى `ServerLimits` التي ينفذها المحلّل. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:123`
- [verdict] فُحص هذا المقطع بـ `cargo check` بتاريخ 2026-10-24 (exit 0 بلا تحذيرات). نوع الخطأ في النسخة السابقة كان `(u16, &'static str)` أي `Result<&'static str, (u16, &'static str)>`، وهو مرفوض بـ `E0277` — أعيد قياس الرفض بعد التغيير وسببه أن `(u16, &'static str)` لا يطبّق `IntoResponseError` (قبل التغيير كان الرفض لأن الـ tuple لا يطبّق `Display`). والسلوك الحالي: التطبيق العام (`aether/src/app.rs:257-298`) يسأل الخطأ عن حالته عبر `IntoResponseError` (`app.rs:156-199`)، فـ `&'static str` و`String` تجيب **400** مع جسم JSON `{"error":"<الرسالة>","code":"E4003"}`، و`AetherError` تجيب 400 أو 404 أو 405 أو 413 أو 431 أو 500 أو 504 بحسب الحالة (الجدول كامل في `ERROR_HANDLING_GUIDE_AR.md` قسم 1أ). قبل 2026-10-24 كان الطلب `E: Display + Send` فيُجبر كل `Err` على 400. لحالة خاصة لخطأك طبّق عليه `aether::IntoResponseError`. الاختباران `a_handler_error_answers_400_and_says_so_in_the_body` و`typed_handler_errors_answer_their_own_class` يثبّتان الجدول على TCP حقيقي. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:355`
- [verdict] فُحص هذا المقطع بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether-core` بالمسار (exit 0 بلا تحذيرات). كان `let arena = ...` فيُرفض: `reset(&mut self)` تحتاج استعارة mutable (E0596). أما رقم «أقل من 1 نانوثانية» فحُذف لأنه لم يُقس في هذه الشجرة؛ ما يضمنه الكود بنظره هو أن `reset` لا يمر على العناصر ولا يحرّر شيئًا، والمحاذاة الأساسية 64 بايت (`ARENA_ALIGN` في `core/src/arena.rs:15`) وطلب محاذاة أعلى من ذلك يُرفض بدل أن يُعاد مزالًا. للتنبيه: `RequestArena` موجودة ومُختبرة في `aether-core` لكنها ليست على مسار خدمة الطلبات في `aether-http` (انظر ملاحظة رأس هذا الملف). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:499`
- [verdict] فُحص هذا المقطع بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether-dependency` بالمسار (exit 0 بلا تحذيرات). كتلة الوثيقة السابقة كانت `use aether_dependency::{DependencyContainer, DependencyScope};` ثم `container.register(...)` و`container.add_dependency(...)` و`container.resolve_build_order()`: لا `DependencyContainer` ولا هذه الدوال موجودة في الصندوق، و`DependencyScope` لا يحوي `Scoped` — الصيغ هي `Singleton` و`RequestScoped` و`Transient`. الخطة مرتّبة ترتيبًا طوبولوجيًا وحتميًا (min-heap على المعرّف) منذ إصلاح الحتمية، لا حسب ترتيب تكرار `HashMap`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:565`

## Decision coverage (verbatim)

### 📚 التوثيق الشامل والرسمي لإطار عمل Aether Web Framework ⚡ - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1`

> **ملاحظة تدقيق (2026-10-18):** هذا المستند يصف التصميم المقصود، وليس كل ما ورد فيه مُنفَّذاً.
> `aether-http` لا يدعم HTTP/2 (الخادم HTTP/1.1 فقط)؛ `RequestArena` موجودة ومُختبرة لكنها غير
> مستخدمة في مسار الخادم؛ معاملات المسارات تُفكّ وتُنسخ إلى `String`، والجسم يُنسخ إلى `Bytes`
> قبل تنفيذ المعالج. أُضيف لاحقاً دعم WebSocket كامل (handshake + connection driver +
> `app.ws`)، ومحلل `multipart/form-data`، ودعم `Range` للملفات الثابتة.
> **تحديث (2026-10-20):** إنهاء TLS أصبح مُنفَّذاً ومُختَبَراً داخل العملية (`aether::tls` على
> rustls)، على نفس المنفذ الذي يخدم `http://`، مع SNI وإعادة تحميل الشهادات بدون إعادة تشغيل
> (§18). **تحديث (2026-10-21):** HTTP/2 أصبح مُنفَّذاً فوق TLS عبر ALPN `h2`، وفوق النص الصريح
> على منفذ يختار ذلك بـ `AetherApp::enable_h2c` (§19)؛ `Upgrade: h2c` غير مُنفَّذ وعن قصد،
> وHTTP/3 ما زال غير مُنفَّذ. راجع
> [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:3`

### 📑 جدول المحتويات (Table of Contents) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:19`

1. [نظرة عامة على بنية الإطار وهندسته (System Architecture)](#1-نظرة-عامة-على-بنية-الإطار-وهندسته) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:20`

2. [التثبيت والإعداد في المشاريع (Installation & Cargo Setup)](#2-التثبيت-والإعداد-في-المشاريع) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:21`

3. [عنصر التطبيق الأساسي (AetherApp & Server Configuration)](#3-عنصر-التطبيق-الأساسي-aetherapp) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:22`

4. [محرك المسارات والمعالجات (Routing: Sync & Async Handlers)](#4-محرك-المسارات-والمعالجات-routing-engine) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:23`

5. [سياق الطلب واستخراج البيانات (RequestContext & Extractors)](#5-سياق-الطلب-واستخراج-البيانات-requestcontext) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:24`

6. [نظام الاستجابات والتحويل التلقائي (Response & IntoResponse)](#6-نظام-الاستجابات-والتحويل-التلقائي-response--intoresponse) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:25`

7. [إدارة الحالة المشتركة للتطبيق (Global Application State)](#7-إدارة-الحالة-المشتركة-للتطبيق-global-application-state) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:26`

8. [البرمجيات الوسيطة والأمان (Middleware & Web Security)](#8-البرمجيات-الوسيطة-والأمان-middleware--security) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:27`

9. [محرك الذاكرة فائق السرعة (RequestArena & Zero-Copy Engine)](#9-محرك-الذاكرة-فائق-السرعة-requestarena) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:28`

10. [التحقق السريع بـ SIMD (SIMD Validation)](#10-التحقق-السريع-بـ-simd) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:29`

11. [حاوية حقن التبعيات والرسم البياني (Dependency Injection & DAG)](#11-حاوية-حقن-التبعيات-والرسم-البياني-dependency-injection) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:30`

12. [بروتوكول WebSocket فائق السرعة (RFC 6455 Frame Parser)](#12-بروتوكول-websocket-rfc-6455) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:31`

13. [المولد التلقائي لمواصفات OpenAPI v3.1](#13-المولد-التلقائي-لمواصفات-openapi-v31) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:32`

14. [محرك التشخيص الذكي (Terminal Diagnostics)](#14-محرك-التشخيص-الذكي-terminal-diagnostics) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:33`

15. [خدمة الملفات الثابتة و ETag (Static Files & Asset Serving)](#15-خدمة-الملفات-الثابتة-والأصول-static-files--asset-serving) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:34`

16. [دمج محركات القوالب (Tera / Askama Template Engines)](#16-دمج-محركات-القوالب-tera--askama-template-engines) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:35`

17. [مشروع إنتاجي متكامل شامل لجميع العناصر (Full Production Blueprint)](#17-مشروع-إنتاجي-متكامل-شامل-لجميع-العناصر-full-production-blueprint) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:36`

18. [إنهاء TLS على نفس المنفذ (aether::tls, SNI, live reload)](#18-إنهاء-tls-على-نفس-المنفذ-aethertls-) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:37`

19. [الواجهة الأمامية HTTP/2 (aether::http2)](#19-الواجهة-الأمامية-http2-aetherhttp2-) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:38`

### 1. نظرة عامة على بنية الإطار وهندسته - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:42`

تم تصميم **Aether** وفق مبادئ **Zero-Cost Abstractions** و **Zero-Copy Parsing** و **Cache-Line Alignment**، حيث تم تقسيمه إلى حزم معيارية معزولة داخل Cargo Workspace: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:44`

| الحزمة (Crate) | المسؤولية الفنية والوظيفية | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:46`

| :--- | :--- | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:47`

| `aether` | واجهة الاستخدام الموحدة للواجهة والمطور (Facade & Prelude) | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:48`

| `aether-core` | مخصص الذاكرة السريعة `RequestArena` ومحرك التشخيص `Diagnostic Engine` | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:49`

| `aether-http` | محلل طلبات HTTP/1.1 والردود، والملفات الثابتة — **لا يحتوي أي كود HTTP/2**: الترميز يتولّاه `h2` 0.4 والجسر فوق `ServiceCore` في `aether/src/http2.rs` (انظر «حالة التوصيل» أدناه و§19) | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:50`

| `aether-router` | شجرة المسارات `RadixRouter` مع فحص الأفعال بالـ 64-Bit Bitmask | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:51`

| `aether-runtime` | نموذج قديم (legacy prototype) لحلقة اتصال بايتية — **لا يستخدمه مسار الخدمة في `AetherApp`**: لا تعتمد عليه `aether` منذ المسار 111، ويبقى عضو workspace لاختباراته الأربعة فقط | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:52`

| `aether-middleware` | الترويسات الأمنية، CORS، ومسجل الطلبات الدقيق بالميكروثانية | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:53`

| `aether-security` | التشفير السريع، التحقق من JWT، والمقارنة بزمن ثابت `constant_time_eq` — **موصولة بالواجهة الموحدة منذ المسار 91 (2026-10-28): `aether::{JwtValidator, JwtValidationOptions, VerifiedJwt, constant_time_eq, audit_request_desync}`** | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:54`

| `aether-validation` | التحقق من صحة البريد الإلكتروني والنصوص بقناع `u64` يفحص ثمانية بايتات في كل طلقة (فحص كلمة-بكلمة، لا تعليمات متجهية) — **لا تعتمد عليها `aether`** (مختبَرة داخل `framework/tests` فقط) | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:55`

| `aether-dependency` | حاوية حقن التبعيات بحل شجرة الرسم البياني `Topological DAG Sort` | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:56`

| `aether-websocket` | محلل إطارات الـ WebSocket (RFC 6455) بدون تخصيص ذاكرة | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:57`

| `aether-openapi` | مولد وثائق ومخططات OpenAPI v3.1 JSON — **موصولة عبر `aether::openapi` منذ المسار 91 (2026-10-28)، ويُولَّد المخطط من جدول المسارات منذ المسار 108 (2026-10-31) عبر `AetherApp::openapi_spec`** | - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:58`

> **حالة التوصيل (تحقّق 2026-10-20، صُحّحت 2026-10-28، وأعيدت في المسار 111 في 2026-11-02).**
> `aether` تعتمد ثماني حزم: `aether-core`، `aether-http`، `aether-router`، `aether-middleware`،
> `aether-scheduler`، `aether-security`، `aether-websocket`، `aether-openapi`. وُصلت
> `aether-security` و`aether-openapi` في المسار 91 وتُعاد تصديرهما عبر `aether::{security, openapi}`
> وأسمائهما في جذر الواجهة، مع اختبارات `facade_wiring` التي تستورد من `aether::` فقط.
> حذف المسار 111 حزمتي observability وserialization من الـ workspace كله: لا حزمة كانت
> تعتمد عليهما — إعادة grep على كل Cargo.toml قبل الحذف لا تجد إلا سطر اسم
> كل واحدة في حزمتها — ولا اختبار في أيٍّ منهما (لا `#[test]`، لا مجلد tests، لا
> مثال موثّق في مصادرهما الثلاثة)، وهذا ما يفسّر بقاء مجموع الـ workspace بعد الحذف
> 814 ناجحًا و0 فاشلًا و1 متجاهلًا كما هو قبله. وأزال المسار نفسه عن `aether`
> تبعيّتَي runtime وdependency لأن لا سطر في مصادرهما يذكر اسم أيٍّ منهما؛ وبقيت
> runtime وdependency داخل الـ workspace واختباراتهما تُشغّل كما كانت. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:60`

### 2. التثبيت والإعداد في المشاريع - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:75`

للبدء في أي مشروع Rust جديد، أنشئ مجلد المشروع وأضف الاعتماديات التالية إلى `Cargo.toml`: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:77`

### 3. عنصر التطبيق الأساسي (`AetherApp`) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:95`

`AetherApp` هو الهيكل الأساسي الذي يقوم بتجميع المسارات، الحالة، وسيطات الأمان، وتكوين خادم الشبكة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:97`

> هذه الكتلة فُحصت بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether` بالمسار (exit 0 بلا تحذيرات).
> نصّها السابق كان `let limits = ServerLimits { max_headers: 64, max_header_bytes: 8192, max_body_bytes: ... };`
> ولا يمكن أن يترجم لثلاثة أسباب: `ServerLimits` ليس مُصدَّرًا من `aether` إطلاقًا — هو في
> `aether-http` والـ prelude لا يعيد تصديره —، اسم الحقل الصحيح
> `max_headers_count` لا `max_headers`، وبناؤها كمُنشئ جزئي ناقص سبعة حقول. والأهم: المتغيّر كان
> يُبنى ولا يُمرَّر إلى أي شيء، فالخادم يعمل بالافتراضات أيًا كانت.
> `AetherConfig` هي الطريق العامة: كل حقولها تُترجَم عبر اشتقاق واحد (`AetherApp::limits_for`)
> إلى `ServerLimits` التي ينفذها المحلّل. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:123`

### أ) المعالجات المتزامنة السريعة (Synchronous Handlers): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:136`

للعمليات الحسابية الخفيفة التي لا تتطلب I/O (تُنفَّذ في نفس الـ task بلا `.await` ولا وسائط
مؤقتة؛ لا رقم زمني هنا لأن هذا النص لم يُقس في هذه الشجرة — مقياس المسارات المتاح هو
`cargo bench -p aether-benchmarks --bench router_bench` وهو يقيس الـ trie لا تنفيذ المعالج): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:137`

### ب) المعالجات غير المتزامنة (Asynchronous Handlers): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:148`

لقواعد البيانات والاتصالات الشبكية: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:149`

### ج) استخراج وتحويل متغيرات المسار (Dynamic Route Parameters & Typed Parsing): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:163`

تُستخرج المتغيرات بتقنية Zero-Copy بدون أي حجز للذاكرة، مع إمكانية التحويل التلقائي للأنواع (`i32`, `u64`, `bool`, إلخ): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:164`

### د) تجميع المسارات مع دعم كامل لجميع أفعال REST (`Route Grouping`): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:185`

يدعم `RouteGroup` كافة أفعال HTTP (`get`, `post`, `put`, `delete`, `patch`) المتزامنة وغير المتزامنة: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:186`

### 5. سياق الطلب واستخراج البيانات (`RequestContext`) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:203`

يمثل `RequestContext` الكائن الشامل لكل تفاصيل الطلب الوارد مع دوال مساعدة فائقة الراحة: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:205`

### قيم تخصّ طلباً واحداً فقط (`Extensions`) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:248`

الحالة المشتركة عبر `manage` تعيش عمر العملية كلها، فهي المكان الصحيح لاتصال قاعدة بيانات أو مفتاح
تشفير، وهي المكان الخاطئ لشيء قرّرته البرمجيات الوسيطة عن **هذا** الطلب: من المتصل، أي مستأجر هو،
أو أي ميزة فُعّلت له. لهذا توجد `Extensions` — خريطة مفاتيحها نوع Rust نفسه، تركب مع
`RequestContext` وتنتقل معه عبر سلسلة البرمجيات الوسيطة حتى المعالج: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:250`

قواعد مهمّة: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:283`

- الخريطة تُحَجَّز (boxed) عند أول `insert` فقط، فالطلب الذي لا يستخدمها لا يخصّص شيئاً إطلاقاً. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:284`

- القيمة لكل **طلب**: في HTTP/2 كل تدفق (stream) له خريطته ولو شاركوا اتصالاً واحداً، وفي HTTP/1.1
  كل طلب على اتصال keep-alive له خريطته. الاختباران `extensions_are_per_stream_never_per_connection`
  و`extensions_do_not_leak_between_requests_on_one_connection` يثبِتان ذلك على الشبكة لا في الوحدة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:285`

- استخراج نوع غير موجود عبر `Extension<T>` يرجع **500** ولا ينفّذ المعالج. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:288`

- معالج `app.ws` يستلم نفس الخريطة: سلسلة وسائط المسار تُنفَّذ حول **طلب الترقية** قبل التحقق من
  الـ handshake (انظر §12)، فما يختمه الحارس يقرأه معالج الجلسة، وما يعيده من ردّ دون `next`
  يمنع الترقية. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:289`

- `Debug` يطبع عدد القيم ولا يطبع قيمها، حتى لا تسرب بيانات طلب إلى السجلات. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:292`

- **حدّ معروف:** حجم القيمة المخزّنة لا يُحسب ضمن ميزانية ذاكرة الجدولة (التي تحاسب الاتصالات
  والمسارات ومخازن الطلب)، فمسؤولية أي قيمة كبيرة هي مسؤولية من أدخلها. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:293`

### ب) التحويل التلقائي (`IntoResponse`): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:336`

```rust
// نص مباشر
app = app.get("/text", |_req| "نص عادي بترميز UTF-8");

// كود حالة مع نص
app = app.get("/forbidden", |_req| (403, "غير مصرح بالدخول"));

// معالجة الأخطاء عبر Result — نوع الخطأ يجب أن يطبّق IntoResponseError، والوسيط tuple لا يطبّقه
app = app.get("/check", |_req| -> Result<&'static str, &'static str> {
    let authorized = true;
    if authorized {
        Ok("تم التحقق بنجاح")
    } else {
        Err("مطلوب تسجيل الدخول")
    }
});
```

- source: `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:337`

> فُحص هذا المقطع بـ `cargo check` بتاريخ 2026-10-24 (exit 0 بلا تحذيرات). نوع الخطأ في النسخة
> السابقة كان `(u16, &'static str)` أي `Result<&'static str, (u16, &'static str)>`، وهو مرفوض
> بـ `E0277` — أعيد قياس الرفض بعد التغيير وسببه أن `(u16, &'static str)` لا يطبّق
> `IntoResponseError` (قبل التغيير كان الرفض لأن الـ tuple لا يطبّق `Display`). والسلوك الحالي:
> التطبيق العام (`aether/src/app.rs:257-298`) يسأل الخطأ عن حالته عبر `IntoResponseError`
> (`app.rs:156-199`)، فـ `&'static str` و`String` تجيب **400** مع جسم JSON
> `{"error":"<الرسالة>","code":"E4003"}`، و`AetherError` تجيب 400 أو 404 أو 405 أو 413 أو 431 أو
> 500 أو 504 بحسب الحالة (الجدول كامل في `ERROR_HANDLING_GUIDE_AR.md` قسم 1أ). قبل 2026-10-24 كان
> الطلب `E: Display + Send` فيُجبر كل `Err` على 400. لحالة خاصة لخطأك طبّق عليه
> `aether::IntoResponseError`. الاختباران
> `a_handler_error_answers_400_and_says_so_in_the_body` و`typed_handler_errors_answer_their_own_class`
> يثبّتان الجدول على TCP حقيقي. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:355`

### 7. إدارة الحالة المشتركة للتطبيق (`Global Application State`) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:370`

لمشاركة اتصالات قواعد البيانات، المخابئ، وحالة الخادم بين كافة المسارات: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:372`

> ما يخصّ **طلباً واحداً** لا يوضع هنا: انظر «قيم تخصّ طلباً واحداً فقط (`Extensions`)» في القسم 5. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:374`

### ج) المقارنة في زمن ثابت لمنع هجمات التوقيت (`constant_time_eq`): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:431`

> صارت `aether_security` موصولة بالواجهة الموحدة منذ المسار 91 (2026-10-28): استخدم
> `aether::constant_time_eq` أو `aether::security::constant_time_eq`. واستيراد الحزمة مباشرةً
> (`aether_security::…`) يبقى صالحاً لمن لا يريد الواجهة الموحدة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:433`

### هـ) أين يُحفظ السرّ: لا نوع مغلِّف في الإطار (غير هدف مقصود، المسار 103): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:458`

السرّ يُمرَّر وسيطاً إلى الباني — `JwtValidator::new`، `BearerAuth::new`، `CsrfTokens::new`،
`TlsCertSet::from_pem` — ولا يُخزَّن حقلَ إعدادات في `AetherConfig`. والقرار أنه لا يوجد غلاف
`Secret<T>` عام: غلافٌ لا يُلزم أحداً باستخدامه سطحُ واجهةٍ بلا ضمان خلفه. الضمانُ المنفَّذ بدلاً
منه أن الإطار لا يعرض السرَّ أبداً: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:460`

- `JwtValidator` و`BearerAuth` و`CsrfTokens` لا تنفّذ `Debug` إطلاقاً، ولكل واحدة كتلة
  `compile_fail,E0277` توثيقية تسقط إن أُضيفت `Debug`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:465`

- `JwtValidator::new` و`BearerAuth::new` ترفضان سرّاً فارغاً ذعراً عند البناء، لأن مفتاح HMAC
  بطول صفر يقبل كل توكن وُقّع به؛ و`CookieSigner::new` و`CsrfTokens::new` ترفضان القيمة نفسها. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:467`

- `CsrfToken` تطبع `CsrfToken(<redacted>)` وحدها `as_str()` تعيد النص. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:469`

- خريطة `Extensions` تطبع العدد والبايتات المحجوزة، لا القيم. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:470`

- `BearerError` لا تحمل سبباً ولا نصّ الاعتماد نفسه؛ ورفض CSRF فارغ الجسم. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:471`

- أنواع TLS تطبع السلسلة العامة فقط؛ مفتاح التوقيع في rustls يطبع الخوارزمية لا البايتات،
  ويُفحص ذلك باختبار يبحث في العرض عن نوافذ من مفتاح PEM/DER لا تظهر في الشهادة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:472`

أما سرّ التطبيق نفسه — مفتاحٌ يقرأه من متغيّر بيئة ثم يطبع هو بنفسه — فتنقيحه مسؤولية
التطبيق، وهذا حدُّ ما يضمنه إطارٌ يمكن أن يُطبع نوعُه هو. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:475`

### 9. محرك الذاكرة فائق السرعة (`RequestArena`) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:480`

يوفر Aether مخصص ذاكرة Bump Allocator مخصص لكل اتصال TCP: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:482`

- لا يقوم باستدعاء `malloc` أو `free` في كل طلب HTTP. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:483`

- تتم إعادة التصفير عبر تعديل مؤشر واحد $O(1)$ (`arena.reset()`). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:484`

> فُحص هذا المقطع بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether-core` بالمسار (exit 0 بلا
> تحذيرات). كان `let arena = ...` فيُرفض: `reset(&mut self)` تحتاج استعارة mutable
> (E0596). أما رقم «أقل من 1 نانوثانية» فحُذف لأنه لم يُقس في هذه الشجرة؛ ما يضمنه الكود
> بنظره هو أن `reset` لا يمر على العناصر ولا يحرّر شيئًا، والمحاذاة الأساسية 64 بايت
> (`ARENA_ALIGN` في `core/src/arena.rs:15`) وطلب محاذاة أعلى من ذلك يُرفض بدل أن يُعاد مزالًا.
> للتنبيه: `RequestArena` موجودة ومُختبرة في `aether-core` لكنها ليست على مسار خدمة الطلبات
> في `aether-http` (انظر ملاحظة رأس هذا الملف). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:499`

### 10. التحقق السريع بـ SIMD - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:509`

> `aether_validation` لا تزال خارج حزمة `aether` (انظر «حالة التوصيل» في §1). قسم التسلسل
> الذي كان هنا حُذف مع حزمة serialization في المسار 111 (2026-11-02).
>
> تصحيح عنوان: لا تستخدم هاتان الدالتان تعليمات متجهية (لا يوجد `core::arch` في أي ملف `.rs`
> من الشجرة). `validate_ascii_fast` يفحص ثمانية بايتات بقناع واحد من نوع `u64`، أي فحص
> كلمة-بكلمة وليس SIMD، ومصفوفة الاكتمال تسجّله تحت هذا الاسم بحالة `PARTIALLY_IMPLEMENTED`.
> بقي عنوان §10 بكلمة SIMD لأنه مقصد رابط الفهرس؛ هذه الملاحظة هي ما يجعل العبارة دقيقة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:511`

### 11. حاوية حقن التبعيات والرسم البياني (`Dependency Injection`) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:529`

بناء رسم بياني موجه غير دوري (DAG) للخدمات مع التحقق من عدم وجود دورات مفرغة وقت الإقلاع.
الواجهة العامة هي `DependencyGraph` (عقد تُبنى بـ `DependencyNode` وتُضاف بـ `add_node`)، والخطة
تُشتق بـ `compile_execution_plan()`: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:531`

> فُحص هذا المقطع بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether-dependency` بالمسار (exit 0 بلا
> تحذيرات). كتلة الوثيقة السابقة كانت `use aether_dependency::{DependencyContainer, DependencyScope};`
> ثم `container.register(...)` و`container.add_dependency(...)` و`container.resolve_build_order()`:
> لا `DependencyContainer` ولا هذه الدوال موجودة في الصندوق، و`DependencyScope` لا يحوي `Scoped` —
> الصيغ هي `Singleton` و`RequestScoped` و`Transient`. الخطة مرتّبة ترتيبًا طوبولوجيًا
> وحتميًا (min-heap على المعرّف) منذ إصلاح الحتمية، لا حسب ترتيب تكرار `HashMap`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:565`

### 12. بروتوكول WebSocket (RFC 6455) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:574`

الخادم يدعم WebSocket كاملاً: يتحقق من الـ handshake، ويكتب `101 Switching Protocols`، ثم
يشغّل المعالج مع connection driver يجمّع الرسائل المجزأة ويرد على `Ping` ويغلق الاتصال
بشكل صحيح. الترقية نفسها يطلبها **HTTP/1.1 فقط**: `Upgrade` آلية لا وجود لها في HTTP/1.0
(RFC 9110 §6.7) وسطرُ `101` الذي تكتبه الواجهة يسمّي تلك النسخة، فطلبُ ترقية بـ `HTTP/1.0`
يُرفض بـ `400` مؤطَّرًا بـ `HTTP/1.0` ولا تبدأ أي جلسة
(`an_http10_upgrade_request_is_refused_instead_of_switching_protocols`). الرسائل الافتراضية محدودة بـ 16 MiB للإطار والرسالة: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:576`

طلبات الـ handshake غير الصحيحة تُرفض قبل تنفيذ المعالج: `400` للمفتاح/الترويسات غير
الصالحة، و`426` مع `Sec-WebSocket-Version: 13` للإصدار غير المدعوم، و`405` لغير `GET`.
الضغط (permessage-deflate) غير مدعوم بعد. أمّا التفاوض على البروتوكول الفرعي (subprotocol) فمُسلَّم منذ
2026-10-29: `ws_subprotocols` على التطبيق أو المجموعة يعلن بروتوكولات المسار بترتيب تفضيلها،
ويُنتقى أول اسم معلن عرضه العميل في الترويسة `Sec-WebSocket-Protocol` وفق RFC 6455 §4.2.2
ويُعاد كتابته في `101`؛ ولا يُعاد إلا اسم أعلنه المسار، وعرضٌ لا يطابق شيئاً من المسارات
المعلِنة يُرفض `400` قبل أي جلسة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:600`

**البرمجيات الوسيطة تسري على طلب الترقية أيضاً** (PROB-0017، 2026-10-21). كان `app.ws` يسجّل
معَالَجه في خريطة لا تلمسها `wrap_with_middleware`، فكان مسار WebSocket لا ينفّذ أي طبقة وسيطة:
سلسلةُ تحققٍ تحمي كل مسار HTTP بينما كل مسار `app.ws` مكشوف، وقيمةُ `Extensions` يضعها حارسٌ
لا تصل إلى معالج الجلسة. الآن تُلفّ سلسلةُ المسار حول طلب الترقية ويمر عبر نفس مسار `dispatch`
(اعتماد الجدولة، مهلة الطلب، وتحويل panic إلى 500)، فالحارس يستطيع أن يختم `Extensions` أو أن يرفض
الترقية بردّه هو. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:608`

الترقية تتم فقط عندما ترجع السلسلة `101` الخاصة بالطرف النهائي دون تغيير؛ لذلك رفضُ الحارس نافذٌ
سواء أجاب **قبل** استدعاء `next` أو **بعد** انتظاره: `403` يُعاد بعد `next`، و`500` من panic بعد
`next`، و`504` من حارس يتوقف في طريق العودة — كل واحدة تُخدَم كما هي ولا تُسلَّم المقبس. الأدلة:
`a_websocket_upgrade_runs_the_app_middleware_chain` و
`a_middleware_can_refuse_a_websocket_upgrade` و
`a_middleware_that_answers_after_next_refuses_the_upgrade` و
`a_middleware_hanging_after_next_times_the_upgrade_request_out` و
`a_panicking_middleware_answers_the_upgrade_request_with_500` (panic قبل `next` وبعده)، و
`a_middleware_that_forks_the_chain_still_answers_the_upgrade_request` و
`a_middleware_that_abandons_the_chain_future_refuses_the_upgrade` و
`a_middleware_cannot_grant_or_revoke_a_websocket_upgrade` و
`group_middleware_wraps_the_upgrade_request_of_a_group_websocket_route` و
`middleware_registered_after_a_websocket_route_does_not_wrap_it`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:615`

أشكال السلاسل الغريبة محسومة بنفس القاعدة، لا بقاعدة جديدة: ما يراه العميل هو **ردّ الوسيط**.
وسيطٌ ينقل `next(req)` إلى `tokio::spawn` — أو ينافسُه بـ `select!` — قد يُكمل الطرف النهائي
بـ `101` ثم يردّ هو `202`، فيُخدَم `202` ولا يبدأ أي معالج جلسة. ووسيطٌ يبني مستقبَل السلسلة ثم
يُلقيه — دون أن يُنهيَه — يُخدَم رده هو ولا تبدأ جلسة. والآلية هنا مقيَسة بالعدسة المضادة لا
مفترَضة: استدعاء `next` يسجّل الطلب **بشكل متزامن**، لأن جسم إغلاق الطرف النهائي يعمل قبل أن يرجع
مستقبَله؛ فإلقاء المستقبَل لا يعني أن الطرف النهائي لم يُبلَغ، والذي يمنع التسليم هو **حالة الردّ**
الترجع به السلسلة لا بلوغ الطرف النهائي. لهذا كان الحارس مقارنة حالة (`chain_response.status == 101`)
ولم يكن علماً «طُرق الطرف النهائي». بدليل القياس: باستبدال الحارس بـ `.filter(|_| true)` — أي سلوك
«سلّم دائماً» القديم — يفشل اختبار التفرّع بـ `left: 101, right: 202` واختبار الإلقاء بـ
`left: 101, right: 503`، ويعبران مع الحارس الصحيح. أما استدعاء `next`
مرتين فغير قابل للكتابة أصلاً: `RequestContext` لا يشتق `Clone` و`next` يستهلكه، ولا مُنشئ عام له
(`from_parts` هو `pub(crate)`)، فالحالة خطأ ترجمة وليست سلوكاً غير مختبَر — والضمان النوعي أقوى من
اختبار. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:629`

حدود صريحة: الوسطاء لا يعدّلون `101` المُصنَّع — سطر المصافحة الذي تراه العميل عند ترقية **مقبولة**
تصنعه الواجهة البروتوكولية بعد رجوع السلسلة، فتمريرة CORS/ترويسات الأمان/الضغط لا تسري عليه. أما
`101` الذي يرجعه وسيطٌ من عند نفسه (`Response::status(101, ..)`) دون أن يصل الطرف النهائي، فهو
ادّعاءٌ بانتقال بروتوكولي لم يحدث: التسليم يحتاج سياق الطلب الذي يسجّله الطرف النهائي، ولا تسجيل هنا.
منذ 2026-10-22 ترفضه نواةُ الخدمة بـ `500 Internal Server Error` بدل أن ترسله، في فرعٍ واحد داخل
مسار WebSocket (`None if chain_response.status == 101 => Response::status(500, ..)`). القياسُ لا
التقدير: أُعطيَ الوسيطُ `101` يحمل `Upgrade` و`Connection` و`Sec-WebSocket-Accept` وجسماً JSON، فلم
يَنْجُ منه شيء — يستلم العميل `HTTP/1.1 500` بترويسات `X-Request-ID` و`Date` و`Content-Length: 0`
فقط، بلا جسم، وبلا جلسة، والمقبسُ نفسه يجيب طلباً تالياً بـ `200`. ويثبت الاختبارُ ذاته أن المسار
الصحيح سليم: من نفس الوسيط، حين يُستدعى `next` فعلاً، تخرج الترقية بـ `101` ورمز القبول القياسي في
RFC 6455 (`s3pPLMBiTxaQ9kYGzzhZRbK+xOo=`) وتبدأ الجلسة ويُعاد الإطار المسموع. ومنذ track 58 صارت
القاعدة على القيمة لا على الفرع: مخرج الردّ الواحد في النواة يستبدل **كل** `101` لم تصنعه الواجهة
لتسليم مقبس، فيأخذ `101` الذي يرجعه معالج على مسار عادي الجواب نفسه
(`a_101_without_a_handoff_is_never_served`)، ويعطي HTTP/2 الـ`500` ذاته بدل إعادة تعيين الدفق
(`a_101_from_a_middleware_is_refused_over_h2`) — وهذان الاختباران يسقطان دون الفحص. ويبقى المحصورُ هو
الفئة: `103` أو `418` على مسار WebSocket ما تزال تخرج من المسار العادي، وتوسيعُ الشرط إلى
`status < 200` يُسقط الاختبار بـ `left: 500, right: 103`. أما مسار WebSocket عبر HTTP/2 وh2c فيبقى
مرفوضًا بـ `400` قبل السلسلة، ولم يتغيّر عدد اختبارات `http2_e2e` بهذا الرفض: كان 35 قبل اختبار
track 58 و36 بعده، ثم 37 بعد اختبار track 67 المصاحب لحدّ التقطير، ثم 43 بعد اختبارات نهايات الجسم
المجزّأ (track 99)، ثم 49 بعد اختبارات الجسم المجزّأ عبر h2 (track 100b) في إعادة عدّ 2026-10-30، ثم 86 في إعادة عدّ 2026-11-06 على شجرة track 144
(وكان الرقم المكتوب هنا 29، أي أنه كان قديمًا قبل هذا التغيير أيضًا).
فالقيمة `101` ما يُصدره الإطار عند تسليم مقبس، لا ادّعاءٌ يتمنّكه وسيط؛
والقرارُ وتنفيذُه موثّقان في `PRODUCTION_READINESS_REPORT.md` §15 و
`.project-governance/notes/2026-10-21-improvement-register.md` بندَي A4 وA6. كذلك لا يعني الرفضُ
إلغاءَ عملٍ بدءه الحارس: إسقاط `JoinHandle` لسلسلة مُنشأة بـ `tokio::spawn` لا يوقفها — العميل يُجاب
والمقبس لا يُسلَّم ولا تبدأ جلسة، لكن الوسيط المُنشأ يستمر حتى ينتهي. إذن إذنُ التسليم قاعدةٌ على
الردّ لا مفتاح إيقاف؛ ومن يريد إيقاف العمل المُنشأ فعليه أن يلغيه بنفسه.
ولا يستطيع وسيطٌ إلغاء الترقية بتعديل ترويسات الطلب: منذ 0.2 لا حقلَ عاماً في
`RequestContext`، بل مخزنٌ واحد يُقرأ عبر `header`/`header_values`/`headers` فقط، فلا سطحَ
كتابةٍ يغيّر ما يقرأه المدقّق — الرفض يجب أن يكون استجابة تُعاد بها. وقد صار هذا **عقداً
موثّقاً** لا حادثة: كتلة `compile_fail,E0609` في وثائق `RequestContext` ترصد غياب الحقل،
ويؤكد اختبار السلك `a_middleware_cannot_grant_or_revoke_a_websocket_upgrade` أن السلسلة رأت
الأسطر وأن الوسيط لا يملك إلا الردّ. ولا شيء يلفّ الجلسة بعد تسليم المقبس. وهناك رفضان يسبقان
السلسلة
ولا قرار لطلبٍ وراءهما: `400` لمسار `app.ws` بلغه HTTP/2 (حاجز النقل `allows_upgrade`، RFC 7540 §8.1
يمنع الآلية هناك)، و`405` لغير `GET` على مسار `app.ws`. صار كلا الرافضين مُختبَراً على السلك بعدّاد
وسطاء (`a_non_get_on_a_websocket_route_is_refused_before_the_middleware_chain` واختبار HTTP/2 الممدّد
بنفس العدّاد)، وبُيّن أن العدّاد حيّ: تعطيل حاجز النقل جعل اختبار HTTP/2 يفشل بـ `left: 1, right: 0`
بينما بقيت الحالة `400` — أي أن الرواية القديمة التي تثبّت الحالة وحدها كانت عمياء عن هذا الخلل.
تصحيحٌ فرضه القياس: `405` لغير `GET` يصنعه **الموجِّه** لا نواة الخدمة، لأن `app.ws` يسجّل المسار
لـ `GET` فقط فلا يصل الطلب أصلاً إلى فرع WebSocket في `serve.rs`؛ فرعُ `serve.rs` حاجزٌ ثانٍ لا
يُبلَغ عبر الواجهة العامة، ولمّا جُعل قابلاً للبلوغ في بناءٍ مؤقت أجاب `405` قبل السلسلة فعلاً، وعطّلُه
سلّم `POST` بـ `101`. فالحارس سارٍ، والنِّسبة في المسودة السابقة كانت خاطئة. وانتبه
للفرق: `allows_upgrade` علمُ قدرةٍ على مستوى النقل لا فحصُ ترويسة لكل طلب، فـ `GET` عادي بلا
ترويسات ترقية على مسار `app.ws` **يمرّ بالسلسلة** و`400` يأتي من المدقّق بعدها — لا من حاجز قبلها.
**كسر سلوكي للمدمجين:** سلسلةُ تحققٍ كانت تحمي HTTP وحدها صارت الآن تحمي مسارات `app.ws` فعلاً،
فأي تطبيق كان يعتمد على مقبسٍ مفتوح خلف حارسٍ سيبدأ باستقبال رفض ذلك الحارس. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:643`

يمكن أيضاً استخدام محلل الإطارات المنخفض المستوى بدون أي حجز للذاكرة: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:691`

### 13. المولد التلقائي لمواصفات OpenAPI v3.1 - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:708`

> منذ المسار 108 (2026-10-31) لم يعد المخطط يدوياً بالضرورة: `AetherApp::openapi_spec(title,
> version)` تسأل الراوتر عن تسجيلاته (`RadixRouter::route_listing`) وتمرّرها إلى
> `aether::openapi::OpenApiSpec::from_routes`، فتنطبق الوثيقة على ما يجيبه الخادم فعلاً لا على ما
> يدّعيه ملف وصف. البناء اليدوي (`OpenApiSpec::new` مع `PathItem`/`Operation`) ما زال متاحاً وهو (ب). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:710`

### أ) الاشتقاق من تطبيق مسجَّل المسارات: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:715`

- مساره بقالب الراوتر نفسه، والقائمة مرتَّبة حسب `(المسار، الطريقة)`؛ `/assets/*filepath` يظهر
  بصيغة `{filepath}` لأن لا نموذج wildcard في OpenAPI. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:738`

- الطريقة بحرف صغير مفتاحاً داخل `PathItem`: خريطة `methods` لا حقلاً لكل فعل، حتى لا تُسقط
  الوثيقة تسجيلاً بطريقة لم يفكّر فيها من كتب الهيكل. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:740`

- `operationId` من الطريقة وكلمات القالب، مع `_2` ثم `_3` عند التصادم (`/a/b` و`/a_b` كلاهما
  `get_a_b`)؛ الرقم من الترتيب المرتَّب، فهو قابل لإعادة الإنتاج. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:742`

- كل `{slot}` في القالب يصبح معاملاً `in: path` مطلوباً من نوع `string`؛ و`{}` أو `{` بلا إغلاق
  لا يعلن شيئاً. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:744`

- مجموعة الحالات: `200` لمسار HTTP، و`101`/`400`/`426` لمسار `ws` المصنَّف بمعرّف المعالج لا
  بالطريقة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:746`

- لا مخطط لطلب ولا لاستجابة، ولا نوع محتوى، ولا الحالات التي يضيفها حارس أو `middleware` أو
  المعالج نفسه. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:751`

- `HEAD` و`OPTIONS` العام غائبتان: الخادم يجيبهما بلا تسجيل في الجدول. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:753`

- تسجيلان بطريقة `Method::Custom` بنفس اسم الطريقة على مسار واحد يندمجان في عملية واحدة، لأن
  خريطة الأفعال مفتاحها اسم الطريقة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:754`

> الكتلتان فُحصتا بـ `cargo check` بتاريخ 2026-10-31 في حزمة مؤقتة تعتمد `aether` بمسار محلي
> (exit 0 بلا تحذيرات). السلوك نفسه مثبَّت بـ 8 اختبارات في
> `tests/tests/openapi_derivation.rs`، و7 اختبارات وحدة في `aether-openapi`، و4 في `aether-router`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:757`

### ب) البناء اليدوي لوثيقة لا يولّدها الخادم: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:761`

> نصّ هذا المثال قبل المسار 108 كان `item.get = Some(get_users);` ولا يُترجم اليوم: `PathItem` لم
> يعد يحمل حقلاً لكل فعل بل `methods: BTreeMap<String, Operation>` خلف `#[serde(flatten)]`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:784`

### 14. محرك التشخيص الذكي (Terminal Diagnostics) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:789`

> حزمة observability ومؤقّت RequestTimer الذي كان مثالها وحده حُذفا في المسار 111
> (2026-11-02): صفر اعتماديات وصفر اختبارات. التشخيص الموصول بالإطار هو
> `Diagnostic Engine` في `aether-core`، وهو ما يبقى في هذا القسم بعدها. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:791`

### محرك التشخيص الملون للطرفية (Rich Terminal Diagnostics): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:795`

> هذان السطران ليسا زينة: كانا يطبعان `lsof -ti:3000 | xargs kill -9`، وهما أمران لا وجود لهما على
> Windows وهو النظام الوحيد الذي يُبنى عليه هذا الإطار. الكود نفسه يبنيهما الآن من المنفذ الذي فشل
> ومن نظام التشغيل (`port_holder_advice` في `framework/aether/src/app.rs`)، والمرشّح `LISTENING`
> لازم لأن `netstat` بلا مرشّح يعيد أيضًا اتصالات `TIME_WAIT` إلى نفس المنفذ وعمود الـ PID فيها صفر. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:809`

### 15. خدمة الملفات الثابتة والأصول (Static Files & Asset Serving) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:816`

يوفر Aether طريقتين مريحتين للغاية لخدمة الملفات الثابتة (CSS, JS, صور, خطوط): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:818`

### أ) خدمة أصل برمجي من الذاكرة مباشرة (`app.static_asset`): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:820`

الأسرع على الإطلاق لتضمين ملفات الـ CSS والـ JS داخل التطبيق (Zero-Disk-I/O): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:821`

> `include_bytes!` مسارها نسبي إلى ملف المصدر الذي يكتبها، والمستودع هنا لا يحوي
> `framework/static/css/learning.css` — فالكتلة تُترجَم (compiles) في مشروع القارئ الذي يملك هذا
> الملف، وتفشل في هذا المستودع لو لُصقت كما هي. الوسيط الثالث يجب أن يبقى `&'static [u8]`
> (وهو ما ينتجه `include_bytes!`)، بينما `static_file` تأخذ مسار القرص كـ `&'static str`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:827`

### 16. دمج محركات القوالب (Tera / Askama Template Engines) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:840`

يمكن دمج أي محرك قوالب HTML بسهولة تامة مع حالة التطبيق المشتركة `app.manage`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:842`

> Aether لا يحتوي محرك قوالب ولا يعتمد على `tera`: لا توجد `tera` في أي `Cargo.toml` ضمن هذا
> المستودع، فمثال هذه القائمة يفترض أنك أضفتها إلى اعتماديات تطبيقك (`tera = "1"`). فُحصت الكتلة
> كلها بـ `cargo check` في crate مؤقت عند `tera = "1"`، أي أن وجه Aether فيها
> (`Response::html_dynamic(String)` و`Response::json_status(u16, &'static str, impl Into<Bytes>)`
> و`req.state::<AppState>()` و`app.get_async(.., |req: RequestContext| async move)`) ووجوه
> `Tera`/`Context` كلها اسم موجود وطوابعه مطابقة — لكن لا يعني ذلك أن المستودع يعتمد على `tera`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:844`

### 17. مشروع إنتاجي متكامل شامل لجميع العناصر (Full Production Blueprint) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:881`

إليك كود خادم ويب إنتاجي متكامل جاهز للتشغيل يوضح دمج جميع الميزات في ملف واحد: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:883`

### 18. إنهاء TLS على نفس المنفذ (`aether::tls`) 🔒 - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:993`

الطبقة مبنية على `rustls` + `tokio-rustls` مع مزوّد التشفير `ring` (تُجنَّب `aws-lc-rs` لأنها
تُصرِّف شيفرة C عبر cmake، وهذا يجعل دعم Windows يعتمد على سلسلة أدوات خارجية). القرار بشأن
التشفير يُتَّخذ **لكل اتصال** لا لكل مستمع: أول ثلاث بايتات إن كانت `0x16 0x03` فالاتصال TLS،
وإلا فهو HTTP/1.1، لهذا يخدم المنفذ الواحد `http://` و`https://` معاً. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:995`

```rust
use aether::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // كل دوال التسجيل وبنائات TLS تستهلك التطبيق وتعيده (`self -> Self`)، فيُسلسَل الإعداد
    // كله — المسارات والنقل — في تعبير واحد. بصيغة الجملة يُعاد الربط: `app = app.get(...)`.
    let app = AetherApp::new()
        .get("/ping", |_| "pong")
        // الشهادة أولاً ثم المفتاح الخاص؛ المفتاح المُشفَّر أو غير المطابق لسلسلة الشهادات
        // يُرفض هنا في وقت البناء، لا عند أول client hello.
        .tls_from_files("/etc/ssl/leaf.pem", "/etc/ssl/leaf.key")?
        // اختياري: ارفض الاتصالات النصية بدل أن تجيبها على نفس المنفذ
        .require_tls(false);

    app.listen("0.0.0.0:3000").await?;
    Ok(())
}
```

- source: `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1000`

### أ) أسماء متعددة على منفذ واحد (SNI) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1020`

اسم المضيف يُطبَّع (حروف صغيرة، نقطة الجذر النهائية تُزال، رُفوض عنوان IP)، و`client hello`
باسم غير معروف أو بدون SNI يأخذ الـ catch-all بدل أن يفشل المصافحة. إذا لم تكن المجموعة تحتوي
catch-all فإن `build()` يُرجع خطأً بدل أن يبني خادماً يُسقط اتصالات عملاء لا يعرفهم. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1033`

### ب) إعادة تحميل الشهادات بدون إعادة تشغيل - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1037`

`replace_certificates` يتحقق من المجموعة الجديدة كاملةً ثم يُبدّل `Arc` واحداً: الفشل يترك
الشهادة الحيّة كما هي، والاتصال الذي بدأ المصافحة قبل التبديل يبقى على النسخة التي أخذها. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1044`

### ج) حدود هذه الطبقة (لا تُوصف كميزة موجودة) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1047`

- **ALPN يُعلن `h2` ثم `http/1.1`.** جسر HTTP/2 مُنفَّذ (§19)، فالإعلان يعكس ما يخدمه الخادم
  فعلاً. `TlsAcceptorBuilder::advertise_h2(false)` تُثبّت المنفذ على HTTP/1.1 وحده لبيئة تريد
  ترميزاً واحداً على السلك. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1048`

- **HTTP/2 فوق النص الصريح اختيارِي:** بدون `AetherApp::enable_h2c` فإن بادئة `PRI * HTTP/2.0`
  تُغلَق ولا تُجاب، لأن سطر حالة HTTP/1 هناك شيء لا يستطيع العميل تحليله. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1051`

- **الإبطال مُطبَّق محلياً بلا جلب:** `TlsCertSet::with_crl` يتحقق من توقيع القائمة بمُصدر
  السلسلة وصلاحيتها ويرفض الورقة المدرجة، و`TlsCertSet::with_ocsp` لا يُلصق إلا استجابة ناجحة
  تغطي هذه الورقة وتكون حالية وموقّعة من المُصدر أو من مُستجيب مُجاز بـ `id-kp-OCSPSigning`؛
  المادة غير الصالحة تُرفض عند التحميل. أما التحديث فمهمة المشغّل عبر `replace_certificates`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1053`

- **التحقق من الشهادة مسؤوليته العميل**: هذه الطبقة تحمّل مادة الخادم فقط، ولا تثق بأي عميل
  (no client auth). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1057`

- **المفاتيح الخاصة:** تُقرأ من القرص أو من بايتات في الذاكرة؛ لا شيء منها يُخزَّن في المستودع،
  واختبارات `tls_e2e` تولد CA وورقة كل تشغيل بـ `rcgen` (اعتماد تطويري فقط). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1059`

- **`WebSocket<TcpStream>` → `WebSocket<aether::transport::Stream>`:** كسر في الواجهة العامة
  لأن الجلسة المُرقَّاة قد تجري فوق مقبس TLS؛ الإصلاح اسمُ نوع واحد، و`Stream` مُصدَّر من
  جذر الصناديق ومن `prelude`. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1061`

الأدلة: 26 اختبار وحدة في `framework/aether/src/tls.rs` (15 منها للإبطال: ستة CRL وتسعة OCSP، وواحد يثبت أن العرض المشتق لا يحمل بايتات مفتاح خاص) و15 اختبار أسلاك حقيقية في
`framework/tests/tests/tls_e2e.rs` تشغّل مصافحة فعلية مقابل `AetherServer` حيّ: نص + TLS على
منفذ واحد، SNI، إعادة تحميل، رفض النص عند `require_tls`، وWSS حتى إطار الإغلاق. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1065`

### 19. الواجهة الأمامية HTTP/2 (`aether::http2`) 🧵 - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1071`

HTTP/2 في Aether **جسر** لا محرك مكتوب من الصفر: `h2` 0.4.20 يملك آلة حالة المسارات وHPACK
وترميز الإطارات وحساب تدفق النوافذ وPING/SETTINGS، وما يُكتب هنا هو الترجمة — رأس الطلب الذي
يُسلّمه `h2` يتحوّل إلى نفس `RequestParts` الذي يُنتجه مسار HTTP/1.1، فيُجاب الطلب الواحد من
تنفيذ واحد. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1073`

### أ) متى يُخدم HTTP/2 - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1078`

قرار الترميز يُتَّخذ **مرة واحدة** في `transport::establish` ويُعيد `Frontend::{Http1, Http2}`؛
حلقة الخادم تُوزّع على قيمتها ولا تُخمّن من المقبس لاحقاً (المقبس النصّي لا ALPN له ليُبلَغ عنه): - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1079`

- **فوق TLS:** عندما يتفق ALPN على `h2` (الإعلان الافتراضي `h2` ثم `http/1.1`). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1081`

- **فوق النص الصريح:** فقط على منفذ اختار ذلك صراحة، بالمعرفة القَبْلية من RFC 9113 §3.3: - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1082`

الإطفاء: `TlsAcceptorBuilder::advertise_h2(false)` تُثبّت TLS على HTTP/1.1، و`require_tls(true)`
تُغلق كل اتصال نصّي — بما فيه اتصال يحمل بادئة HTTP/2. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1089`

### ب) ما يملكه الخادم - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1092`

- **المال:** كل مسار مُقبَل يُعيد تسعير تسجيل الاتصال بما يحمله فعلاً (`STREAM_BASE_MEMORY`
  زائد بايتات الجسم وصولاً إليها)، فمسار لا يغطيه ميزانية الذاكرة يُرفض بـ 503 بينما تكمل
  المسارات الحيّة على نفس المقبس — دون أن يُسرق منها. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1093`

- **رأس الرد** يُصفّى ضد `FORBIDDEN_FIELDS` قبل السلك، لأن `h2` يُجيب حقلًا خاصّاً بالاتصال
  بخطأ مستخدم يُصفّر المسار: معالج وضع `Connection: close` لأجل HTTP/1 لا يجب أن يدمّر ردّه نفسه
  فوق h2. اتجاه **الطلب** لا يحتاج تصفية: `h2` يرفض تلك الحقول قبل المعالج (مُتحقَّق بإطارات
  HEADERS مكتوبة يدوياً). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1096`

- **المصافحة** محدودة بـ `read_timeout` على المسارين، فالعميل الذي يرسل البادئة ثم يتوقف يُغلق
  ولا يُحتجز. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1100`

- **الإغلاق** يبدأ بـ `graceful_shutdown()` (GOAWAY) ويظل يقبل ويُصرِّف حتى تنهي المسارات
  الجارية داخل نفس ميزانية التصريف التي يعطيها المنفذ لمقبس يصرف. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1102`

### ج) حدود هذه الطبقة (لا تُوصف كميزة موجودة) - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1105`

- **`Upgrade: h2c` غير مُنفَّذ وعن قصد:** RFC 9113 §3.1 يُهمل رمز الترقية هذا و`HTTP2-Settings`،
  وRFC 7540 §3.2 يطلب أن يُجاب طلب الترقية نفسه كمسار 1 نصف-مغلق ضمنيّاً — حالة لا تُصنعها
  `h2`، فتطبيقها يعني كتابة التبديل يدوياً فوق حلقة HTTP/1. العميل الذي يريد HTTP/2 نصيّاً يرسل
  البادئة. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1106`

- **WebSocket لا يصل عبر HTTP/2:** لا آلية ترقية في RFC 9113 §8.1، فمسار `app.ws` المُبلَّغ عبر
  h2 يُجاب **400** بدل أن يتظاهر بالتبديل. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1110`

- **لا دفع من الخادم (server push):** مُهمل في RFC 9113 §3.6 و§10.8. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1112`

- **كل شيء مُخزَّن:** الأجسام والأجزاء تُقرأ كاملة قبل المعالج، كما في HTTP/1. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1113`

الأدلة: 14 اختبار وحدة في `framework/aether/src/http2.rs` (معدودة من سماتها في 2026-10-30:
5 لرأس الطلب، 6 لتسعير جسم الاستجابة، 1 لحدّ التصريف، و2 لمسار الرفض وصياغة 413) و49 اختبار سلك حقيقي في
`framework/tests/tests/http2_e2e.rs` (معدودة من سمات الاختبار نفسها في 2026-10-30:
`grep -c tokio::test`): أكثرها يفتح اتصالاً عبر `H2Client::connect` فوق TLS بـ ALPN `h2` أو عبر
`H2Client::connect_plain` فوق النص الصريح h2c، وبعضها يكتب الإطارات بنفسها أو يفتح مقبساً خاماً
(إغلاق البادئة، واختبارا حدّ التفرّع اللذان يشتركان في مساعد تجاوز واحد، وإطارات HEADERS وRST_STREAM
يدوية)، ثم تشغيل
المثال `cargo run -p aether-tests --example h2_interop_server -- 18443` و`... 18444 h2c` مقابل
عملاء لا يستخدمون نفس المكتبات: Node.js 24.18 (`http2`/nghttp2) فوق TLS، وpython-h2 + hyperframe +
hpack فوق النص الصريح (20/20)، وإطارات HEADERS مكتوبة يدوياً بـ hpack (8/8) لحقول RFC 9113 §8.2.2.
**Linux وmacOS لم يُختبَرا بعد** — كل ما سبق قياس على Windows. - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1115`

تم إنشاء هذا التوثيق ليكون دليلاً مرجعياً دائماً داخل مجلد التوثيق في المشروع (`framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md`). - `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:1129`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 📚 التوثيق الشامل والرسمي لإطار عمل Aether Web Framework ⚡ | 1 | 11 |
| المرجع الكامل لكافة عناصر، مكونات، وصناديق إطار العمل مع أمثلة عملية شاملة | 15 | 0 |
| 📑 جدول المحتويات (Table of Contents) | 19 | 19 |
| 1. نظرة عامة على بنية الإطار وهندسته | 42 | 26 |
| 2. التثبيت والإعداد في المشاريع | 75 | 1 |
| 3. عنصر التطبيق الأساسي (`AetherApp`) | 95 | 9 |
| 4. محرك المسارات والمعالجات (Routing Engine) | 134 | 0 |
| أ) المعالجات المتزامنة السريعة (Synchronous Handlers): | 136 | 3 |
| ب) المعالجات غير المتزامنة (Asynchronous Handlers): | 148 | 1 |
| ج) استخراج وتحويل متغيرات المسار (Dynamic Route Parameters & Typed Parsing): | 163 | 1 |
| د) تجميع المسارات مع دعم كامل لجميع أفعال REST (`Route Grouping`): | 185 | 1 |
| 5. سياق الطلب واستخراج البيانات (`RequestContext`) | 203 | 1 |
| قيم تخصّ طلباً واحداً فقط (`Extensions`) | 248 | 16 |
| 6. نظام الاستجابات والتحويل التلقائي (`Response & IntoResponse`) | 298 | 0 |
| أ) بناء الاستجابات عبر `Response`: | 299 | 0 |
| ب) التحويل التلقائي (`IntoResponse`): | 336 | 29 |
| 7. إدارة الحالة المشتركة للتطبيق (`Global Application State`) | 370 | 2 |
| 8. البرمجيات الوسيطة والأمان (`Middleware & Security`) | 412 | 0 |
| أ) تفعيل ترويسات الأمان المتقدمة تلقائياً: | 414 | 0 |
| ب) تفعيل سياسة تبادل الموارد (CORS): | 420 | 0 |
| ج) المقارنة في زمن ثابت لمنع هجمات التوقيت (`constant_time_eq`): | 431 | 3 |
| د) التحقق من توقيع JWT: | 446 | 0 |
| هـ) أين يُحفظ السرّ: لا نوع مغلِّف في الإطار (غير هدف مقصود، المسار 103): | 458 | 15 |
| 9. محرك الذاكرة فائق السرعة (`RequestArena`) | 480 | 10 |
| 10. التحقق السريع بـ SIMD | 509 | 7 |
| أ) الفحص السريع بقناع `u64` (كلمة-بكلمة، لا تعليمات متجهية): | 519 | 0 |
| 11. حاوية حقن التبعيات والرسم البياني (`Dependency Injection`) | 529 | 9 |
| 12. بروتوكول WebSocket (RFC 6455) | 574 | 93 |
| 13. المولد التلقائي لمواصفات OpenAPI v3.1 | 708 | 4 |
| أ) الاشتقاق من تطبيق مسجَّل المسارات: | 715 | 18 |
| ب) البناء اليدوي لوثيقة لا يولّدها الخادم: | 761 | 2 |
| 14. محرك التشخيص الذكي (Terminal Diagnostics) | 789 | 3 |
| محرك التشخيص الملون للطرفية (Rich Terminal Diagnostics): | 795 | 4 |
| 15. خدمة الملفات الثابتة والأصول (Static Files & Asset Serving) | 816 | 1 |
| أ) خدمة أصل برمجي من الذاكرة مباشرة (`app.static_asset`): | 820 | 5 |
| ب) خدمة ملف مباشرة من القرص الصلب (`app.static_file`): | 832 | 0 |
| 16. دمج محركات القوالب (Tera / Askama Template Engines) | 840 | 7 |
| 17. مشروع إنتاجي متكامل شامل لجميع العناصر (Full Production Blueprint) | 881 | 1 |
| 18. إنهاء TLS على نفس المنفذ (`aether::tls`) 🔒 | 993 | 23 |
| أ) أسماء متعددة على منفذ واحد (SNI) | 1020 | 3 |
| ب) إعادة تحميل الشهادات بدون إعادة تشغيل | 1037 | 2 |
| ج) حدود هذه الطبقة (لا تُوصف كميزة موجودة) | 1047 | 19 |
| 19. الواجهة الأمامية HTTP/2 (`aether::http2`) 🧵 | 1071 | 4 |
| أ) متى يُخدم HTTP/2 | 1078 | 6 |
| ب) ما يملكه الخادم | 1092 | 11 |
| ج) حدود هذه الطبقة (لا تُوصف كميزة موجودة) | 1105 | 20 |

per-file cap: 577 quoted decision lines

