# 06. البرمجيات الوسيطة والأداء (Middleware & Hot-Path Optimization)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/06_middleware_and_performance.md`
- role: docs / kind: markdown / status: live
- size: 2.8 KiB, 43 line(s), sha256 `30c4bca9bfbf`
- modified: 2026-11-13

## Gist (first paragraph, verbatim)

- تعتبر البرمجيات الوسيطة (Middleware) جزءاً حساساً جداً للأداء لأنها تُنفذ مع كل طلب وارد. - `docs/06_middleware_and_performance.md:3`

## Headings

- # 06. البرمجيات الوسيطة والأداء (Middleware & Hot-Path Optimization)
- ## 1. مشكلة الـ Global Locks في السجلات (`println!`)
- ### تحليل المشكلة:
- ### الحل المطبق:
- ## 2. برمجية الأمان وحماية المسارات (Security & Static Files)
- ### منع اختراق المسارات (Path Traversal Protection):
- ## 3. برمجية CORS الفائقة

## Key lines (verbatim)

- [decision] إضافة ترويسة `#[inline(always)]` لضمان أن استدعاء الـ Logger لا يضيف أي Overhead في حالة التعطيل (Zero-Cost Abstraction). - `docs/06_middleware_and_performance.md:16`
- [verdict] (تم التحقق من هذا المقطع بـ `cargo check` بتاريخ 2026-10-22 في مشروع مؤقت يعتمد على `aether` بالمسار — exit 0 بلا تحذيرات.) - `docs/06_middleware_and_performance.md:25`

## Decision coverage (verbatim)

### 06. البرمجيات الوسيطة والأداء (Middleware & Hot-Path Optimization) - `docs/06_middleware_and_performance.md:1`

تعتبر البرمجيات الوسيطة (Middleware) جزءاً حساساً جداً للأداء لأنها تُنفذ مع كل طلب وارد. - `docs/06_middleware_and_performance.md:3`

### تحليل المشكلة: - `docs/06_middleware_and_performance.md:9`

في اختبارات الضغط السابقة، بلغ الأداء ~1,635 RPS فقط رغم أن وقت معالجة الخادم الفعلي كان بين 6 و25 ميكروثانية. - `docs/06_middleware_and_performance.md:10`

- **السبب الجذري:** كان الـ `LoggerMiddleware` يستدعي `println!()` مع كل طلب. في معيار Rust القياسي، `println!` تستحوذ على `std::io::stdout().lock()`. - `docs/06_middleware_and_performance.md:11`

- هذا القفل هو **Global Mutex** مشترك بين كافة الـ Threads و الـ Tokio Tasks، مما سبب طابور انتظار ضخم (Lock Contention) خنق التوازي بالكامل ورفع زمن الاستجابة إلى ~10ms. - `docs/06_middleware_and_performance.md:12`

### الحل المطبق: - `docs/06_middleware_and_performance.md:14`

1. تعطيل الطباعة على الـ Hot Path افتراضياً في بيئة الإنتاج واختبارات الـ Benchmarks. - `docs/06_middleware_and_performance.md:15`

2. إضافة ترويسة `#[inline(always)]` لضمان أن استدعاء الـ Logger لا يضيف أي Overhead في حالة التعطيل (Zero-Cost Abstraction). - `docs/06_middleware_and_performance.md:16`

3. إمكانية تفعيل السجلات في بيئة التطوير عبر `enable_request_logging` (لا وجود لدالة `with_logger`،
   و`LoggerMiddleware` لا يُمرَّر إلى التطبيق يدويًا): - `docs/06_middleware_and_performance.md:17`

   (تم التحقق من هذا المقطع بـ `cargo check` بتاريخ 2026-10-22 في مشروع مؤقت يعتمد على `aether`
   بالمسار — exit 0 بلا تحذيرات.) - `docs/06_middleware_and_performance.md:25`

### منع اختراق المسارات (Path Traversal Protection): - `docs/06_middleware_and_performance.md:32`

تحتوي دالة `safe_resolve_path` على فحص صارم للمسارات الثابتة: - `docs/06_middleware_and_performance.md:33`

- حظر تسلسل `..` للرجوع للخلف. - `docs/06_middleware_and_performance.md:34`

- حظر الـ Double URL Encoding (`%252e%252e`). - `docs/06_middleware_and_performance.md:35`

- حظر حروف الـ Null Byte (`\0`). - `docs/06_middleware_and_performance.md:36`

- التأكد الحتمي من أن المسار الناتج يقع تحت المجلد الجذري المصرح به (`starts_with(base_dir)`). - `docs/06_middleware_and_performance.md:37`

### 3. برمجية CORS الفائقة - `docs/06_middleware_and_performance.md:41`

تسمح برمجية CORS بضبط السياسات (Allowed Origins, Methods, Headers) مع تطبيقها مباشرة على الاستجابة دون إعادة تخصيص نصوص. - `docs/06_middleware_and_performance.md:43`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 06. البرمجيات الوسيطة والأداء (Middleware & Hot-Path Optimization) | 1 | 1 |
| 1. مشكلة الـ Global Locks في السجلات (`println!`) | 7 | 0 |
| تحليل المشكلة: | 9 | 3 |
| الحل المطبق: | 14 | 6 |
| 2. برمجية الأمان وحماية المسارات (Security & Static Files) | 30 | 0 |
| منع اختراق المسارات (Path Traversal Protection): | 32 | 5 |
| 3. برمجية CORS الفائقة | 41 | 1 |

per-file cap: 577 quoted decision lines

