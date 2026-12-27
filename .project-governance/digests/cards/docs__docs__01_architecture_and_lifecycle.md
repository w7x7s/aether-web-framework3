# 01. نظرة عامة على المعمارية ودورة حياة الطلب (Architecture & Request Lifecycle)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/01_architecture_and_lifecycle.md`
- role: docs / kind: markdown / status: live
- size: 5.3 KiB, 59 line(s), sha256 `cbf969494a82`
- modified: 2026-11-06

## Gist (first paragraph, verbatim)

- تم بناء Aether بنظام طبقات معيارية تفصل بين عمليات القراءة من الشبكة، والتحليل (Parsing)، والتوجيه (Routing)، والتنفيذ (Handler Execution). - `docs/01_architecture_and_lifecycle.md:3`

## Headings

- # 01. نظرة عامة على المعمارية ودورة حياة الطلب (Architecture & Request Lifecycle)
- ## 1. مخطط تدفق دورة حياة الطلب (Request Lifecycle Flow)
- ## 2. الصناديق البرمجية الأساسية (Crates Hierarchy)

## Decision coverage (verbatim)

### 01. نظرة عامة على المعمارية ودورة حياة الطلب (Architecture & Request Lifecycle) - `docs/01_architecture_and_lifecycle.md:1`

تم بناء Aether بنظام طبقات معيارية تفصل بين عمليات القراءة من الشبكة، والتحليل (Parsing)، والتوجيه (Routing)، والتنفيذ (Handler Execution). - `docs/01_architecture_and_lifecycle.md:3`

### 2. الصناديق البرمجية الأساسية (Crates Hierarchy) - `docs/01_architecture_and_lifecycle.md:48`

- **`aether`**: الواجهة الموحدة والخادم الذي يدمج جميع المكونات ويشغل الـ Event Loop مع Tokio. - `docs/01_architecture_and_lifecycle.md:50`

- **`aether-core`**: محرك الذاكرة `RequestArena` ومحرك التشخيص `Diagnostic` وأنواع `AetherError`. - `docs/01_architecture_and_lifecycle.md:51`

- **`aether-http`**: تراكيب البيانات ونماذج HTTP (الترويسات، محلل HTTP/1.1، حدود الأمان `ServerLimits`، والردود) — لا يحتوي على أي كود HTTP/2، فالترميز يتولاه `h2` والجسر في `aether/src/http2.rs`. - `docs/01_architecture_and_lifecycle.md:52`

- **`aether-router`**: محرك التوجيه الراديكسي (Radix Trie) مع دعم المعلمات الديناميكية وفحص الأفعال بـ Bitmask. - `docs/01_architecture_and_lifecycle.md:53`

- **`aether-runtime`**: نموذج قديم (legacy prototype) لحلقة اتصال بايتية — لا يستخدمه مسار الخدمة
  الحقيقي في `AetherApp`، ولا تعتمد عليه `aether` منذ المسار 111؛ يبقى عضو workspace لاختباراته
  الأربعة فقط. - `docs/01_architecture_and_lifecycle.md:54`

- **`aether-middleware`**: معالجات الأمان وCORS وتسجيل الطلبات الموجه للأداء الفائق. - `docs/01_architecture_and_lifecycle.md:57`

- **`aether-security`، `aether-websocket`، `aether-openapi`، `aether-scheduler`**: التشفير والتحقق من JWT، محلل إطارات WebSocket (RFC 6455)، مولد OpenAPI v3.1 المشتق من جدول المسارات، والجدولة التكيفية — أربعتها موصولة بواجهة `aether`. - `docs/01_architecture_and_lifecycle.md:58`

- **`aether-validation`، `aether-dependency`**: حزمتان داخل الـ workspace لا تعتمد عليهما `aether` بعد المسار 111: الأولى فحص ASCII والبريد بقناع `u64` (كلمة-بكلمة، لا تعليمات متجهية)، والثانية حاوية حقن التبعيات (DAG). - `docs/01_architecture_and_lifecycle.md:59`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 01. نظرة عامة على المعمارية ودورة حياة الطلب (Architecture & Request Lifecycle) | 1 | 1 |
| 1. مخطط تدفق دورة حياة الطلب (Request Lifecycle Flow) | 7 | 0 |
| 2. الصناديق البرمجية الأساسية (Crates Hierarchy) | 48 | 10 |

per-file cap: 577 quoted decision lines

