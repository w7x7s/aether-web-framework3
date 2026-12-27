# 09. المرجع الشامل لدوال وكائنات Aether البرمجية (API Reference)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/09_api_reference.md`
- role: docs / kind: markdown / status: live
- size: 44.0 KiB, 629 line(s), sha256 `1c3f320f07f4`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- يوثق هذا الدليل باللغة العربية جميع الكائنات (Structs)، الدوال (Methods)، الواجهات (Traits)، والأنماط البرمجية التي يحتاجها المطور لبناء وتطوير التطبيقات والخدمات السحابية باستخدام إطار عمل **Aether**. - `docs/09_api_reference.md:3`

## Headings

- ## 5. مجموعات المسارات والمسارات الثابتة (`RouteGroup & Static Assets`)
- ### تجميع المسارات (Route Grouping):
- ### حالة المجموعة والموجّه القابل للتركيب (`RouteGroup::manage` و `Router`):
- ### خدمة الأصول الثابتة المدمجة (Embedded Static Assets):
- ## 6. كائن حدود وأمان الخادم (`ServerLimits & AetherConfig`)
- ### واجهة التشغيل: `AetherConfig`
- ## 7. البرمجيات الوسيطة والأمان (`Middleware & Security`)
- ### 1. تفعيل CORS:
- ### 2. تفعيل ترويسات الأمان (HSTS, CSP, X-Frame-Options):
- ### 3. خلف وسيط عكسي (Trusted proxies):
- ### 4. المصادقة بحامل التوكن (Bearer authentication):
- ### 5. الحماية من CSRF (التحقق المزدوج الموقَّع):
- ### 6. الكوكيز الموقَّعة (`CookieSigner`):
- ## 8. حقن التبعيات والحالة المشتركة (`Dependency Injection & AppStateContainer`)

## Key lines (verbatim)

- [verdict] هذه الكتلة فُحصت بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether` بالمسار (exit 0 بلا تحذيرات). كانت سابقًا تُرفض: `AetherApp` لا يُرى بدون `use aether::prelude::*;`، ومعالم `get_async` يجب أن تُعلَّم (`|req: RequestContext|`) لأن عدد الأنواع وأحجامها في `Handler<Args>` تُقرأ من توقيع الـ closure ولا يمكن استنتاجها من مكان الاستدعاء. - `docs/09_api_reference.md:626`

## Decision coverage (verbatim)

### 09. المرجع الشامل لدوال وكائنات Aether البرمجية (API Reference) - `docs/09_api_reference.md:1`

يوثق هذا الدليل باللغة العربية جميع الكائنات (Structs)، الدوال (Methods)، الواجهات (Traits)، والأنماط البرمجية التي يحتاجها المطور لبناء وتطوير التطبيقات والخدمات السحابية باستخدام إطار عمل **Aether**. - `docs/09_api_reference.md:3`

### 📑 فهرس الكائنات والمكونات - `docs/09_api_reference.md:7`

1. [كائن التطبيق الأساسي (`AetherApp`)](#1-كائن-التطبيق-الأساسي-aetherapp) - `docs/09_api_reference.md:9`

2. [واجهة تحويل الاستجابات الموحدة (`IntoResponse`)](#2-واجهة-تحويل-الاستجابات-الموحدة-intoresponse) - `docs/09_api_reference.md:10`

3. [كائن سياق الطلب (`RequestContext`)](#3-كائن-سياق-الطلب-requestcontext) - `docs/09_api_reference.md:11`

4. [كائن بناء الاستجابة (`Response`)](#4-كائن-بناء-الاستجابة-response) - `docs/09_api_reference.md:12`

5. [مجموعات المسارات والمسارات الثابتة (`RouteGroup & Static Assets`)](#5-مجموعات-المسارات-والمسارات-الثابتة-routegroup--static-assets) - `docs/09_api_reference.md:13`

6. [كائن حدود وأمان الخادم (`ServerLimits & AetherConfig`)](#6-كائن-حدود-وأمان-الخادم-serverlimits--aetherconfig) - `docs/09_api_reference.md:14`

7. [البرمجيات الوسيطة والأمان (`Middleware & Security`)](#7-البرمجيات-الوسيطة-والأمان-middleware--security) - `docs/09_api_reference.md:15`

8. [حقن التبعيات والحالة المشتركة (`Dependency Injection & AppStateContainer`)](#8-حقن-التبعيات-والحالة-المشتركة-dependency-injection--appstatecontainer) - `docs/09_api_reference.md:16`

### 1. كائن التطبيق الأساسي (`AetherApp`) - `docs/09_api_reference.md:20`

كائن `AetherApp` هو المدخل الرئيسي لتسجيل المسارات، إضافة البرمجيات الوسيطة، إدارة الحالة وحقن التبعيات، وإطلاق خادم الويب. - `docs/09_api_reference.md:22`

### `AetherApp::new() -> Self` - `docs/09_api_reference.md:26`

* **الوصف:** ينشئ تطبيق Aether جديد بالإعدادات الافتراضية. - `docs/09_api_reference.md:27`

* **مثال:** - `docs/09_api_reference.md:28`

### `AetherApp::with_config(config: AetherConfig) -> Self` - `docs/09_api_reference.md:33`

* **الوصف:** ينشئ تطبيقاً بالحدود التي يعبّر عنها `AetherConfig` (حجم الجسم والترويسات، عدد أسطر
  الترويسة، سقف تدفقات HTTP/2، مهلات الطلب/الاستجابة/keep-alive، `X-Request-ID`). الحقول الرقمية
  تُترجَم كلها عبر اشتقاق واحد إلى `ServerLimits`. أما `workers` فيُطبَّق فقط حين يبني التطبيق
  وقت تشغيله بنفسه عبر `app.run(...)`؛ `listen` و`bind` و`serve` تعمل على وقت تشغيل المُضيف ولا
  يمكنها تغيير عدد عمّاله. و`max_connections` و`read_timeout` و`tls_handshake_timeout` لا تُضبط من هنا. - `docs/09_api_reference.md:34`

* **مثال:** - `docs/09_api_reference.md:39`

### `app.run(addr: &str) -> Result<(), Box<dyn Error + Send + Sync>>` - `docs/09_api_reference.md:47`

* **الوصف:** نقطة تشغيل تحجز الخيط الحالي: تبني وقت تشغيل Tokio من `config.workers` ثم تخدم حتى
  إشعار الإيقاف. وهي **النقطة الوحيدة** التي يطبَّق فيها عدد العمّال (و`AETHER_WORKERS`)؛ إذا
  استُدعيت من داخل وقت تشغيل قائم تُرجِع خطأً بدلاً من أن ينهار، لأن أوقات التشغيل لا تتداخل.
  `listen` و`bind` و`serve` تبقى على وقت تشغيل المُضيف كما هو. - `docs/09_api_reference.md:48`

* **مثال:** - `docs/09_api_reference.md:52`

### `app.manage<T: Send + Sync + 'static>(mut self, state: T) -> Self` - `docs/09_api_reference.md:65`

* **الوصف:** تسجيل كائن حالة أو خدمة مشتركة داخل حاوية حقن التبعيات المتوافقة مع تعدد الخيوط ($O(1)$ TypeId DI).
  كل دوال التسجيل والإعداد تأخذ `self` وتعيد `Self`، فتُسلسَل في تعبير واحد أو تُستدعى على الشكل
  `app = app.manage(...)`؛ استدعاؤها كجملة وحدها ينقل `app` ويُسقط الناتج فيرفضه المترجم عند أول
  استخدام لاحق (خطأ نقل، لا مسار مفقود صامت). - `docs/09_api_reference.md:66`

* **مثال:** - `docs/09_api_reference.md:70`

### دوال تسجيل المسارات المتزامنة وغير المتزامنة: - `docs/09_api_reference.md:77`

يدعم Aether تسجيل المسارات المتزامنة (Sync) فائقة السرعة للمهام البسيطة، وغير المتزامنة (Async) للمهام التي تتطلب `.await`: - `docs/09_api_reference.md:79`

### `app.get(path, handler)` و `app.get_async(path, handler)` - `docs/09_api_reference.md:81`

* **الوصف:** تسجيل مسار لطلبات `GET`. الدالة يمكن أن تعيد أي نوع يطبق `IntoResponse`، وهي ستة أنواع
  مطبّقة في الشجرة: `Response`، `&'static str`، `String`، `(u16, &'static str)`، `(u16, String)`،
  و`Result<T, E>` حيث `T: IntoResponse` و`E: IntoResponseError` (`aether/src/app.rs:156-199`: سمة
  يطلَب منها `error_status` وحدها، و`error_code` و`error_detail` و`redacted_detail` بقيم افتراضية —
  وهي ليست `IntoResponse` حتى لا تصير `Err` إجابة 200). رسالة 5xx المحجوبة لا تُرسَل للعميل، لكنها
  تُسلَّم إلى مراسل الأخطاء إن ثُبِّت، مقترنة بمعرّف `X-Request-ID` نفسه:
  `aether::set_error_reporter(|r: &aether::ErrorReport| ...)` يُثبَّت مرة واحدة ويعيد
  `Result<(), ReporterAlreadySet>`؛ `ErrorReport` يحمل `request_id: Option<&str>` و`status` و`code`
  و`detail`. النوع الذي يحجب رسالته يبقى صامتًا افتراضيًا: `redacted_detail` تعيد `None` حتى
  يُفعِّلها صاحب النوع. نوع `Json` العام هو مُستخرِج
  (extractor) يُقرأ به جسم الطلب، ولا يطبّق `IntoResponse`، فلا يمكن إرجاع `Json<T>` من معالج. - `docs/09_api_reference.md:82`

* **مثال:** - `docs/09_api_reference.md:93`

  ```rust
  // متزامن (Zero-overhead Synchronous)
  app = app.get("/health", |_req| "OK");

  // غير متزامن (Async Handler with .await)
  // المعالج الذي يستقبل السياق مباشرة يجب أن يعلّم وسيطه: |req: RequestContext|
  app = app.get_async("/users/{id}", |req: RequestContext| async move {
      let id = req.param("id").unwrap_or("0");
      format!(r#"{{"id":"{}"}}"#, id)
  });
  ```

- source: `docs/09_api_reference.md:94`

### `app.post(path, handler)` و `app.post_async(path, handler)` - `docs/09_api_reference.md:106`

* **الوصف:** تسجيل مسار لطلبات `POST`. - `docs/09_api_reference.md:107`

* **مثال:** - `docs/09_api_reference.md:108`

### `app.put(path, handler)` و `app.put_async(path, handler)` - `docs/09_api_reference.md:118`

* **الوصف:** تسجيل مسارات لطلبات `PUT` (تحديث كامل للمورد). - `docs/09_api_reference.md:119`

### `app.delete(path, handler)` و `app.delete_async(path, handler)` - `docs/09_api_reference.md:121`

* **الوصف:** تسجيل مسارات لطلبات `DELETE` (حذف الموارد). - `docs/09_api_reference.md:122`

### `app.patch(path, handler)` و `app.patch_async(path, handler)` - `docs/09_api_reference.md:124`

* **الوصف:** تسجيل مسارات لطلبات `PATCH` (تحديث جزئي للمورد). - `docs/09_api_reference.md:125`

### `app.openapi_spec(title: &str, version: &str) -> OpenApiSpec` - `docs/09_api_reference.md:127`

* **الوصف:** يولّد مخطّط OpenAPI 3.1 من جدول المسارات الذي يجيب الطلبات فعلاً، لا من نسخة يدوية
  تُكتب بجانبه فتتفارقان. كل تسجيل يُدرَج بمساره المُعرَّب (`/assets/{filepath}` بدل
  `/assets/*filepath`)، باسم فعلته صغيرًا (`get` و`post` و`put` و`delete` و`patch` والفعل المسجَّل
  به فعليًا عدا ذلك)، بمعرف عملية ثابت، وببارامتر `in: path` مطلوب لكل `{slot}` في مساره. - `docs/09_api_reference.md:128`

* **ما لا يعرفه الجدول:** لا مخطّط لجسم الطلب ولا لنوع الاستجابة — المعالج لم يُقرأ؛ و`HEAD`
  والإجابة العامة لـ `OPTIONS` غائبتان لأنهما جوابان بلا تسجيل؛ ومسار `ws` يجيب بـ `101` و`400`
  و`426` لا بـ `200` الذي تجيبه بقية المسارات. - `docs/09_api_reference.md:132`

* **الترتيب تعهّد:** المستند مبنيّ من قائمة مرتَّبة بـ (المسار، الفعل)، فجمع نفس المسارات بترتيب
  تسجيل مختلف يعطي نفس المستند، ولا يعتمد معرّف عملية على تجزئة. - `docs/09_api_reference.md:135`

* **لا يُخدَم تلقائيًا:** لا يوجد `GET /openapi.json` في الإطار؛ الدالة تُعيد القيمة وقرار نشر شكل
  API داخلي يبقى للمستخدم. - `docs/09_api_reference.md:137`

* **مثال:** - `docs/09_api_reference.md:139`

الأدلة: 8 اختبارات على الأسلاك في `framework/tests/tests/openapi_derivation.rs`، و6 اختبارات وحدة
في `framework/openapi/src/lib.rs`، و4 اختبارات `route_listing` داخل `framework/router/src/trie.rs`،
وخصيصة `the_route_listing_returns_every_registration_with_its_own_names` في
`framework/router/tests/router_properties.rs`. - `docs/09_api_reference.md:145`

### 2. واجهة تحويل الاستجابات الموحدة (`IntoResponse`) - `docs/09_api_reference.md:152`

تتيح واجهة `IntoResponse` للمعالجات إرجاع أنواع بيانات مرنة ومباشرة دون الحاجة لبناء كائن `Response` يدوياً في كل مرة: - `docs/09_api_reference.md:154`

### الأنواع المدعومة افتراضياً: - `docs/09_api_reference.md:162`

1. **`Response`**: إرجاع كائن الاستجابة الكامل مباشرة. - `docs/09_api_reference.md:163`

2. **`&'static str`**: يتم تحويله تلقائياً إلى استجابة `200 OK` بنوع `text/plain; charset=utf-8`. - `docs/09_api_reference.md:164`

3. **`String`**: يتم تحويله إلى استجابة `200 OK` نصية. - `docs/09_api_reference.md:165`

4. **`(u16, &'static str)`**: تعيين رمز الحالة والنص (مثال: `(201, "Created")` أو `(404, "Not Found")`). - `docs/09_api_reference.md:166`

5. **`(u16, String)`**: تعيين رمز الحالة مع نص ديناميكي. - `docs/09_api_reference.md:167`

6. **`Result<T, E>`**: إذا كانت النتيجة `Ok` يتم تحويل `T` إلى استجابة، وإذا كانت `Err` فالاستجابة
   من نوع الخطأ نفسه عبر `IntoResponseError` (`framework/aether/src/app.rs:156-199`): الحالة من
   `error_status` و`code` من صنفها، و`&'static str` و`String` تجيب 400 بصيغة JSON تحتوي رسالة
   الخطأ، و`AetherError` تجيب 400/404/405/413/417/431/500/504 بحسب الحالة مع إخفاء الرسالة على 5xx
   (والرسالة المخفية تُسلَّم إلى `aether::set_error_reporter` إن ثُبِّت، بمعرّف `X-Request-ID`). - `docs/09_api_reference.md:168`

### 3. كائن سياق الطلب (`RequestContext`) - `docs/09_api_reference.md:176`

يمثل `RequestContext` كافة البيانات والمعلومات الواردة مع الطلب، مع توفير دوال مساعدة لاستخراج البيانات بسرعة وبدون حجز ذاكرة غير ضروري (Zero-Leak RAII). - `docs/09_api_reference.md:178`

### أهم الحقول (Fields): - `docs/09_api_reference.md:180`

* `ctx.path: String` - مسار الطلب بعد التنقية (مثال: `"/api/v1/users"`). - `docs/09_api_reference.md:181`

* `ctx.raw_uri: String` - الرابط الأصلي الكامل بما فيه معلمات الاستعلام. - `docs/09_api_reference.md:182`

* `ctx.query_str: Option<String>` - نص الـ Query String إن وجد. - `docs/09_api_reference.md:183`

* `ctx.method: Method` - نوع أسلوب الطلب (`Method::Get`, `Method::Post`, إلخ). - `docs/09_api_reference.md:184`

* `ctx.body: Bytes` - بايتات جسم الطلب كـ Zero-Copy slice. - `docs/09_api_reference.md:185`

* `ctx.request_id: String` - معرّف فريد لكل طلب لتتبعه (مثل `req_000000000001`). - `docs/09_api_reference.md:186`

* `ctx.headers()` - مكرِّر على كل حقول الطلب بصيغة `(اسم بحروف صغيرة، أول سطر)`; المخزن نفسه خاص
  ولا يوجد أي طريق للكتابة عليه. الحقول المتكررة كاملة عبر `ctx.header_values(name)`، و`ctx.header(name)`
  يعيد **أول** سطر بمقارنة غير حساسة لحالة الأحرف. الأسماء تُطبَّع إلى أحرف صغيرة، فلا يُحفظ شكل
  الاسم كما وصل. هذه الواجهة للقراءة فقط عمداً: وسيط لا يستطيع منح ترقية WebSocket ولا سحبها بتعديل
  ترويسة، والرفض يكون بجواب مُعاد. البيانات الخاصة بالطلب تُمرَّر عبر `ctx.extensions_mut()`. - `docs/09_api_reference.md:187`

* `ctx.params: HashMap<String, String>` - معلمات المسار الديناميكية المستخرجة. - `docs/09_api_reference.md:192`

### `ctx.param(key: &str) -> Option<&str>` - `docs/09_api_reference.md:198`

* **الوصف:** استخراج قيمة معلمة مسار ديناميكية. الصيغة الوحيدة التي يراها الـ trie كمعلمة هي `{id}`؛
  `:id` يبقى مقطعًا حرفيًا ولا يُطابَق. - `docs/09_api_reference.md:199`

### `ctx.param_parse<T: FromStr>(key: &str) -> Option<T>` - `docs/09_api_reference.md:202`

* **الوصف:** استخراج وتحويل معلمة المسار مباشرة إلى نوع محدد (مثل `u64`, `i32`, `bool`). - `docs/09_api_reference.md:203`

* **مثال:** - `docs/09_api_reference.md:204`

### `ctx.query(key: &str) -> Option<&str>` - `docs/09_api_reference.md:209`

* **الوصف:** استخراج قيمة معلمة استعلام من الرابط (`?search=rust&page=1`). - `docs/09_api_reference.md:210`

### `ctx.query_parse<T: FromStr>(key: &str) -> Option<T>` - `docs/09_api_reference.md:212`

* **الوصف:** استخراج وتحويل معلمة الاستعلام إلى نوع رقمي أو منطقي. - `docs/09_api_reference.md:213`

### `ctx.queries() -> HashMap<&str, &str>` - `docs/09_api_reference.md:215`

* **الوصف:** استرجاع جميع معلمات الاستعلام كقاموس مفتاح-قيمة بدون استهلاك ذاكرة إضافية. - `docs/09_api_reference.md:216`

### `ctx.cookie(name: &str) -> Option<&str>` - `docs/09_api_reference.md:218`

* **الوصف:** استخراج قيمة ملف تعريف الارتباط (Cookie) بالاسم مباشرة من ترويسة `Cookie`. القيمة كما
  كتبها العميل: يقرؤها العميل ويغيّرها، فلا تصلح مرجعاً لصلاحية شيء. تُقرأ كل أسطر `Cookie` المتكررة
  كوعاء واحد (RFC 9113 §8.2.3 يسمح للعميل بتجزئة الكوكيز على حقول متكررة، وRFC 6265 §5.4 يضمّ الوعاء
  كله في حقل واحد)، وأول ظهور للاسم هو الذي يُعاد حين يتكرر عبر الأسطر. لرفض التكرار بدل الاختيار
  استخدم `signed_cookie`. للتوقيع اقرأ القسم 7، البند 6. - `docs/09_api_reference.md:219`

* **مثال:** - `docs/09_api_reference.md:224`

### `ctx.signed_cookie(signer: &CookieSigner, name: &str) -> SignedCookie` - `docs/09_api_reference.md:229`

* **الوصف:** قراءة كوكي موقَّع بقيمة لا يقررها العميل. يعيد `Present(payload)` حين حمل الطلب هذا
  الاسم مرة واحدة وتحقّق وسمه، و`Absent` حين لم يحمله، و`Invalid` حين حمله ولم يتحقّق، و`Ambiguous`
  حين حمله مرتين — فلا يُحسم التعارض بأخذ واحدة منهما. اسم الكوكي داخل الوسم، فقيمةٌ وُقّعت لاسم
  لا تُقرأ تحت اسم آخر. التوقيع سلامة لا سرّية: الحِمل base64url والعميل يقرؤه. - `docs/09_api_reference.md:230`

* **مثال:** - `docs/09_api_reference.md:234`

### `ctx.form_data() -> HashMap<String, String>` - `docs/09_api_reference.md:243`

* **الوصف:** فك تشفير بيانات النماذج (`application/x-www-form-urlencoded`) مباشرة من جسم الطلب مع معالجة الـ URL Decoding تلقائياً. - `docs/09_api_reference.md:244`

### `ctx.header(name: &str) -> Option<&str>` - `docs/09_api_reference.md:246`

* **الوصف:** قراءة قيمة ترويسة معينة من ترويسات الطلب (غير حساسة لحالة الأحرف Case-Insensitive). - `docs/09_api_reference.md:247`

### `ctx.body_str() -> Result<&str, Utf8Error>` - `docs/09_api_reference.md:249`

* **الوصف:** قراءة جسم الطلب كنص `&str` بترميز UTF-8 بدون أي عمليات نسخ للذاكرة. - `docs/09_api_reference.md:250`

### `ctx.json<T: DeserializeOwned>() -> Result<T, serde_json::Error>` - `docs/09_api_reference.md:252`

* **الوصف:** فك تشفير جسم الطلب من صيغة JSON مباشرة إلى بنية بيانات Rust. - `docs/09_api_reference.md:253`

### `ctx.state<T: Send + Sync + 'static>() -> Option<Arc<T>>` - `docs/09_api_reference.md:255`

* **الوصف:** استرجاع مرجع الخدمة أو الحالة المشتركة المحقونة بنظام الـ DI عبر نوعها `T`. - `docs/09_api_reference.md:256`

### `ctx.peer_addr() -> Option<SocketAddr>` - `docs/09_api_reference.md:258`

* **الوصف:** عنوان الطرف الآخر على المقبس كما وصل، دون أي قراءة لترويسات التمرير. هذا هو العنوان
  الذي يتحدث به الخادم فعلاً، ويبقى صحيحاً حتى خلف وسيط عكسي — لكنه حينها عنوان الوسيط نفسه. - `docs/09_api_reference.md:259`

### `ctx.client_addr() -> Option<IpAddr>` - `docs/09_api_reference.md:262`

* **الوصف:** العنوان الذي عُزي إليه الطلب بعد حل سلسلة التمرير. بلا قائمة وكلاء موثوقين يعيد عنوان
  المقبس؛ ومتى ضُبطت القائمة يعيد أول قفزة غير موثوقة في السلسلة (اقرأ القسم 7، البند 3). هو أيضاً
  المفتاح الذي تستخدمه محدِّدات المعدل، فيحصل كل عميل خلف الوسيط على سطلته الخاصة. - `docs/09_api_reference.md:263`

### `ctx.extension::<T>() -> Option<&T>` - `docs/09_api_reference.md:267`

* **الوصف:** قراءة قيمة من امتدادات الطلب بسياق نوعها. طبقة المصادقة بحامل التوكن تضع `Principal`
  هنا قبل تشغيل المعالج (اقرأ القسم 7، البند 4)، ويمكن لأي وسيط أن يضع نوعه الخاص. - `docs/09_api_reference.md:268`

### `ctx.insert_extension(value: T) -> Option<T>` - `docs/09_api_reference.md:271`

* **الوصف:** كتابة قيمة في امتدادات الطلب. إن كانت القيمة تملك ذاكرة على الكومة (مستند مفكوك، مطالبات
  توكن) فاستخدم `ctx.insert_extension_sized(value, heap_bytes)` لتُحتسب تلك البايتات في ميزانية الطلب. - `docs/09_api_reference.md:272`

### 4. كائن بناء الاستجابة (`Response`) - `docs/09_api_reference.md:277`

يوفر كائن `Response` واجهة بانية مرنة وسريعة لإنشاء ردود HTTP بصيغ متعددة: - `docs/09_api_reference.md:279`

### دوال الإنشاء السريع (Constructors): - `docs/09_api_reference.md:281`

* `Response::ok()`: استجابة `200 OK` فارغة. - `docs/09_api_reference.md:282`

* `Response::text("محتوى نصي")`: استجابة نصية بنوع `text/plain; charset=utf-8`. - `docs/09_api_reference.md:283`

* `Response::html("<h1>عنوان</h1>")`: استجابة HTML بنوع `text/html; charset=utf-8`. - `docs/09_api_reference.md:284`

* `Response::json(bytes)`: استجابة JSON بنوع `application/json; charset=utf-8`. - `docs/09_api_reference.md:285`

* `Response::bytes(bytes, content_type)`: استجابة بايتات خام مع تحديد نوع المحتوى. - `docs/09_api_reference.md:286`

* `Response::status(code, message)`: استجابة برمز حالة مخصص. - `docs/09_api_reference.md:287`

* `Response::redirect(location, status_code)`: استجابة إعادة توجيه (301, 302, 307, 308). - `docs/09_api_reference.md:288`

* `Response::file("path/to/file.ext")`: قراءة وخدمة ملف من القرص مع تحديد الـ MIME Type تلقائياً وحماية المسارات من الاختراق (Path Traversal Protection). - `docs/09_api_reference.md:289`

### دوال التعديل والتخصيص: - `docs/09_api_reference.md:291`

* `.header("Key", "Value")`: إضافة ترويسة جديدة للاستجابة. - `docs/09_api_reference.md:292`

* `.set_cookie(name, value, http_only, secure, same_site, max_age_secs)`: ترويسة `Set-Cookie` تحمل
  الاسم والقيمة بعد percent-encoding، ثم `Path=/` و`SameSite` و`HttpOnly` و`Secure` و`Max-Age` حسب
  وسائطها. الترويسة تخصّ المتصفح ولا توقّع شيئاً: `value` ما زالت كتابةً من العميل، فمن يعتمد عليها
  مدخلاً موثوقاً يوقّعها بنفسه عبر `CookieSigner` (القسم 7، البند 6). - `docs/09_api_reference.md:293`

### تدفق الجسم (Response streaming) - `docs/09_api_reference.md:298`

* `Response::stream(source, content_type)`: جسم غير معلوم الطول يأتي قطعةً قطعة من `BodySource` (الطريقة `next_chunk()`). يُرسل على HTTP/1.1 بـ`Transfer-Encoding: chunked`، وعلى HTTP/1.0 بجسم ينتهي بإغلاق الاتصال (`Connection: close`)، وعلى HTTP/2 كإطارات `DATA` بلا ترويسة تأطير. - `docs/09_api_reference.md:300`

* `Response::stream_with_length(source, content_type, len)`: الجسم نفسه مع `Content-Length` معلن، والطول هو التأطير على الواجهتين منذ المسار 181: على HTTP/1 مصدر ينتهي قبل الطول أو يتجاوزه يُغلق الاتصال، لأن التأطير لا يُعاد التفاوض عليه بعد كتابة الرأس؛ وعلى HTTP/2 المُصدِّر يقف عند الحد فلا تتجاوز القطع ما وُعد به النظير ويُنهى الدفق بـ`END_STREAM`، ومصدر ينتهي قبل الطول يُصفَّر بـ`RST_STREAM(CANCEL)` بدل إنهائه، لأن الرأس وعد بطول لا يستطيع الجسم الوفاء به. - `docs/09_api_reference.md:301`

* `BodyStream::from_chunks([Bytes, ...])`: تكييف سلسلة قطع جاهزة إلى مصدر، و`BodyStream` نفسه `BodySource`، فأي مصدر يمكن تغليفه. - `docs/09_api_reference.md:302`

* `HEAD` والحالات `204`/`304`: يُسقطان المصدر دون استدعاء `next_chunk()` إطلاقاً. والملفات الثابتة التي يخدمها `static_dir`/`static_file` تُدفّق بهذه الطريقة تلقائياً بقطع 64 كيلوبايت. - `docs/09_api_reference.md:303`

### تجميع المسارات (Route Grouping): - `docs/09_api_reference.md:309`

تتيح دالة `app.group` تنظيم مسارات التطبيق في مجموعات منطقية ببادئة مسار موحدة: - `docs/09_api_reference.md:310`

### حالة المجموعة والموجّه القابل للتركيب (`RouteGroup::manage` و `Router`): - `docs/09_api_reference.md:321`

الحالة يمكن أن تُسجَّل على مستوى المجموعة، فيجيب `ctx.state::<T>()` من حاوية المجموعة قبل حاوية
التطبيق — لكن الإظلال **حسب النوع لا حسب الحاوية**: النوع الذي تسجّله المجموعة يجيب لمساراتها، وما
لا تسجّله يستمر يُجاب من التطبيق، فلا تركيب إخفاء خدمات الخادم: - `docs/09_api_reference.md:322`

أما `Router` فهو موجّه فرعي مستقل: وحدة تسليم لميزة واحدة، يُملأ دون أن يعرف المنفذ ولا إعدادات TLS
ولا الحدود التي سيعمل تحتها، ثم يُركَّب عند بادئة بـ `app.mount` أو داخل مجموعة بـ `group.mount`.
ويحمل كامل سطح `RouteGroup`: دوال التسجيل، `route_stream`، `ws` و`ws_subprotocols`، `static_dir`،
و`group`/`mount` المتداخلة: - `docs/09_api_reference.md:336`

قواعد التركيب: - `docs/09_api_reference.md:351`

* **المسار:** مسارٌ مسجّل عند `/health` في موجّه مركّب عند `/api` يُخدَم عند `/api/health`؛ قاعدة
  اللمّ هي نفسها المستخدمة في `app.group`، فالبادئة بشرطة مائلة أخيرة أو بدونها تصل إلى نفس المسار. - `docs/09_api_reference.md:353`

* **الترتيب:** وسائط التطبيق ← حالة المجموعة ← وسائط المجموعة/الموجّه ← المعالج. موجّه مركّب داخل
  مجموعة يرث حرّاس تلك المجموعة. - `docs/09_api_reference.md:355`

* **الحالة:** حاوية المجموعة نسخةٌ-عند-الكتابة (`Arc::make_mut`)، فمجموعة فرعية ترث حاوية أبيها
  وتنفصل عنها أول ما تسجّل قيمتها الخاصة، وتظل بقية الأنواع مشتركة. - `docs/09_api_reference.md:357`

* **الترتيب داخل الموجّه** تعهدٌ كما داخل المجموعة: `manage` و`use_middleware` يصلان إلى التسجيلات
  التي تأتي بعدهما فقط، لا إلى ما جُمع قبلهما. - `docs/09_api_reference.md:359`

* **لا شيء على مسار غير مُوسَّع:** التنحية تنفّذ كمدخل وسائط واحد في رأس سلسلة المسار، فمسار سُجّل
  خارج أي مجموعة لا يدفع شيئًا (`RequestContext::scoped_state` يبقى `None`)، وتبقى `serve.rs` كما هي
  على الواجهات الثلاث: HTTP/1.1 وHTTP/2 والأجسام الدفّاقة وترقية WebSocket. - `docs/09_api_reference.md:361`

* **التركيب يستهلك الموجّه:** `mount` يأخذ `Router` بالقيمة و`Router` لا ينفّذ `Clone`، فميزةٌ
  يجب أن تجيب عند بادئتين تبني موجّهَين، أو تُعرِّف أحدَهما داخل الآخر بـ `Router::mount`. - `docs/09_api_reference.md:364`

الأدلة: 14 اختبارًا على الأسلاك في `framework/tests/tests/nested_routers.rs`، وواحد فوق h2c في
`framework/tests/tests/http2_e2e.rs`
(`a_mounted_router_answers_with_its_own_state_over_h2c`)، وأربعة اختبارات وحدة في
`framework/aether/src/app.rs`. - `docs/09_api_reference.md:367`

### خدمة الأصول الثابتة المدمجة (Embedded Static Assets): - `docs/09_api_reference.md:372`

خدمة ملفات CSS, JS, الأيقونات المضمنة في الباينري بكفاءة قصوى: - `docs/09_api_reference.md:373`

### 6. كائن حدود وأمان الخادم (`ServerLimits & AetherConfig`) - `docs/09_api_reference.md:385`

```rust
pub struct ServerLimits {
    pub max_header_bytes: usize,      // الحد الأقصى لحجم الترويسات بالبايت (الافتراضي: 8KB)
    pub max_body_bytes: usize,        // حدّ حجم جسم الطلب المفكوك (الافتراضي: 2MB)؛ HTTP/1.1 يرفض
                                      // أولاً على بايتات الأسلاك (docs/07 §4)
    pub max_headers_count: usize,     // أقصى عدد مسموح به من الترويسات (الافتراضي: 100)
    pub max_concurrent_streams: u32,  // أقصى عدد تدفقات HTTP/2 متزامنة لكل اتصال (الافتراضي: 100)
    pub max_connections: usize,       // سقف الاتصالات المتزامنة المفتوحة (الافتراضي: 10,000)
    pub read_timeout: Duration,       // مهلة قراءة حزمة TCP لمنع Slowloris (الافتراضي: 5s)
    pub write_timeout: Duration,      // مهلة كتابة الاستجابة إلى المقبس (الافتراضي: 10s)
    pub keep_alive_timeout: Duration, // مهلة إبقاء المقبس مفتوحاً للطلبات التالية (الافتراضي: 60s)
    pub request_timeout: Duration,    // مهلة تنفيذ المعالج (الافتراضي: 30s)
    pub receive_timeout: Duration,    // مهلة استقبال الطلب كاملاً: ترويسة وجسم، على الواجهتين
                                      // (الافتراضي: 30s) — مستقلة عن مهلة المعالج
    pub tls_handshake_timeout: Duration, // مهلة إتمام مصافحة TLS (الافتراضي: 10s)
}
```

- source: `docs/09_api_reference.md:387`

### واجهة التشغيل: `AetherConfig` - `docs/09_api_reference.md:405`

`ServerLimits` هي ما ينفذه المحلّل والطبقات النقل فعلياً، أما الواجهة العامة فهي `AetherConfig`.
كل حقولها تُترجَم عبر دالة اشتقاق واحدة (`AetherApp::limits_for`) إلى `ServerLimits`، فلا يمكن أن
يختلف الرقم المُعدّ عن الرقم المطبَّق: - `docs/09_api_reference.md:407`

الحدود التي لا تزال خاصة بـ `ServerLimits::default()` ولا تُضبط من `AetherConfig` هي
`max_connections` و`read_timeout` و`tls_handshake_timeout`. - `docs/09_api_reference.md:434`

### 1. تفعيل CORS: - `docs/09_api_reference.md:441`

`CorsConfig` سبعة حقول؛ لا يمكن بناؤها بمُنشئ جزئي دون `..CorsConfig::default()` (الحقول الثلاثة
التي يغفلها هذا المثال — `allowed_origins` و`expose_headers` و`allow_credentials` — لها قيم
deny-by-default). انتبه: إذا كانت `allowed_origins` غير فارغة فهي authoritative وتتجاهل
`allow_origin`، و`allow_credentials: true` مع `*` غير صالح حسب Fetch standard. - `docs/09_api_reference.md:442`

### 3. خلف وسيط عكسي (Trusted proxies): - `docs/09_api_reference.md:462`

بلا إعداد، كل ترويسة تمرير (`Forwarded` أو `X-Forwarded-For`) هي مجرد ادعاء من العميل، ولا يصدّقها
الخادم ولا تُغيّر هوية الطلب. لتثق بها، سمِّ الشُّبكات التي يصل منها الوسيط، بصيغة CIDR: - `docs/09_api_reference.md:463`

* القائمة فارغة أو تحوي `0.0.0.0/0` أو `::/0` ← ذعر عند التسجيل (`panic!`) بدل قائمة تقبل الجميع بصمت. - `docs/09_api_reference.md:470`

* تُقرأ السلسلة من اليمين إلى اليسار: كل قفزة تُقبل فقط لأن من أوصلها موثوق، والتوقف عند أول عنوان
  خارج القائمة — وهو نتيجة الحل. هذا يمنع ادعاء قفزة يسارية مزيفة من الفوز. - `docs/09_api_reference.md:471`

* عند وجود `Forwarded` و`X-Forwarded-For` معاً يُعتمد `Forwarded` وحده؛ وأسطر الحقل المتكررة تُدمج
  بترتيب وصولها قبل القراءة؛ وأي عنصر مشوّه يوقف المسير ولا يُصدّق ما على يساره؛ والحد الأقصى 32 قفزة. - `docs/09_api_reference.md:473`

* النتيجة تصل إلى `ctx.client_addr()`، ويبقى `ctx.peer_addr()` عنوان المقبس، ومحدِّد المعدل يفتح سطلاً
  لكل هوية محلولة. - `docs/09_api_reference.md:475`

### 4. المصادقة بحامل التوكن (Bearer authentication): - `docs/09_api_reference.md:478`

`require_bearer(&auth)` طبقة وسيط جاهزة تُسجَّل على مسار واحد أو مجموعة: تُقرأ ترويسة
`Authorization: Bearer [redacted]`
في امتدادات الطلب قبل تشغيل المعالج. كل رفض — غياب الترويسة، مخطط آخر، توكن مشوّه، توقيع مزيف،
انتهاء صلاحية، أو `alg` غير المثبَّت — هو نفس `401` مع `WWW-Authenticate: Bearer error="invalid_token"`
وجسم فارغ، فلا يعرف المهاجم أي تخمين اقترب. - `docs/09_api_reference.md:479`

* الحقل singleton (RFC 9110 §11.6.2): طلب يحمل أكثر من سطر `Authorization` يُرفض بدل أن تختار طبقة
  سطراً وتختار أخرى سطراً غيره. - `docs/09_api_reference.md:502`

* المخطط غير حسّاس لحالة الأحرف (`Bearer`/`bearer`)، والتوكن يجب أن يكون `token68` (RFC 7235 §2.1). - `docs/09_api_reference.md:504`

* باني `JwtValidator::new` — ومنه `BearerAuth::new` — يذعر على سرّ فارغ: مفتاح HMAC صفري الطول
  يقبل كل توكن موقّع به، فتكون خلفية التوقيع عامة. الرفض عند البناء يجعل سوء الإعداد يظهر عند
  الإقلاع؛ والطول ليس شرطاً — مفتاح قصير غير فارغ يبقى مقبولاً. - `docs/09_api_reference.md:505`

* المصادقة ليست تصريحاً: من يحتاج فحص دور أو نطاق يقرأ `principal.claims` ويقرر بنفسه. - `docs/09_api_reference.md:508`

* التسجيل على مسار واحد لا يمسّ المسارات المجاورة؛ و`use_middleware` الشامل يسري على ما يُسجَّل بعده
  فقط، لذا فالنموذج لكل مسار هو الذي يترك المسارات العامة كما هي. - `docs/09_api_reference.md:509`

* خارج النطاق: الإبطال، وإعادة التشغيل (توكن مسروق صالح حتى `exp`)، والخوارزميات غير المتماثلة وJWKS
  وتوكنات التحديث. المصدر يوقّع وهذا الخادم يتحقق. - `docs/09_api_reference.md:511`

### 5. الحماية من CSRF (التحقق المزدوج الموقَّع): - `docs/09_api_reference.md:514`

تسجيل واحد يغطي التطبيق كله — لا لكل مسار — لأن مساراً نسيه المشغّل يبقى مكشوفاً: - `docs/09_api_reference.md:516`

* التفعيل `AetherApp::enable_csrf` (`framework/aether/src/app.rs:1394`) يأخذ `CsrfTokens` المبنيّ من
  السر و`CsrfConfig`. - `docs/09_api_reference.md:531`

* ما يُصدر: كوكي `aether_csrf` قيمته `nonce.mac` — نونس من 128 بت عشوائية ثم HMAC-SHA256 عليه
  بمفتاحك (`framework/security/src/csrf.rs:262-267`). الكوكي `SameSite=Lax` و`Secure` و`Path=/`، بلا
  `Domain`، وبلا `HttpOnly` لأن سكربت الصفحة يجب أن يقرأه ليكرر القيمة في الترويسة. - `docs/09_api_reference.md:533`

* الطريقة غير الآمنة (كل ما ليس GET/HEAD/OPTIONS/TRACE، RFC 9110 §9.2.1) يجب أن تكرر القيمة في حقل
  واحد `x-csrf-token`. الفحص يقبل كوكي واحداً وُقّع بمفتاحك وترويسة واحدة تطابقه تماماً
  (`framework/security/src/csrf.rs:312-320`)، والمقارنة ثابتة التوقيت. - `docs/09_api_reference.md:536`

* كل رفض — غياب الكوكي أو الترويسة، قيمة ناقصة، توقيع غريب، كوكي مكرر، ترويستان — هو `403` واحد
  بجسم فارغ، قبل تشغيل المعالج، ودون إصدار توكن جديد (`framework/aether/src/serve.rs:457-500`). - `docs/09_api_reference.md:539`

* الطرق الآمنة تُسلَّم التوكن في امتداد `CsrfToken` لترسمه الصفحة، والتوكن الصالح يُعاد استخدامه ولا
  يُدوَّر، فصفحتان مفتوحتان أو نموذج رُسم للتوّ يبقى صالحاً. الكوكي المزروع (بلا توقيع صالح) يُستبدل
  بتوكن موقَّع في أول استجابة آمنة، ولا يُصدر توكن على preflight ولا على استجابة `>= 400`. - `docs/09_api_reference.md:541`

* `max_age` يحسب من لحظة الإصدار ولا يُمدَّد ما دام الكوكي يُعاد استخدامه؛ والافتراضي كوكي جلسة. - `docs/09_api_reference.md:544`

* استثناء مسارات الآلات (webhooks) عبر `exempt_prefixes`: المسار المستثنى بلا حماية CSRF، فلا تضعه
  على مسار يعتمد على كوكي. - `docs/09_api_reference.md:545`

* `CsrfConfig` تحمل `cookie_name` و`header_name` و`secure` و`same_site` و`max_age` و
  `exempt_prefixes`. `SameSite=None` أو بادئة `__Host-`/`__Secure-` تتطلب `secure = true`، واسم غير
  صالح أو سر فارغ أو بادئة `/` تُفشل البناء فوراً بدل أول طلب. - `docs/09_api_reference.md:547`

* السر مشترك: كل عملية خلف موازن الحمل يجب أن تحمل نفس `CSRF_SECRET`، وإلا رفضت عمليةٌ توكناً
  أصدرته أخرى بـ`403`. - `docs/09_api_reference.md:550`

### 6. الكوكيز الموقَّعة (`CookieSigner`): - `docs/09_api_reference.md:553`

كوكي المتصفح يكتبه العميل، فاعتماده بلا توقيع اعتمادٌ على مدخلات الخصم. `CookieSigner`
(`framework/security/src/cookie.rs:115-190`) يصدر `base64url(payload).base64url(HMAC-SHA256)` ويفحصه،
والاسم داخل الوسم: `name` فبايت `0x00` فالحِمل المرمَّز (`framework/security/src/cookie.rs:183-189`)
— فلا تُقبل قيمةٌ وُقّعت لـ`theme` تحت `role`. - `docs/09_api_reference.md:555`

* الوسم HMAC-SHA256 يتحقق بـ`ring::hmac::verify`، وهي مقارنة ثابتة التوقيت، وكل فشل يجيب `None`
  بشكل واحد: قيمة مقطوعة، وسم بطول خطأ، حِمل ليس UTF-8، أو توقيع صحيح على اسم آخر. تفريقها يخبر
  المهاجم أي جزء أصاب، ولا شيء في الأعلى يفرّقها. - `docs/09_api_reference.md:573`

* لا سرّية، وهذا مقصود: الحِمل base64url يقرؤه العميل. من يريد إخفاء القيمة يحتاج تشفيراً لا
  توقيعاً، فسطر «Cookies» في مصفوفة الاكتمال يبقى نصفه الثاني مفتوحاً. - `docs/09_api_reference.md:576`

* `CookieSigner::new` لا يعرف سرّاً افتراضياً؛ السرّ وسيط بناء، والفارغ يفشل فوراً بـpanic. كل
  عملية يجب أن تحمل السرّ نفسه، وإلا رفضت ما أصدرته أختها. - `docs/09_api_reference.md:578`

* `Ambiguous` ليست تفصيلاً: اسمٌ مكرر مرة أو مرات يُرفض (cookie tossing) بدل أن يختار الخادم
  أوله أو آخره، لأن القيمتين لا تتفقان على من المتصل. - `docs/09_api_reference.md:580`

* `CookieSigner` و`SignedCookie` و`CookieNameError` تخرج من `aether::prelude::*`، والقراءة على
  السلك في `framework/aether/src/cookie.rs:31-91`. - `docs/09_api_reference.md:582`

* الأدلة: 15 اختبار وحدة في `framework/security/src/cookie.rs:192-401`، و11 اختبار سلك فوق HTTP/1 في
  `framework/tests/tests/signed_cookies.rs`، و5 اختبارات سلك فوق HTTP/2 في
  `framework/tests/tests/http2_e2e.rs` — أربعة منها على h2c بلا اتصال آمن وواحد بعد ALPN فوق TLS، وواحد
  من هذه الأربعة يقرأ الكوكي الموقَّعة على أربعة تدفقات متزامنة في اتصال واحد — وdoctest اثنان،
  و`compile_fail` واحد يمنع `Debug`
  على `CookieSigner`، صاحبة المفتاح؛ وأما `SignedCookie` فمخرجه المطبوع يبدي الحالة ويحجب الحِمل. - `docs/09_api_reference.md:584`

### 8. حقن التبعيات والحالة المشتركة (`Dependency Injection & AppStateContainer`) - `docs/09_api_reference.md:593`

يوفر Aether نظام حقن تبعيات آمن ومتوافق مع تعدد الخيوط (Thread-Safe DI Container) معتمداً على `TypeId` دون أي انعكاس ديناميكي بطيء: - `docs/09_api_reference.md:595`

> هذه الكتلة فُحصت بـ `cargo check` بتاريخ 2026-10-22 مقابل `aether` بالمسار (exit 0 بلا تحذيرات).
> كانت سابقًا تُرفض: `AetherApp` لا يُرى بدون `use aether::prelude::*;`، ومعالم `get_async` يجب أن
> تُعلَّم (`|req: RequestContext|`) لأن عدد الأنواع وأحجامها في `Handler<Args>` تُقرأ من توقيع
> الـ closure ولا يمكن استنتاجها من مكان الاستدعاء. - `docs/09_api_reference.md:626`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 09. المرجع الشامل لدوال وكائنات Aether البرمجية (API Reference) | 1 | 1 |
| 📑 فهرس الكائنات والمكونات | 7 | 8 |
| 1. كائن التطبيق الأساسي (`AetherApp`) | 20 | 1 |
| دوال الإنشاء والتهيئة: | 24 | 0 |
| `AetherApp::new() -> Self` | 26 | 2 |
| `AetherApp::with_config(config: AetherConfig) -> Self` | 33 | 6 |
| `app.run(addr: &str) -> Result<(), Box<dyn Error + Send + Sync>>` | 47 | 5 |
| `app.manage<T: Send + Sync + 'static>(mut self, state: T) -> Self` | 65 | 5 |
| دوال تسجيل المسارات المتزامنة وغير المتزامنة: | 77 | 1 |
| `app.get(path, handler)` و `app.get_async(path, handler)` | 81 | 23 |
| `app.post(path, handler)` و `app.post_async(path, handler)` | 106 | 2 |
| `app.put(path, handler)` و `app.put_async(path, handler)` | 118 | 1 |
| `app.delete(path, handler)` و `app.delete_async(path, handler)` | 121 | 1 |
| `app.patch(path, handler)` و `app.patch_async(path, handler)` | 124 | 1 |
| `app.openapi_spec(title: &str, version: &str) -> OpenApiSpec` | 127 | 16 |
| 2. واجهة تحويل الاستجابات الموحدة (`IntoResponse`) | 152 | 1 |
| الأنواع المدعومة افتراضياً: | 162 | 10 |
| 3. كائن سياق الطلب (`RequestContext`) | 176 | 1 |
| أهم الحقول (Fields): | 180 | 12 |
| أهم دوال الاستخراج (Methods): | 196 | 0 |
| `ctx.param(key: &str) -> Option<&str>` | 198 | 2 |
| `ctx.param_parse<T: FromStr>(key: &str) -> Option<T>` | 202 | 2 |
| `ctx.query(key: &str) -> Option<&str>` | 209 | 1 |
| `ctx.query_parse<T: FromStr>(key: &str) -> Option<T>` | 212 | 1 |
| `ctx.queries() -> HashMap<&str, &str>` | 215 | 1 |
| `ctx.cookie(name: &str) -> Option<&str>` | 218 | 6 |
| `ctx.signed_cookie(signer: &CookieSigner, name: &str) -> SignedCookie` | 229 | 5 |
| `ctx.form_data() -> HashMap<String, String>` | 243 | 1 |
| `ctx.header(name: &str) -> Option<&str>` | 246 | 1 |
| `ctx.body_str() -> Result<&str, Utf8Error>` | 249 | 1 |
| `ctx.json<T: DeserializeOwned>() -> Result<T, serde_json::Error>` | 252 | 1 |
| `ctx.state<T: Send + Sync + 'static>() -> Option<Arc<T>>` | 255 | 1 |
| `ctx.peer_addr() -> Option<SocketAddr>` | 258 | 2 |
| `ctx.client_addr() -> Option<IpAddr>` | 262 | 3 |
| `ctx.extension::<T>() -> Option<&T>` | 267 | 2 |
| `ctx.insert_extension(value: T) -> Option<T>` | 271 | 2 |
| 4. كائن بناء الاستجابة (`Response`) | 277 | 1 |
| دوال الإنشاء السريع (Constructors): | 281 | 8 |
| دوال التعديل والتخصيص: | 291 | 5 |
| تدفق الجسم (Response streaming) | 298 | 4 |
| 5. مجموعات المسارات والمسارات الثابتة (`RouteGroup & Static Assets`) | 307 | 0 |
| تجميع المسارات (Route Grouping): | 309 | 1 |
| حالة المجموعة والموجّه القابل للتركيب (`RouteGroup::manage` و `Router`): | 321 | 25 |
| خدمة الأصول الثابتة المدمجة (Embedded Static Assets): | 372 | 1 |
| 6. كائن حدود وأمان الخادم (`ServerLimits & AetherConfig`) | 385 | 17 |
| واجهة التشغيل: `AetherConfig` | 405 | 5 |
| 7. البرمجيات الوسيطة والأمان (`Middleware & Security`) | 439 | 0 |
| 1. تفعيل CORS: | 441 | 4 |
| 2. تفعيل ترويسات الأمان (HSTS, CSP, X-Frame-Options): | 457 | 0 |
| 3. خلف وسيط عكسي (Trusted proxies): | 462 | 9 |
| 4. المصادقة بحامل التوكن (Bearer authentication): | 478 | 16 |
| 5. الحماية من CSRF (التحقق المزدوج الموقَّع): | 514 | 22 |
| 6. الكوكيز الموقَّعة (`CookieSigner`): | 553 | 21 |
| 8. حقن التبعيات والحالة المشتركة (`Dependency Injection & AppStateContainer`) | 593 | 5 |

per-file cap: 577 quoted decision lines

