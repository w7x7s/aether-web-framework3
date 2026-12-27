# 02. معالجة شبكة TCP والتأطير (TCP Framing & Connection Buffering)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/02_tcp_framing_and_buffering.md`
- role: docs / kind: markdown / status: live
- size: 5.1 KiB, 101 line(s), sha256 `dd70ccba623e`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- في بروتوكول TCP، قد تصل بيانات طلب HTTP مجزأة عبر حزم (Segments) متعددة، أو قد تصل عدة طلبات متتالية ضمن قراءة شبكية واحدة (HTTP Pipelining / Keep-Alive). - `docs/02_tcp_framing_and_buffering.md:3`

## Headings

- # 02. معالجة شبكة TCP والتأطير (TCP Framing & Connection Buffering)
- ## 1. مشكلة التجزئة والحل الهندسي في Aether
- ### المشكلة السابقة (Naïve Fixed Buffer):
- ### الحل المطبق (Persistent Two-Tier Framing):
- ## 2. إدارة الذاكرة واقتطاع البايتات (`split_to`)
- ## 3. كود المعالجة في الـ Runtime (`app.rs`)

## Decision coverage (verbatim)

### 02. معالجة شبكة TCP والتأطير (TCP Framing & Connection Buffering) - `docs/02_tcp_framing_and_buffering.md:1`

في بروتوكول TCP، قد تصل بيانات طلب HTTP مجزأة عبر حزم (Segments) متعددة، أو قد تصل عدة طلبات متتالية ضمن قراءة شبكية واحدة (HTTP Pipelining / Keep-Alive). - `docs/02_tcp_framing_and_buffering.md:3`

### المشكلة السابقة (Naïve Fixed Buffer): - `docs/02_tcp_framing_and_buffering.md:9`

قراءة البيانات في مصفوفة `[u8; 8192]` وفصلها عن القراءات التالية كان يؤدي إلى: - `docs/02_tcp_framing_and_buffering.md:10`

1. فشل قراءة طلبات `POST` أو الطلبات ذات الترويسات الكبيرة بـ `400 Bad Request` عند وصولها عبر أكثر من TCP packet. - `docs/02_tcp_framing_and_buffering.md:11`

2. فقدان البيانات المتبقية عند وجود طلب ثانٍ في نفس القراءة. - `docs/02_tcp_framing_and_buffering.md:12`

### 2. إدارة الذاكرة واقتطاع البايتات (`split_to`) - `docs/02_tcp_framing_and_buffering.md:49`

باستخدام `BytesMut::split_to(consumed)`: - `docs/02_tcp_framing_and_buffering.md:51`

- يتم فصل الشريحة التي تم استهلاكها بالكامل بـ $O(1)$ ودون أي عمليات نسخ للذاكرة (Zero-Copy pointer slicing). - `docs/02_tcp_framing_and_buffering.md:52`

- البايتات المتبقية في `conn_buf` تصبح هي بداية الطلب التالي مباشرة. - `docs/02_tcp_framing_and_buffering.md:53`

- `split_to` لا يُصغّر الكتلة المحجوزة: بافر ضاعفه جسمٌ كبير يبقى مضاعَفاً لبقية عمر المقبس،
  لذلك يعيد `app.rs:3300-3304` بناءه بحجمه الابتدائي عندما يفرغ، ويُسعَّر الحجز حسب
  `capacity()` لا حسب عدد البايتات المكتوبة (`app.rs:4289-4291`). - `docs/02_tcp_framing_and_buffering.md:54`

- `aether_core::RequestArena` (تصفير بـ $O(1)$ عبر `arena.reset()`) كائن مُختبَر
  (`framework/tests/src/lib.rs`) لكنه ليس في حلقة الخدمة الحيّة: مكانه الوحيد الذي يُستخدم فيه
  هو `framework/runtime/src/worker.rs:24` داخل حلقة نموذجية قديمة لا يستدعيها شيء
  (`framework/runtime/src/lib.rs:3-11`). - `docs/02_tcp_framing_and_buffering.md:57`

### 3. كود المعالجة في الـ Runtime (`app.rs`) - `docs/02_tcp_framing_and_buffering.md:64`

هذا المقتطف مركّب من حلقة الخدمة الفعلية: رأس الحلقة ونداء المحلل عند
`framework/aether/src/app.rs:2665`، وتقديم البافر بـ `split_to(consumed)` عند `:3169`،
وفرعا `Ok(None)` و`Err(err)` عند `app.rs:3291` و`app.rs:3291` (حُذف منه جسم تنفيذ الطلب وأسباب الخطأ)،
وهو ليُقرأ لا ليُترجَم: الدالة التي تُحلّل الرأس هي
`parse_request_incremental` وليست `RequestView::parse` (الأخيرة موجودة في
`framework/http/src/parser.rs:59` لكنها تخصّ حلقة `runtime/worker.rs` القديمة).
بين رأس الحلقة ونداء المحلل يقف فرع `route_stream`: مسارٌ مُسجَّل به يُخدَم من رأسه وحده
(`parse_request_head`)، فجسمه يصل أثناء تنفيذ المعالج ولا يدخل هذا البافر أصلاً — ومن هنا كان
نطاق `app.rs:2665` أطول من المقتطف: - `docs/02_tcp_framing_and_buffering.md:66`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 02. معالجة شبكة TCP والتأطير (TCP Framing & Connection Buffering) | 1 | 1 |
| 1. مشكلة التجزئة والحل الهندسي في Aether | 7 | 0 |
| المشكلة السابقة (Naïve Fixed Buffer): | 9 | 3 |
| الحل المطبق (Persistent Two-Tier Framing): | 14 | 0 |
| 2. إدارة الذاكرة واقتطاع البايتات (`split_to`) | 49 | 10 |
| 3. كود المعالجة في الـ Runtime (`app.rs`) | 64 | 9 |

per-file cap: 577 quoted decision lines

