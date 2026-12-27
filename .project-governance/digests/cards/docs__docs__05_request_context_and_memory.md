# 05. السياق وتفادي الـ Allocations (RequestContext & Memory Management)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/05_request_context_and_memory.md`
- role: docs / kind: markdown / status: live
- size: 8.4 KiB, 142 line(s), sha256 `4a0f5ad18a63`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- تمت إعادة هندسة كائن سياق الطلب `RequestContext` في Aether لإلغاء أي تسريب للذاكرة (Zero Memory Leaks) وتقليل الحجوزات غير الضرورية. - `docs/05_request_context_and_memory.md:3`

## Headings

- # 05. السياق وتفادي الـ Allocations (RequestContext & Memory Management)
- ## 1. التخلص التام من `Box::leak`
- ### المشكلة السابقة:
- ### الحل المطبق:
- ## 2. بنية الـ `RequestContext`
- ## 3. تحسين تسلسل الاستجابة (Direct Buffer Serialization)

## Decision coverage (verbatim)

### 05. السياق وتفادي الـ Allocations (RequestContext & Memory Management) - `docs/05_request_context_and_memory.md:1`

تمت إعادة هندسة كائن سياق الطلب `RequestContext` في Aether لإلغاء أي تسريب للذاكرة (Zero Memory Leaks) وتقليل الحجوزات غير الضرورية. - `docs/05_request_context_and_memory.md:3`

### المشكلة السابقة: - `docs/05_request_context_and_memory.md:9`

كانت النسخ الأولية تستخدم `Box::leak(path.into_boxed_str())` لتحويل السلاسل النصية إلى `&'static str` لإرضاء الـ Borrow Checker أثناء التنفيذ غير المتزامن (`tokio::spawn`). - `docs/05_request_context_and_memory.md:10`

- **النتيجة الكارثية:** كل طلب وارد كان يقتطع جزءاً دائماً من الذاكرة (Memory Leak) لا يتحرر أبداً، مما يسبب امتلاء الرام وانهيار الخادم تحت الضغط العالي. - `docs/05_request_context_and_memory.md:11`

### الحل المطبق: - `docs/05_request_context_and_memory.md:13`

تم استبدال ذلك بملكية واضحة ومباشرة: - `docs/05_request_context_and_memory.md:14`

- النصوص تُدار كـ `String` منضبطة. - `docs/05_request_context_and_memory.md:15`

- البايتات تُدار كـ `Bytes` (التي توفر Zero-Copy slicing ومشاركة مؤشرات الذاكرة بحساب مراجع ذري ذرّي دون نسخ البايتات). - `docs/05_request_context_and_memory.md:16`

- فور انتهاء الـ Handler، يتم تحرير كافة هياكل الـ `RequestContext` تلقائياً عبر آلية الـ RAII في Rust. - `docs/05_request_context_and_memory.md:17`

### 2. بنية الـ `RequestContext` - `docs/05_request_context_and_memory.md:21`

الكتلة أدناه هي `framework/aether/src/app.rs:629-663` مع حذف التعليقات الطويلة، أي أنها مُقتطَفة
من المصدر لتُقرأ لا لتُترجَم في مشروع القارئ (`HeaderStore` و`HeaderLines` كلاهما `pub(crate) struct` — المخزن عند `app.rs:371` وعرضُ السطور عند `app.rs:453`
و`lines_for` دالة خاصة عند `app.rs:947`): - `docs/05_request_context_and_memory.md:23`

> `header_multi` هو مصدر الحقيقة الوحيد: `header()` تعيد أول سطر، و`header_values()` كل
> الأسطر بترتيب الشبكة، و`headers()` تعداد `(اسم صغير، أول سطر)` بلا ترتيب. وهو أيضاً ما
> تقرأه طبقات الإطار (CORS، ضغط المحتوى، قرار `Connection: close`). لا حقل عام قابل
> للكتابة: طبقة وسيطة تريد تمرير قرار إلى المعالج تستخدم `extensions_mut()`، وهي لكل طلب
> ولا يقرأها أي فحص داخلي في الإطار.
> الحقول `peer_addr` و`extensions` أُضيفا بعد كتابة هذه الصفحة أول مرة؛ ترك القائمة عليهما كان
> يجعلها تصف بنيةً لم تعد موجودة.
> و`peer_addr` يبقى عنوان المقبس أبداً؛ الهوية التي عُزي إليها الطلب تُقرأ من `ctx.client_addr()`،
> وهي `peer_addr` نفسها ما لم تسمِّ `enable_trusted_proxies` الوكلاء الموثوقين، وعندها فقط تُحل من
> سلسلة `Forwarded`/`X-Forwarded-For`. - `docs/05_request_context_and_memory.md:72`

### 3. تحسين تسلسل الاستجابة (Direct Buffer Serialization) - `docs/05_request_context_and_memory.md:85`

عند تجهيز الـ Response، تم استبدال استخدام الـ `format!()` والـ `String` الوسيطة بكتابة مباشرة إلى الـ `BytesMut` الخاص بالمقبس. الواجهة العامة ثلاث دوال (`framework/http/src/response.rs:403-433`)
كلها تُفوِّض إلى جسم واحد `write_http1_response` عند `response.rs:435`: - `docs/05_request_context_and_memory.md:87`

**الفائدة:** صفر Heap Allocations وسيطة لكتابة ترويسات الاستجابة. - `docs/05_request_context_and_memory.md:130`

- السطر الأول يُصدر `HTTP/1.{minor}` حيث `minor` نسخة الطلب لا ثابت `1.1`:
  `write_http1_to_for_request_version(&self, out, minor, include_body)` عند `response.rs:424-433`
  هو ما تستخدمه الاستجابات العادية، عبر المُصدِّر المشترك `write_http1_response`
  (`framework/aether/src/app.rs:4289-4291`)؛ وله نداء ثانٍ عند رفض ترقية WebSocket لتجاوز الميزانية،
  وهو رفضٌ يُكتب أيضاً بنسخة الطلب (`app.rs:3169`).
  أما مخارج الأخطاء والرفض (`app.rs:2585-2592` و`:4682` و`:3291` و`:4682`)
  فتمرّ عبر `write_http1_to`، أي `minor = 1` ثابت: تُكتب `HTTP/1.1` حتى لطلبٍ وصل بعنوان
  `HTTP/1.0`. الفرق مرئيّ لعميل 1.0 يقرأ نسخة الرد ليقرر بقاء الاتصال، والاتصال في هذه المسارات
  يُغلق بـ `Connection: close` على أي حال. - `docs/05_request_context_and_memory.md:132`

- كل قيمة ترويسة تمرّ عبر `sanitize_field_value` (`response.rs:524`)، لأن RFC 9110 §5.5
  يمنع CR وLF وNUL داخل قيمة الحقل — قيمة تحويها تسمح بحشو ترويسات كاملة في الرد. - `docs/05_request_context_and_memory.md:141`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 05. السياق وتفادي الـ Allocations (RequestContext & Memory Management) | 1 | 1 |
| 1. التخلص التام من `Box::leak` | 7 | 0 |
| المشكلة السابقة: | 9 | 2 |
| الحل المطبق: | 13 | 4 |
| 2. بنية الـ `RequestContext` | 21 | 13 |
| 3. تحسين تسلسل الاستجابة (Direct Buffer Serialization) | 85 | 14 |

per-file cap: 577 quoted decision lines

