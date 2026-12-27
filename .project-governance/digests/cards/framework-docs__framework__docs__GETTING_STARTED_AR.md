# الدليل المرجعي والتوثيق الشامل لإطار عمل Aether Web Framework ⚡

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/GETTING_STARTED_AR.md`
- role: framework-docs / kind: markdown / status: live
- size: 26.5 KiB, 511 line(s), sha256 `f8e2318ccfc8`
- modified: 2026-11-06

## Gist (first paragraph, verbatim)

- **ملاحظة تدقيق (2026-10-18):** الجسم يُقرأ كـ `Bytes` مملوك وليس شريحة مستعارة؛ معاملات المسار تُفكّ إلى `String`؛ و`RequestArena` غير مستخدمة في مسار الخادم الافتراضي. الخادم يخدم HTTP/1.1، وHTTP/2 حيث يُتفق عليه (§5هـ). راجع [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md). **تحديث (2026-10-20):** أُضيف إنهاء TLS داخل العملية على نفس المنفذ (`aether::tls` فوق rustls) مع SNI وإعادة تحميل بدون إعادة تشغيل؛ انظر §5د. **تحديث (2026-10-21):** HTTP/2 مُنفَّذ فوق TLS حين يتفق ALPN على `h2`، وفوق النص الصريح على منفذ يختار `AetherApp::enable_h2c`؛ `Upgrade: h2c` وHTTP/3 غير مُنفَّذين. - `framework/docs/GETTING_STARTED_AR.md:3`

## Headings

- ### ب) قراءة الـ Body كنص UTF-8 أو بايتات خام:
- ## 4. إدارة الحالة المشتركة (Global Application State)
- ## 5. البرمجيات الوسيطة والحماية (Middleware & Security)
- ### أ) تفعيل ترويسات الأمان (Security Headers Middleware):
- ### ب) تفعيل سياسة تبادل الموارد (CORS Middleware):
- ### ج) مسجل الطلبات المدمج (Microsecond Logger):
- ### د) TLS على نفس المنفذ (In-process HTTPS/WSS):
- ### هـ) HTTP/2 على نفس المنفذ
- ### و) قيم تخصّ طلباً واحداً (`Extensions`)
- ## 6. تجميع المسارات (Route Groups)
- ## 7. معالجة الأخطاء ومحول الردود (Error Handling & IntoResponse)
- ## 8. معاملات المسارات (Zero-Copy Dynamic Path Parameters)
- ## 9. محرك الذاكرة منخفض المستوى ومزايا Aether الحصرية
- ## 10. مثال تطبيقي متكامل وشامل (Full Production Blueprint)

## Decision coverage (verbatim)

### الدليل المرجعي والتوثيق الشامل لإطار عمل Aether Web Framework ⚡ - `framework/docs/GETTING_STARTED_AR.md:1`

> **ملاحظة تدقيق (2026-10-18):** الجسم يُقرأ كـ `Bytes` مملوك وليس شريحة مستعارة؛ معاملات
> المسار تُفكّ إلى `String`؛ و`RequestArena` غير مستخدمة في مسار الخادم الافتراضي. الخادم يخدم
> HTTP/1.1، وHTTP/2 حيث يُتفق عليه (§5هـ). راجع [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md).
> **تحديث (2026-10-20):** أُضيف إنهاء TLS داخل العملية على نفس المنفذ (`aether::tls` فوق rustls)
> مع SNI وإعادة تحميل بدون إعادة تشغيل؛ انظر §5د. **تحديث (2026-10-21):** HTTP/2 مُنفَّذ فوق TLS
> حين يتفق ALPN على `h2`، وفوق النص الصريح على منفذ يختار `AetherApp::enable_h2c`؛ `Upgrade: h2c`
> وHTTP/3 غير مُنفَّذين. - `framework/docs/GETTING_STARTED_AR.md:3`

### دليل المطور الكامل لبناء خوادم الويب وتطبيقات الـ APIs فائقة الأداء - `framework/docs/GETTING_STARTED_AR.md:11`

أهلاً بك في **Aether**! إطار عمل خفيف، فائق السرعة، ومصمم بلغة Rust ليجمع بين تجربة التطوير السهلة والمريحة (FastAPI / Axum Developer Experience) وبين أقصى درجات الأداء المنخفض المستوى (Zero-Copy Memory, Bump Arena Allocator, 64-Bit Bitmask Routing). - `framework/docs/GETTING_STARTED_AR.md:13`

### الفهرس العام - `framework/docs/GETTING_STARTED_AR.md:17`

1. [التثبيت والبدء السريع (Quick Start)](#1-التثبيت-والبدء-السريع) - `framework/docs/GETTING_STARTED_AR.md:18`

2. [المعالجات غير المتزامنة والمزامنة (Sync & Async Handlers)](#2-المعالجات-غير-المتزامنة-والمزامنة) - `framework/docs/GETTING_STARTED_AR.md:19`

3. [استخراج وقراءة بيانات الـ Body و JSON (Typed JSON & Body Extractors)](#3-استخراج-وقراءة-بيانات-الـ-body-و-json) - `framework/docs/GETTING_STARTED_AR.md:20`

4. [إدارة الحالة المشتركة (Global Application State)](#4-إدارة-الحالة-المشتركة) - `framework/docs/GETTING_STARTED_AR.md:21`

5. [البرمجيات الوسيطة والحماية (Middleware & Security)](#5-البرمجيات-الوسيطة-والحماية) - `framework/docs/GETTING_STARTED_AR.md:22`

6. [تجميع المسارات (Route Groups)](#6-تجميع-المسارات) - `framework/docs/GETTING_STARTED_AR.md:23`

7. [معالجة الأخطاء ومحول الردود (Error Handling & IntoResponse)](#7-معالجة-الأخطاء-ومحول-الردود) - `framework/docs/GETTING_STARTED_AR.md:24`

8. [معاملات المسارات (Zero-Copy Dynamic Path Parameters)](#8-معاملات-المسارات) - `framework/docs/GETTING_STARTED_AR.md:25`

9. [محرك الذاكرة منخفض المستوى ومزايا Aether الحصرية](#9-محرك-الذاكرة-منخفض-المستوى) - `framework/docs/GETTING_STARTED_AR.md:26`

10. [مثال تطبيقي متكامل وشامل (Full Production Blueprint)](#10-مثال-تطبيقي-متكامل-وشامل) - `framework/docs/GETTING_STARTED_AR.md:27`

<a name="1-التثبيت-والبدء-السريع"></a> - `framework/docs/GETTING_STARTED_AR.md:31`

### ب) كتابة أول خادم في ملف `src/main.rs`: - `framework/docs/GETTING_STARTED_AR.md:44`

<a name="2-المعالجات-غير-المتزامنة-والمزامنة"></a> - `framework/docs/GETTING_STARTED_AR.md:64`

### 2. المعالجات غير المتزامنة والمزامنة (Sync & Async Handlers) - `framework/docs/GETTING_STARTED_AR.md:65`

يدعم Aether المعالجة المتزامنة (للعمليات الحسابية السريعة والذاكرة) وغير المتزامنة (لقواعد البيانات والـ I/O): - `framework/docs/GETTING_STARTED_AR.md:67`

### ب) المعالجة غير المتزامنة مع `.await` (Asynchronous): - `framework/docs/GETTING_STARTED_AR.md:76`

<a name="3-استخراج-وقراءة-بيانات-الـ-body-و-json"></a> - `framework/docs/GETTING_STARTED_AR.md:95`

### ب) قراءة الـ Body كنص UTF-8 أو بايتات خام: - `framework/docs/GETTING_STARTED_AR.md:121`

<a name="4-إدارة-الحالة-المشتركة"></a> - `framework/docs/GETTING_STARTED_AR.md:132`

### 4. إدارة الحالة المشتركة (Global Application State) - `framework/docs/GETTING_STARTED_AR.md:133`

<a name="5-البرمجيات-الوسيطة-والحماية"></a> - `framework/docs/GETTING_STARTED_AR.md:175`

### أ) تفعيل ترويسات الأمان (Security Headers Middleware): - `framework/docs/GETTING_STARTED_AR.md:178`

تفعيل تلقائي لترويسات HSTS, X-Content-Type-Options: nosniff, X-Frame-Options: DENY, X-XSS-Protection: - `framework/docs/GETTING_STARTED_AR.md:179`

### ج) مسجل الطلبات المدمج (Microsecond Logger): - `framework/docs/GETTING_STARTED_AR.md:195`

ليس مفعّلًا افتراضيًا — الطباعة على الـ Hot Path معطّلة في الإنتاج (انظر `docs/06`)، وتُفعَّل صراحةً: - `framework/docs/GETTING_STARTED_AR.md:196`

عندها يطبع الخادم زمن كل طلب بدقة الميكروثانية (`µs`) بهذه الصيغة الحرفية
(`middleware/src/logger.rs:44`):
`⚡ [Aether] Get /api/products -> 200 (42µs)`
ومع `enable_request_logging(false)` يبقى السطر لكن بلا القوسين والزمن. - `framework/docs/GETTING_STARTED_AR.md:204`

### د) TLS على نفس المنفذ (In-process HTTPS/WSS): - `framework/docs/GETTING_STARTED_AR.md:209`

الطبقة مبنية على `rustls` مع مزوّد `ring`، والقرار نص أم TLS يُتَّخذ **لكل اتصال** من أول
بايتاته (`0x16 0x03` = سجل TLS)، فلا حاجة لمستمع منفذ أو proxy لفك التشفير: - `framework/docs/GETTING_STARTED_AR.md:210`

- الشهادة غير المطابقة للمفتاح، أو المفتاح المُشفَّر، تُرفض في وقت البناء بخطأ `TlsError`،
  لا عند أول عميل. - `framework/docs/GETTING_STARTED_AR.md:218`

- أسماء إضافية عبر `TlsAcceptor::builder().insert(TlsIdentity::for_name(..)?)` مع catch-all
  واحد إلزامي؛ اسم غير معروف يأخذ الـ catch-all بدل إفشال المصافحة. - `framework/docs/GETTING_STARTED_AR.md:220`

- تجديد الشهادة بدون إعادة تشغيل: `app.tls_acceptor()` ثم `replace_certificates(..)` — التبديل
  ذرّي (`Arc` واحد) والفشل يترك الشهادة الحيّة كما هي. - `framework/docs/GETTING_STARTED_AR.md:222`

- WebSocket يشتغل فوق TLS أيضاً (`WSS`)؛ لاحظ أن توقيع المعالج صار
  `WebSocket<aether::transport::Stream>` بدل `WebSocket<tokio::net::TcpStream>`. - `framework/docs/GETTING_STARTED_AR.md:224`

- **الإبطال مُطبَّق على مادة توفّرها أنت، بلا أي جلب من الشبكة:** `TlsCertSet::with_crl` يتحقق من
  توقيع القائمة بمُصدر السلسلة وصلاحيتها ويرفض الورقة المدرجة فيها، و`TlsCertSet::with_ocsp`
  لا يُلصق إلا استجابة basic ناجحة تغطي هذه الورقة (الرقم التسلسلي وتجزئتا المُصدر) وحالتها
  `good` ونافذتها الحالية سارية وموقّعة من المُصدر أو من شهادة مُستجيب وقّعها المُصدر وأجازها
  بـ `id-kp-OCSPSigning`. المادة غير الصالحة تُرفض وقت التحميل أو إعادة التحميل ولا تُرسل. - `framework/docs/GETTING_STARTED_AR.md:226`

### هـ) HTTP/2 على نفس المنفذ - `framework/docs/GETTING_STARTED_AR.md:232`

فوق TLS لا شيء لتفعله: ALPN يُعلن `h2` ثم `http/1.1`، فالاتصال الذي يتفق على `h2` يُخدَم HTTP/2
وعلى نفس المنفذ. أما فوق النص الصريح فترقية صريحة مطلوبة، لأن الترميز النصّي لا مفاوضة فيه: - `framework/docs/GETTING_STARTED_AR.md:233`

- لا يتغيّر شيء خلف المنفذ: نفس `ServiceCore` ونفس الحدود وسياسة المضيف وتحديد المعدّل وميزانية
  الذاكرة لكل مسار، ونفس الإغلاق بتصريف المسارات الجارية. - `framework/docs/GETTING_STARTED_AR.md:241`

- `Upgrade: h2c` غير مُنفَّذ وعن قصد: RFC 9113 §3.1 يُهمل تلك الترقية، وRFC 7540 §3.2 يطلب
  إجابة طلب الترقية نفسه كمسار 1 نصف-مغلق ضمنيّاً — حالة لا تُصنعها `h2`. - `framework/docs/GETTING_STARTED_AR.md:243`

- مسار `app.ws` يبلغ عبر HTTP/2 يُجاب **400**: لا ترقية WebSocket في RFC 9113 §8.1. - `framework/docs/GETTING_STARTED_AR.md:245`

- لا دفع من الخادم (server push)، وكل الأجسام تُقرأ كاملة قبل المعالج كما في HTTP/1.1. - `framework/docs/GETTING_STARTED_AR.md:246`

- `advertise_h2(false)` تُثبّت TLS على HTTP/1.1، و`require_tls(true)` تُغلق كل اتصال نصّي بما فيه
  اتصال يحمل بادئة HTTP/2. - `framework/docs/GETTING_STARTED_AR.md:247`

الأدلة: 49 اختبار سلك في `framework/tests/tests/http2_e2e.rs` (معدودة من سمات الاختبار نفسها في
2026-10-30: `grep -c tokio::test`): فوق TLS بمفاوضة ALPN على `h2`، وفوق النص الصريح بعميل `h2`،
وعلى اتصالات مكتوبة بالإطارات الخام حيث لا يستطيع عميل مؤدَّب أن يُنتج المُدخل الذي يجب أن ينجو منه
الخادم (حدّ التفرّع المُعلَن، ورأس يتوقف عند البادئة)؛ ومنها ما يكتب على السلك بايتات مرتّبة يدوياً
(البادئة، واختبارا حدّ التفرّع عبر المساعد المشترك `streams_over_a_cap_are_reset`، و`RST_STREAM`
في منتصف الجسم)، ومنها ما يرسل طلب HTTP/1.1 نصياً على المنفذ نفسه، وواحد يمسك أربعة تدفقات على
اتصال واحد ثلاثة منها متزامنة — وتشغيل
`cargo run -p aether-tests --example h2_interop_server -- 18443` (و`18444 h2c`) مقابل Node.js
`http2` وpython-h2 — أي عملاء لا يستخدمون مكتباتنا. التحقق على Windows فقط؛ Linux وmacOS لم
يُختبَرا بعد. - `framework/docs/GETTING_STARTED_AR.md:250`

### و) قيم تخصّ طلباً واحداً (`Extensions`) - `framework/docs/GETTING_STARTED_AR.md:261`

`manage` يشارك حالة عمرها عمر العملية كلها؛ ما يخصّ **هذا** الطلب وحده (من المتصل؟ أي مستأجر؟)
يوضع في `Extensions` التي تركب مع `RequestContext` وتنتقل معه من البرمجيات الوسيطة إلى المعالج: - `framework/docs/GETTING_STARTED_AR.md:263`

- لا تُخصَّص الخريطة إلا عند أول `insert`، فالطلب الذي لا يستخدمها لا يكلّف شيئاً. - `framework/docs/GETTING_STARTED_AR.md:291`

- القيمة لكل طلب: كل تدفق في HTTP/2 له خريطته، وكل طلب على اتصال keep-alive له خريطته
  (`extensions_are_per_stream_never_per_connection` و
  `extensions_do_not_leak_between_requests_on_one_connection`). - `framework/docs/GETTING_STARTED_AR.md:292`

- نوع غير موجود عبر `Extension<T>` يجيب **500** ولا ينفّذ المعالج؛ و`Debug` يطبع العدد دون القيم. - `framework/docs/GETTING_STARTED_AR.md:295`

- معالج `app.ws` يرى نفس الخريطة: سلسلة وسائط المسار تُنفَّذ حول طلب الترقية عبر نفس مسار
  `dispatch`، فما يختمه الحارس يصل إلى الجلسة، ورفضُه يمنع الترقية ويُخدَم رده — سواء أجاب قبل
  استدعاء `next` أو بعد انتظاره
  (`a_websocket_upgrade_runs_the_app_middleware_chain`،
  `a_middleware_can_refuse_a_websocket_upgrade`،
  `a_middleware_that_answers_after_next_refuses_the_upgrade`).
  الترقية تتم فقط عندما ترجع السلسلة `101` الطرف النهائي دون تغيير. انتبه للفرق بين `101` المُصنَّع
  و`101` الذي يرجعه وسيط من عنده: الأول تصنعه الواجهة البروتوكولية عند تسليم المقبس ولا تسري عليه
  تمريرة CORS/الأمان/الضغط، وأما الثاني — دون بلوغ الطرف النهائي — فادّعاءُ انتقالٍ بروتوكولي لم
  يحدث، وترفضه نواةُ الخدمة بـ `500 Internal Server Error` بدل أن ترسله (منذ 2026-10-22). مقيسٌ في
  `a_hand_built_101_from_a_middleware_is_refused_with_500`: `HTTP/1.1 500` بجسمٍ فارغ
  و`Content-Length: 0` ولا شيء من ترويسات المصافحة التي ألصقها الوسيط، والاتصال يظلّ الخادمُ يفسّره
  HTTP/1 ويجيب طلباً تالياً بـ `200`؛ ومن نفس الوسيط، حين يُستدعى `next` فعلاً، تخرج الترقية الصحيحة
  بـ `101` ورمز القبول القياسي في RFC 6455 وتبدأ الجلسة. والقاعدة صارت في track 58 متعلقةً بالقيمة لا
  بالمكان: مخرج الردّ الواحد في النواة يستبدل **كل** `101` لم تصنعه الواجهة لتسليم مقبس، فيأخذ `101`
  الذي يرجعه معالج على مسار عادي الجواب نفسه، ويعطي HTTP/2 الـ`500` ذاته بدل إعادة تعيين الدفق
  (`a_101_without_a_handoff_is_never_served`، `a_101_from_a_middleware_is_refused_over_h2`). وما يبقى
  محصورًا هو الفئة: `103` أو `418` على مسار WebSocket ما تزال تُخدَم كما هي، وتوسيع الشرط إلى
  `status < 200` يُسقط الاختبار بـ `left: 500, right: 103`.
  والوسطاء لا يلغون الترقية بتعديل الترويسات؛ التفاصيل في
  `FULL_FRAMEWORK_DOCUMENTATION_AR.md`. - `framework/docs/GETTING_STARTED_AR.md:296`

- أشكال السلاسل الغريبة محسومة بنفس القاعدة: ما يصل للعميل هو **ردّ الوسيط** لا غير. وسيط ينقل
  `next(req)` إلى `tokio::spawn` ويكمل الطرف النهائي بـ `101` ثم يردّ 202، يُخدَم 202 ولا يُسلَّم
  أي مقبس (`a_middleware_that_forks_the_chain_still_answers_the_upgrade_request`)، ووسيط يبني
  مستقبَل السلسلة ثم يُلقيه يُخدَم رده هو (`a_middleware_that_abandons_the_chain_future_refuses_the_upgrade`)،
  ولا تبدأ معه أي جلسة. لكن **الرفض لا يلغي العمل**: إسقاط `JoinHandle` مهمةٍ منشأة لا يوقفها،
  فالحارس المُنشئ للسلسلة يستمر في التنفيذ بعد أن أُجيب العميل — الترخيص بالتسليم قرار على الردّ
  لا مفتاح إيقاف. والآلية مقيَسة لا متخيَّلة: استدعاء `next` يسجّل الطلب **بشكل متزامن** (جسم
  إغلاق الطرف النهائي يعمل قبل إرجاع مستقَبَله)، فإلقاء المستقبَل لا يعني أن الطرف النهائي لم يُبلَغ
  — الذي يمنع التسليم هو **حالة الردّ** لا بلوغ الطرف النهائي، ولذا كان الحارس مقارنة حالة وليس
  علماً. ولا يستطيع أي وسيط استدعاء
  `next` مرتين: `RequestContext` لا يُنسخ ولا يُبنى من خارج الحزمة، فالتكرار خطأ ترجمة لا سلوك
  غير مُختبَر. - `framework/docs/GETTING_STARTED_AR.md:317`

- لا يوجد مخزن ترويسات قابل للكتابة على `RequestContext`: مخزن واحد يُقرأ عبر `header`
  و`header_values` و`headers`، فلا وسيط يمنح ترقية بإضافة حقول ولا يسحبها بحذفها — رفض الترقية
  بردٍّ مُعاد (`a_middleware_cannot_grant_or_revoke_a_websocket_upgrade`؛ أغلق هذا `PROB-0005`
  في 0.2). - `framework/docs/GETTING_STARTED_AR.md:329`

- الحجم المخزَّن داخلها لا يدخل في ميزانية ذاكرة الجدولة — انظر `FEATURE_COMPLETENESS_MATRIX.md`
  البند 17. - `framework/docs/GETTING_STARTED_AR.md:333`

<a name="6-تجميع-المسارات"></a> - `framework/docs/GETTING_STARTED_AR.md:338`

### 6. تجميع المسارات (Route Groups) - `framework/docs/GETTING_STARTED_AR.md:339`

لتنظيم إصدارات الـ API وفصل المسارات الإدارية: - `framework/docs/GETTING_STARTED_AR.md:341`

<a name="7-معالجة-الأخطاء-ومحول-الردود"></a> - `framework/docs/GETTING_STARTED_AR.md:361`

### 7. معالجة الأخطاء ومحول الردود (Error Handling & IntoResponse) - `framework/docs/GETTING_STARTED_AR.md:362`

<a name="8-معاملات-المسارات"></a> - `framework/docs/GETTING_STARTED_AR.md:388`

### 8. معاملات المسارات (Zero-Copy Dynamic Path Parameters) - `framework/docs/GETTING_STARTED_AR.md:389`

قراءة المتغيرات من الرابط (مثل `/users/{id}` أو `/orgs/{org_id}/teams/{team_id}`): - `framework/docs/GETTING_STARTED_AR.md:391`

<a name="9-محرك-الذاكرة-منخفض-المستوى"></a> - `framework/docs/GETTING_STARTED_AR.md:402`

### 9. محرك الذاكرة منخفض المستوى ومزايا Aether الحصرية - `framework/docs/GETTING_STARTED_AR.md:403`

1. **`RequestArena` O(1) Bump Reset:** إعادة استخدام نفس كتلة الذاكرة (4KB) لاتصالات Keep-Alive بدون استدعاء `malloc/free` وبدون تفتيت للـ Heap. - `framework/docs/GETTING_STARTED_AR.md:405`

2. **64-Bit Method Bitmask:** فحص أفعال الـ HTTP بتعليمة معالج واحدة (Single CPU Cycle) في الـ L1 Cache. - `framework/docs/GETTING_STARTED_AR.md:406`

3. **Connection Control Block (CCB):** استهلاك ~420 بايت فقط لكل اتصال Socket خامل، مما يسمح بتشغيل 100,000 اتصال في أقل من 45MB RAM. - `framework/docs/GETTING_STARTED_AR.md:407`

4. **Precompiled Dependency Graph (DAG):** فحص وحل شجرة التبعيات وقت الإقلاع بدلاً من الـ Reflection البطيء في أطر لغات التفسير. - `framework/docs/GETTING_STARTED_AR.md:408`

<a name="10-مثال-تطبيقي-متكامل-وشامل"></a> - `framework/docs/GETTING_STARTED_AR.md:412`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| الدليل المرجعي والتوثيق الشامل لإطار عمل Aether Web Framework ⚡ | 1 | 7 |
| دليل المطور الكامل لبناء خوادم الويب وتطبيقات الـ APIs فائقة الأداء | 11 | 1 |
| الفهرس العام | 17 | 11 |
| 1. التثبيت والبدء السريع (Quick Start) | 32 | 0 |
| أ) إعداد ملف `Cargo.toml`: | 34 | 0 |
| ب) كتابة أول خادم في ملف `src/main.rs`: | 44 | 1 |
| 2. المعالجات غير المتزامنة والمزامنة (Sync & Async Handlers) | 65 | 1 |
| أ) المعالجة المتزامنة (Synchronous): | 69 | 0 |
| ب) المعالجة غير المتزامنة مع `.await` (Asynchronous): | 76 | 1 |
| 3. استخراج وقراءة بيانات الـ Body و JSON (Typed JSON & Body Extractors) | 96 | 0 |
| أ) استخراج JSON تلقائياً في بنية Struct (`req.json::<T>()`): | 98 | 0 |
| ب) قراءة الـ Body كنص UTF-8 أو بايتات خام: | 121 | 1 |
| 4. إدارة الحالة المشتركة (Global Application State) | 133 | 1 |
| 5. البرمجيات الوسيطة والحماية (Middleware & Security) | 176 | 0 |
| أ) تفعيل ترويسات الأمان (Security Headers Middleware): | 178 | 1 |
| ب) تفعيل سياسة تبادل الموارد (CORS Middleware): | 184 | 0 |
| ج) مسجل الطلبات المدمج (Microsecond Logger): | 195 | 5 |
| د) TLS على نفس المنفذ (In-process HTTPS/WSS): | 209 | 15 |
| هـ) HTTP/2 على نفس المنفذ | 232 | 20 |
| و) قيم تخصّ طلباً واحداً (`Extensions`) | 261 | 47 |
| 6. تجميع المسارات (Route Groups) | 339 | 2 |
| 7. معالجة الأخطاء ومحول الردود (Error Handling & IntoResponse) | 362 | 1 |
| 8. معاملات المسارات (Zero-Copy Dynamic Path Parameters) | 389 | 2 |
| 9. محرك الذاكرة منخفض المستوى ومزايا Aether الحصرية | 403 | 5 |
| 10. مثال تطبيقي متكامل وشامل (Full Production Blueprint) | 413 | 0 |

per-file cap: 577 quoted decision lines

