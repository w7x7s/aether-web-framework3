# دليل المستخدم الشامل — إطار عمل Aether للإنتاج التجريبي

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/USER_GUIDE_AR.md`
- role: framework-docs / kind: markdown / status: live
- size: 20.1 KiB, 618 line(s), sha256 `7fff526938cf`
- modified: 2026-12-20

## Gist (first paragraph, verbatim)

- الهدف من هذا المستند: تمكينك من بناء موقع إلكتروني或 API حقيقي باستخدام Aether، مع كل التفاصيل العملية، الأمثلة الجاهزة، الإعدادات، وخطوات النشر. - `framework/docs/USER_GUIDE_AR.md:3`

## Headings

- ## 9. HTTP/2
- ## 10. WebSocket (اختياري)
- ## 11. الضغط (Compression - اختياري)
- ## 12. OpenAPI / توثيق API تلقائي (اختياري)
- ## 13. الإعداد من متغيرات البيئة (AetherConfig)
- ## 14. بناء الإصدار الإنتاجي
- ### أ) بناء عادي (أداء متوازن)
- ### ب) بناء مضغوط للحجم (مُوصى به للنشر)
- ### ج) تشغيل الملف التنفيذي
- ## 15. مثال موقع متكامل وشامل (نسخة إنتاجية أولية)
- ## 16. مقارنة الميزات المفعّلة
- ## 17. known issues (مشاكل معروفة في هذا الإصدار)
- ## 18. التحقق من أن كل شيء يعمل (قائمة فحص قبل النشر)
- ## 19. الدعم والتطوير التالي

## Decision coverage (verbatim)

### دليل المستخدم الشامل — إطار عمل Aether للإنتاج التجريبي - `framework/docs/USER_GUIDE_AR.md:1`

الهدف من هذا المستند: تمكينك من بناء موقع إلكتروني或 API حقيقي باستخدام Aether، مع كل التفاصيل العملية، الأمثلة الجاهزة، الإعدادات، وخطوات النشر. - `framework/docs/USER_GUIDE_AR.md:3`

### 1. الحالة الحالية للإصدار (تجريبي أول) - `framework/docs/USER_GUIDE_AR.md:7`

> ⚠️ هذا إصدار تجريبي أول. تم قياس التخصيصات (allocations) ولكن لم تُجرى مقاييس أداء نهاية-إلى-نهاية (RPS/latency) بعد. لا تُستخدم أرقام أداء مطلقة حتى الآن. - `framework/docs/USER_GUIDE_AR.md:25`

### 2. المتطلبات - `framework/docs/USER_GUIDE_AR.md:29`

- **Rust** النسخة 1.98.1 أو أحدث، مع `edition = "2024"`. - `framework/docs/USER_GUIDE_AR.md:31`

- نظام التشغيل: تم الاختبار على **Windows** (PowerShell). يعمل على Linux/macOS دون تغييرات كود متوقعة، لكنه لم يُختبر بعد. - `framework/docs/USER_GUIDE_AR.md:32`

- مدير الحزم: `cargo` مرفق مع Rust. - `framework/docs/USER_GUIDE_AR.md:33`

### التحقق من تثبيت Rust - `framework/docs/USER_GUIDE_AR.md:35`

إذا لم يكن مثبتاً، حمّله من [rustup.rs](https://rustup.rs/). - `framework/docs/USER_GUIDE_AR.md:42`

### ب) إضافة Aether كاعتمادية - `framework/docs/USER_GUIDE_AR.md:55`

في ملف `Cargo.toml` لمشروعك: - `framework/docs/USER_GUIDE_AR.md:57`

### ج) كتابة نقطة الدخول `src/main.rs` - `framework/docs/USER_GUIDE_AR.md:77`

أبسط موقع ممكن: - `framework/docs/USER_GUIDE_AR.md:79`

### د) تشغيل الموقع في وضع التطوير - `framework/docs/USER_GUIDE_AR.md:141`

ثم افتح المتصفح على: `http://localhost:3000` - `framework/docs/USER_GUIDE_AR.md:147`

### ه) قيم خاصة بالطلب (Extensions) - `framework/docs/USER_GUIDE_AR.md:217`

للقيم التي تخص طلباً واحداً فقط (مثل هوية المستخدم بعد المصادقة): - `framework/docs/USER_GUIDE_AR.md:219`

### أ) ترويسات الأمان (Security Headers) - `framework/docs/USER_GUIDE_AR.md:238`

يضيف تلقائياً: `HSTS`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `X-XSS-Protection`. - `framework/docs/USER_GUIDE_AR.md:243`

### ج) تسجيل الطلبات (Logger) - `framework/docs/USER_GUIDE_AR.md:259`

الناتج على 형식: `⚡ [Aether] Get /api/products -> 200 (42µs)` - `framework/docs/USER_GUIDE_AR.md:264`

### 7. الحالة المشتركة للتطبيق (App State) - `framework/docs/USER_GUIDE_AR.md:277`

للمشتركات مثل قاعدة البيانات، إعدادات الموقع، إلخ: - `framework/docs/USER_GUIDE_AR.md:279`

### 8. TLS / HTTPS على نفس المنفذ - `framework/docs/USER_GUIDE_AR.md:309`

ملاحظات: - `framework/docs/USER_GUIDE_AR.md:324`

- الشهادة والمفتاح يُتحقق منهما وقت البناء، ليس عند أول عميل. - `framework/docs/USER_GUIDE_AR.md:325`

- يدعم SNI (متعدد نطاقات على نفس IP). - `framework/docs/USER_GUIDE_AR.md:326`

- تجديد الشهادات بدون إعادة تشغيل عبر `replace_certificates`. - `framework/docs/USER_GUIDE_AR.md:327`

- WebSocket يعمل فوق TLS (WSS). - `framework/docs/USER_GUIDE_AR.md:328`

### 9. HTTP/2 - `framework/docs/USER_GUIDE_AR.md:332`

فوق TLS: يُتفاوض عبر ALPN تلقائياً. فوق النص الصريح: يتطلب معرفة سابقة (prior knowledge) كما في RFC 9113. - `framework/docs/USER_GUIDE_AR.md:338`

### أ) بناء عادي (أداء متوازن) - `framework/docs/USER_GUIDE_AR.md:397`

حجم الملف: ~971 KB - `framework/docs/USER_GUIDE_AR.md:402`

### ب) بناء مضغوط للحجم (مُوصى به للنشر) - `framework/docs/USER_GUIDE_AR.md:404`

حجم الملف: ~773 KB (~20% توفّر، نفس الوظائف) - `framework/docs/USER_GUIDE_AR.md:409`

### 15. مثال موقع متكامل وشامل (نسخة إنتاجية أولية) - `framework/docs/USER_GUIDE_AR.md:421`

احفظ هذا كملف `src/main.rs` في مشروعك: - `framework/docs/USER_GUIDE_AR.md:423`

### 16. مقارنة الميزات المفعّلة - `framework/docs/USER_GUIDE_AR.md:553`

للأعلى पूरी الميزات (للاختبار والتطوير): - `framework/docs/USER_GUIDE_AR.md:567`

### 17. known issues (مشاكل معروفة في هذا الإصدار) - `framework/docs/USER_GUIDE_AR.md:575`

| المشكلة | الحالة | الحل المؤقت | - `framework/docs/USER_GUIDE_AR.md:577`

|--------|-------|------------| - `framework/docs/USER_GUIDE_AR.md:578`

| اختبار ويب سوكيت ضغط (`prepared_message_respects_sliding_window_when_takeover_enabled`) يفشل | معطل مسبقاً، غير مرتبط بالتغييرات الأخيرة | لا تستخدم ميزة `compression` مع `websocket` معاً حتى يتم الإصلاح، أو تجنب هذا الاختبار في الـ CI | - `framework/docs/USER_GUIDE_AR.md:579`

| لا توجد مقاييس أداء end-to-end (RPS/latency) | غير مقاس بعد | لا تعتمد على أرقام أداء مطلقة؛ اختبر موقعك تحت حمل واقعي قبل النشر | - `framework/docs/USER_GUIDE_AR.md:580`

| 퍼면س PERF-006 مؤجّل | التخصيصات المتبقية 4 لكل طلب (حقول عامة) | لا affects 기능ية الموقع؛ يمكن قبولها في الإصدار التجريبي | - `framework/docs/USER_GUIDE_AR.md:581`

### 19. الدعم والتطوير التالي - `framework/docs/USER_GUIDE_AR.md:607`

هذا الإصدار جاهز للاستخدام التجريبي. للدورات القادمة: - `framework/docs/USER_GUIDE_AR.md:609`

- مقاييس أداء نهاية-إلى-نهاية مقابل أطر منافسة (Axum, Actix, إلخ). - `framework/docs/USER_GUIDE_AR.md:610`

- PERF-006 لتقليل تخصيصات الطلب (يتطلب قرار واجهة API). - `framework/docs/USER_GUIDE_AR.md:611`

- إصلاح اختبار ويب سوكيت الضغط. - `framework/docs/USER_GUIDE_AR.md:612`

**تم التوثيق في:** 2026-12-20
**الإصدار:** Aether 0.2.0 (تجريبي أول)
**المسار:** `C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\docs\engineering-implementation\PROGRESS.md` - `framework/docs/USER_GUIDE_AR.md:616`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| دليل المستخدم الشامل — إطار عمل Aether للإنتاج التجريبي | 1 | 1 |
| 1. الحالة الحالية للإصدار (تجريبي أول) | 7 | 1 |
| 2. المتطلبات | 29 | 3 |
| التحقق من تثبيت Rust | 35 | 1 |
| 3. الإعداد الأولي لمشروع موقعك | 46 | 0 |
| أ) إنشاء مشروع Rust جديد | 48 | 0 |
| ب) إضافة Aether كاعتمادية | 55 | 1 |
| ج) كتابة نقطة الدخول `src/main.rs` | 77 | 1 |
| د) تشغيل الموقع في وضع التطوير | 141 | 1 |
| 4. مرجع المسارات (Routing API) | 151 | 0 |
| مثال مع معاملات المسار (Path Parameters) | 165 | 0 |
| 5. استخراج بيانات الطلب (Request Extraction) | 176 | 0 |
| أ) قراءة الـ Body كنص | 178 | 0 |
| ب) قراءة الـ Body كبايتات خام | 184 | 0 |
| ج) تحليل JSON تلقائياً | 190 | 0 |
| د) ترويسات الطلب | 210 | 0 |
| ه) قيم خاصة بالطلب (Extensions) | 217 | 1 |
| 6. البرمجيات الوسيطة (Middleware) | 236 | 0 |
| أ) ترويسات الأمان (Security Headers) | 238 | 1 |
| ب) CORS (مشاركة الموارد بين المواقع) | 245 | 0 |
| ج) تسجيل الطلبات (Logger) | 259 | 1 |
| د) تحديد المعدل (Rate Limiter) | 266 | 0 |
| 7. الحالة المشتركة للتطبيق (App State) | 277 | 1 |
| 8. TLS / HTTPS على نفس المنفذ | 309 | 5 |
| 9. HTTP/2 | 332 | 1 |
| 10. WebSocket (اختياري) | 342 | 0 |
| 11. الضغط (Compression - اختياري) | 359 | 0 |
| 12. OpenAPI / توثيق API تلقائي (اختياري) | 368 | 0 |
| 13. الإعداد من متغيرات البيئة (AetherConfig) | 378 | 0 |
| 14. بناء الإصدار الإنتاجي | 395 | 0 |
| أ) بناء عادي (أداء متوازن) | 397 | 1 |
| ب) بناء مضغوط للحجم (مُوصى به للنشر) | 404 | 1 |
| ج) تشغيل الملف التنفيذي | 411 | 0 |
| 15. مثال موقع متكامل وشامل (نسخة إنتاجية أولية) | 421 | 1 |
| 16. مقارنة الميزات المفعّلة | 553 | 1 |
| 17. known issues (مشاكل معروفة في هذا الإصدار) | 575 | 5 |
| 18. التحقق من أن كل شيء يعمل (قائمة فحص قبل النشر) | 585 | 0 |
| 19. الدعم والتطوير التالي | 607 | 7 |

per-file cap: 577 quoted decision lines

