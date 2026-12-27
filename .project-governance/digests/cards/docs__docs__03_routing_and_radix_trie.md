# 03. محرك التوجيه وخوارزمية الـ Radix Trie (Routing Engine)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/03_routing_and_radix_trie.md`
- role: docs / kind: markdown / status: live
- size: 3.9 KiB, 88 line(s), sha256 `77357e10cc10`
- modified: 2026-10-31

## Gist (first paragraph, verbatim)

- تم تصميم محرك التوجيه في Aether لتحقيق سرعة بحث متناهية $O(K)$ حيث $K$ هو عدد مقاطع المسار، مع تقليل التخصيصات في الذاكرة (Allocations) إلى الصفر في المسارات العادية. - `docs/03_routing_and_radix_trie.md:3`

## Headings

- # 03. محرك التوجيه وخوارزمية الـ Radix Trie (Routing Engine)
- ## 1. شجرة التوجيه الراديكسية (Radix Trie Architecture)
- ## 2. أسبقية مطابقة المسارات الحتمية (Deterministic Route Precedence)
- ## 3. مطابقة أساليب HTTP عبر الـ Bitmask (Single-Instruction Method Matching)
- ## 4. تقليل الـ Allocations باستخدام `SmallVec`

## Decision coverage (verbatim)

### 03. محرك التوجيه وخوارزمية الـ Radix Trie (Routing Engine) - `docs/03_routing_and_radix_trie.md:1`

تم تصميم محرك التوجيه في Aether لتحقيق سرعة بحث متناهية $O(K)$ حيث $K$ هو عدد مقاطع المسار، مع تقليل التخصيصات في الذاكرة (Allocations) إلى الصفر في المسارات العادية. - `docs/03_routing_and_radix_trie.md:3`

### 1. شجرة التوجيه الراديكسية (Radix Trie Architecture) - `docs/03_routing_and_radix_trie.md:7`

يتم تخزين المسارات في شجرة مقاطع (`RouteNode`) بدلاً من البحث الخطي: - `docs/03_routing_and_radix_trie.md:9`

### 2. أسبقية مطابقة المسارات الحتمية (Deterministic Route Precedence) - `docs/03_routing_and_radix_trie.md:27`

لضمان عدم وجود أي غموض في مطابقة الروابط، يتبع الـ Router الترتيب الصارم التالي: - `docs/03_routing_and_radix_trie.md:29`

1. **المسارات الثابتة أولاً (Exact Static Match)**: مثل `/users/me` - `docs/03_routing_and_radix_trie.md:31`

2. **المعلمات الديناميكية ثانياً (Parameterized Match)**: مثل `/users/{id}` — الصيغة الوحيدة التي
   يقرأها `router/src/trie.rs:126` كمعلمة هي المقطع المحاط بأقواس معقوفة؛ `:id` يبقى مقطعًا ثابتًا
   حرفيًا ويُطابَق كنص لا كمتغيّر. - `docs/03_routing_and_radix_trie.md:32`

3. **المسارات الشاملة ثالثاً (Wildcard / Catch-All)**: مثل `/static/*filepath` - `docs/03_routing_and_radix_trie.md:35`

### 3. مطابقة أساليب HTTP عبر الـ Bitmask (Single-Instruction Method Matching) - `docs/03_routing_and_radix_trie.md:39`

**الميزة:** - `docs/03_routing_and_radix_trie.md:69`

- فحص ما إذا كان المسار يدعم الأسلوب المطلوب يتم بتعليمة معالج واحدة (Single CPU Cycle)، وهو جسم
  `RouteNode::supports_method` كما هو في `framework/router/src/node.rs:42-44`
  (الحقل على العقدة اسمه `allowed_methods`، لا `allowed_methods_mask`): - `docs/03_routing_and_radix_trie.md:70`

- إرجاع خطأ `405 Method Not Allowed` فوراً مع قائمة الأساليب المسموحة بدقة
  (`MatchResult::MethodNotAllowed { allowed_bitmask }` في `framework/router/src/trie.rs:24-26`،
  و`RadixRouter::bitmask_to_allow_header` عند `trie.rs:64` تبني ترويسة `Allow` من نفس القناع). - `docs/03_routing_and_radix_trie.md:76`

### 4. تقليل الـ Allocations باستخدام `SmallVec` - `docs/03_routing_and_radix_trie.md:82`

عند استقبال مسار مثل `/api/v1/users/42`، يتم تقسيم المسار باستخدام: - `docs/03_routing_and_radix_trie.md:84`

- **0 Heap Allocations:** للمسارات التي تحتوي على أقل من 8 مقاطع (أكثر من 99.9% من مسارات الويب الحقيقية)، يتم حجز السلاسل بالكامل على الـ CPU Stack وتفادي الـ Heap Allocator تماماً. - `docs/03_routing_and_radix_trie.md:88`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 03. محرك التوجيه وخوارزمية الـ Radix Trie (Routing Engine) | 1 | 1 |
| 1. شجرة التوجيه الراديكسية (Radix Trie Architecture) | 7 | 1 |
| 2. أسبقية مطابقة المسارات الحتمية (Deterministic Route Precedence) | 27 | 6 |
| 3. مطابقة أساليب HTTP عبر الـ Bitmask (Single-Instruction Method Matching) | 39 | 7 |
| 4. تقليل الـ Allocations باستخدام `SmallVec` | 82 | 2 |

per-file cap: 577 quoted decision lines

