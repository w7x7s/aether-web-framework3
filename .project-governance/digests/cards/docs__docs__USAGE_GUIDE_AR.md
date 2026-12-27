# دليل الاستخدام الكامل — إطار عمل Aether Web Framework

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/USAGE_GUIDE_AR.md`
- role: docs / kind: markdown / status: live
- size: 22.5 KiB, 663 line(s), sha256 `bd2ebc151455`
- modified: 2026-12-20

## Gist (first paragraph, verbatim)

- المسار: `C:\Users\hamza\Desktop\nwfm\aether-web-framework\docs\USAGE_GUIDE_AR.md` - `docs/USAGE_GUIDE_AR.md:3`

## Headings

- ## 12. OpenAPI / توثيق API تلقائي (اختياري)
- ## 13. الإعداد من متغيرات البيئة (AetherConfig)
- ## 14. تحسين البناء: وقت أقل وحجم أصغر (مهم)
- ### أ) إعداد `Cargo.toml` للنشر (المتوازن)
- ### ب) أمر البناء للنشر
- ### ج) تسريع إعادة البناء باستخدام sccache (مُوصى به)
- ### د) تفعيل فقط الميزات التي تحتاجها
- ### هـ) عن مجلد `target` الضخم
- ### جدول المقارنة للأوامر
- ## 15. مثال موقع متكامل وشامل (نسخة إنتاجية أولية)
- ## 16. مقارنة الميزات المفعّلة
- ## 17. known issues (مشاكل معروفة في هذا الإصدار)
- ## 18. قائمة فحص قبل النشر (قائمة تحقق)
- ## 19. الدعم والتطوير التالي

## Decision coverage (verbatim)

### دليل الاستخدام الكامل — إطار عمل Aether Web Framework - `docs/USAGE_GUIDE_AR.md:1`

المسار: `C:\Users\hamza\Desktop\nwfm\aether-web-framework\docs\USAGE_GUIDE_AR.md` - `docs/USAGE_GUIDE_AR.md:3`

هذا الدليل يشرح كل ما تحتاجه لبناء موقع إلكتروني أو API حقيقي باستخدام Aether، من التثبيت الأولي إلى النشر النهائي، مع أمثلة عملية جاهزة للنسخ واللصق. - `docs/USAGE_GUIDE_AR.md:5`

### 1. الحالة الحالية للإصدار - `docs/USAGE_GUIDE_AR.md:9`

> ⚠️ هذا إصدار تجريبي أول. تم قياس التخصيصات (allocations) ولكن لم تُجرى مقاييس أداء نهاية-إلى-نهاية (RPS/latency) بعد. لا تُستخدم أرقام أداء مطلقة حتى الآن. - `docs/USAGE_GUIDE_AR.md:28`

### 2. المتطلبات - `docs/USAGE_GUIDE_AR.md:32`

- **Rust** النسخة 1.98.1 أو أحدث مع `edition = "2024"`. - `docs/USAGE_GUIDE_AR.md:34`

- مدير الحزم `cargo` (مرفق مع Rust). - `docs/USAGE_GUIDE_AR.md:35`

- نظام تشغيل: تم الاختبار على Windows عبر PowerShell. - `docs/USAGE_GUIDE_AR.md:36`

### التحقق من التثبيت - `docs/USAGE_GUIDE_AR.md:38`

إذا لم يكن Rust مثبتاً، حمّله من [rustup.rs](https://rustup.rs/). - `docs/USAGE_GUIDE_AR.md:45`

### ب) إضافة Aether كاعتمادية - `docs/USAGE_GUIDE_AR.md:58`

في ملف `Cargo.toml` لموقعك: - `docs/USAGE_GUIDE_AR.md:60`

### ج) كتابة نقطة الدخول `src/main.rs` - `docs/USAGE_GUIDE_AR.md:87`

أبسط موقع ممكن: - `docs/USAGE_GUIDE_AR.md:89`

### د) تشغيل الموقع في وضع التطوير - `docs/USAGE_GUIDE_AR.md:151`

ثم افتح المتصفح على: `http://localhost:3000` - `docs/USAGE_GUIDE_AR.md:157`

### ه) قيم خاصة بالطلب (Extensions) - `docs/USAGE_GUIDE_AR.md:227`

للقيم التي تخص طلباً واحداً فقط (مثل هوية المستخدم بعد المصادقة): - `docs/USAGE_GUIDE_AR.md:229`

### أ) ترويسات الأمان (Security Headers) - `docs/USAGE_GUIDE_AR.md:248`

يضيف تلقائياً: `HSTS`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `X-XSS-Protection`. - `docs/USAGE_GUIDE_AR.md:253`

### ج) تسجيل الطلبات (Logger) - `docs/USAGE_GUIDE_AR.md:269`

الناتج على 형식: `⚡ [Aether] Get /api/products -> 200 (42µs)` - `docs/USAGE_GUIDE_AR.md:274`

### 7. الحالة المشتركة للتطبيق (App State) - `docs/USAGE_GUIDE_AR.md:287`

للمشتركات مثل قاعدة البيانات، إعدادات الموقع، إلخ: - `docs/USAGE_GUIDE_AR.md:289`

### 8. TLS / HTTPS على نفس المنفذ - `docs/USAGE_GUIDE_AR.md:319`

ملاحظات: - `docs/USAGE_GUIDE_AR.md:334`

- الشهادة والمفتاح يُتحقق منهما وقت البناء، ليس عند أول عميل. - `docs/USAGE_GUIDE_AR.md:335`

- يدعم SNI (متعدد نطاقات على نفس IP). - `docs/USAGE_GUIDE_AR.md:336`

- تجديد الشهادات بدون إعادة تشغيل عبر `replace_certificates`. - `docs/USAGE_GUIDE_AR.md:337`

- WebSocket يعمل فوق TLS (WSS). - `docs/USAGE_GUIDE_AR.md:338`

### 9. HTTP/2 - `docs/USAGE_GUIDE_AR.md:342`

فوق TLS: يُتفاوض عبر ALPN تلقائياً. فوق النص الصريح: يتطلب معرفة سابقة (prior knowledge) كما في RFC 9113. - `docs/USAGE_GUIDE_AR.md:348`

### أ) إعداد `Cargo.toml` للنشر (المتوازن) - `docs/USAGE_GUIDE_AR.md:407`

في ملف `Cargo.toml` لموقعك: - `docs/USAGE_GUIDE_AR.md:409`

```toml
[profile.release]
opt-level = "s"      # تحسين للحجم مع أداء تشغيل جيد
strip = true         # يزيل رموز التصحيح من الملف النهائي → يقلل الحجم كثيراً
lto = false          # أوقف LTO لتجنب بطء البناء الشديد (المكسب في الحجم محدود لموقع بسيط)
codegen-units = 16   # بناء متوازي وسريع
incremental = true   # تخزين مؤقت للبناء (مفعل افتراضياً)
```

- source: `docs/USAGE_GUIDE_AR.md:411`

### ج) تسريع إعادة البناء باستخدام sccache (مُوصى به) - `docs/USAGE_GUIDE_AR.md:426`

هذا يخزن نتائج المترجم، فبمجرد بناء مرة، أي تعديل بسيط في كود موقعك يُعاد بناؤه في ثوانٍ بدلاً من دقائق. - `docs/USAGE_GUIDE_AR.md:428`

### د) تفعيل فقط الميزات التي تحتاجها - `docs/USAGE_GUIDE_AR.md:436`

في `Cargo.toml` لموقعك، لا تضف `features = ["full"]` إلا إذا احتجت TLS/WebSocket/OpenAPI. كل ميزة إضافية تزيد وقت البناء وحجم الملف. - `docs/USAGE_GUIDE_AR.md:438`

### هـ) عن مجلد `target` الضخم - `docs/USAGE_GUIDE_AR.md:445`

حجم 1.5 جيجابايت في `target/debug` هو **طبيعي** في Rust لأن Cargo يحتفظ بكل المكتبات المترجمة (tokio, serde, hyper, إلخ) لتسريع المباني اللاحقة. - `docs/USAGE_GUIDE_AR.md:447`

**لا تحذف `target` باستمرار.** إذا نفدت المساحة.Execute مرة واحدة فقط: - `docs/USAGE_GUIDE_AR.md:449`

ثم أعِد البناء؛ سيُعاد تحميل ما يلزم فقط في المرات القادمة. - `docs/USAGE_GUIDE_AR.md:453`

### 15. مثال موقع متكامل وشامل (نسخة إنتاجية أولية) - `docs/USAGE_GUIDE_AR.md:466`

احفظ هذا كملف `src/main.rs` في مشروعك: - `docs/USAGE_GUIDE_AR.md:468`

### 16. مقارنة الميزات المفعّلة - `docs/USAGE_GUIDE_AR.md:597`

للأعلى كاملة (للاختبار والتطوير): - `docs/USAGE_GUIDE_AR.md:611`

### 17. known issues (مشاكل معروفة في هذا الإصدار) - `docs/USAGE_GUIDE_AR.md:619`

| المشكلة | الحالة | الحل المؤقت | - `docs/USAGE_GUIDE_AR.md:621`

|--------|-------|------------| - `docs/USAGE_GUIDE_AR.md:622`

| اختبار ويب سوكيت ضغط (`prepared_message_respects_sliding_window_when_takeover_enabled`) يفشل | معطل مسبقاً، غير مرتبط بالتغييرات الأخيرة | لا تستخدم ميزة `compression` مع `websocket` معاً حتى يتم الإصلاح، أو تجنب هذا الاختبار في الـ CI | - `docs/USAGE_GUIDE_AR.md:623`

| لا توجد مقاييس أداء end-to-end (RPS/latency) | غير مقاس بعد | لا تعتمد على أرقام أداء مطلقة؛ اختبر موقعك تحت حمل واقعي قبل النشر | - `docs/USAGE_GUIDE_AR.md:624`

| تحسين PERF-006 مؤجّل | التخصيصات المتبقية 4 لكل طلب (حقول عامة) | لا affects 기능ية الموقع؛ يمكن قبولها في الإصدار التجريبي | - `docs/USAGE_GUIDE_AR.md:625`

### 19. الدعم والتطوير التالي - `docs/USAGE_GUIDE_AR.md:651`

هذا الإصدار جاهز للاستخدام التجريبي. للدورات القادمة: - `docs/USAGE_GUIDE_AR.md:653`

- مقاييس أداء نهاية-إلى-نهاية مقابل أطر منافسة (Axum, Actix, إلخ). - `docs/USAGE_GUIDE_AR.md:654`

- PERF-006 لتقليل تخصيصات الطلب (يتطلب قرار واجهة API). - `docs/USAGE_GUIDE_AR.md:655`

- إصلاح اختبار ويب سوكيت الضغط. - `docs/USAGE_GUIDE_AR.md:656`

**تم التوثيق في:** 2026-12-20
**الإصدار:** Aether 0.2.0 (تجريبي أول)
**المسار:** `C:\Users\hamza\Desktop\nwfm\aether-web-framework\docs\USAGE_GUIDE_AR.md`
**المرجع التقني:** `C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\docs\engineering-implementation\PROGRESS.md` - `docs/USAGE_GUIDE_AR.md:660`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| دليل الاستخدام الكامل — إطار عمل Aether Web Framework | 1 | 2 |
| 1. الحالة الحالية للإصدار | 9 | 1 |
| 2. المتطلبات | 32 | 3 |
| التحقق من التثبيت | 38 | 1 |
| 3. الإعداد الأولي لموقعك | 49 | 0 |
| أ) إنشاء مشروع Rust جديد | 51 | 0 |
| ب) إضافة Aether كاعتمادية | 58 | 1 |
| ج) كتابة نقطة الدخول `src/main.rs` | 87 | 1 |
| د) تشغيل الموقع في وضع التطوير | 151 | 1 |
| 4. مرجع المسارات (Routing API) | 161 | 0 |
| مثال مع معاملات المسار (Path Parameters) | 175 | 0 |
| 5. استخراج بيانات الطلب (Request Extraction) | 186 | 0 |
| أ) قراءة الـ Body كنص | 188 | 0 |
| ب) قراءة الـ Body كبايتات خام | 194 | 0 |
| ج) تحليل JSON تلقائياً | 200 | 0 |
| د) ترويسات الطلب | 220 | 0 |
| ه) قيم خاصة بالطلب (Extensions) | 227 | 1 |
| 6. البرمجيات الوسيطة (Middleware) | 246 | 0 |
| أ) ترويسات الأمان (Security Headers) | 248 | 1 |
| ب) CORS (مشاركة الموارد بين المواقع) | 255 | 0 |
| ج) تسجيل الطلبات (Logger) | 269 | 1 |
| د) تحديد المعدل (Rate Limiter) | 276 | 0 |
| 7. الحالة المشتركة للتطبيق (App State) | 287 | 1 |
| 8. TLS / HTTPS على نفس المنفذ | 319 | 5 |
| 9. HTTP/2 | 342 | 1 |
| 10. WebSocket (اختياري) | 352 | 0 |
| 11. الضغط (Compression - اختياري) | 369 | 0 |
| 12. OpenAPI / توثيق API تلقائي (اختياري) | 378 | 0 |
| 13. الإعداد من متغيرات البيئة (AetherConfig) | 388 | 0 |
| 14. تحسين البناء: وقت أقل وحجم أصغر (مهم) | 405 | 0 |
| أ) إعداد `Cargo.toml` للنشر (المتوازن) | 407 | 9 |
| ب) أمر البناء للنشر | 420 | 0 |
| ج) تسريع إعادة البناء باستخدام sccache (مُوصى به) | 426 | 1 |
| د) تفعيل فقط الميزات التي تحتاجها | 436 | 1 |
| هـ) عن مجلد `target` الضخم | 445 | 3 |
| جدول المقارنة للأوامر | 455 | 0 |
| 15. مثال موقع متكامل وشامل (نسخة إنتاجية أولية) | 466 | 1 |
| 16. مقارنة الميزات المفعّلة | 597 | 1 |
| 17. known issues (مشاكل معروفة في هذا الإصدار) | 619 | 5 |
| 18. قائمة فحص قبل النشر (قائمة تحقق) | 629 | 0 |
| 19. الدعم والتطوير التالي | 651 | 8 |

per-file cap: 577 quoted decision lines

