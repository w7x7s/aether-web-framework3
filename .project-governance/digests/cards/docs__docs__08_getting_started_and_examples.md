# 08. دليل البدء السريع وأمثلة الاستخدام (Getting Started & Examples)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/08_getting_started_and_examples.md`
- role: docs / kind: markdown / status: live
- size: 4.9 KiB, 135 line(s), sha256 `c436d6a8e2ca`
- modified: 2026-11-06

## Gist (first paragraph, verbatim)

- يوضح هذا الدليل كيفية إنشاء وتوسيع تطبيق باستخدام إطار عمل Aether، مع أمثلة للتعامل مع الـ JSON، المسارات الديناميكية، الـ State المشتركة، وحماية الـ Endpoints. - `docs/08_getting_started_and_examples.md:3`

## Headings

- # 08. دليل البدء السريع وأمثلة الاستخدام (Getting Started & Examples)
- ## 1. تطبيق بسيط (Hello World & JSON API)
- ## 2. إدارة الحالة المشتركة (Shared State)
- ## 3. تخصيص حدود الأمان والـ Timeouts

## Decision coverage (verbatim)

### 08. دليل البدء السريع وأمثلة الاستخدام (Getting Started & Examples) - `docs/08_getting_started_and_examples.md:1`

يوضح هذا الدليل كيفية إنشاء وتوسيع تطبيق باستخدام إطار عمل Aether، مع أمثلة للتعامل مع الـ JSON، المسارات الديناميكية، الـ State المشتركة، وحماية الـ Endpoints. - `docs/08_getting_started_and_examples.md:3`

### 1. تطبيق بسيط (Hello World & JSON API) - `docs/08_getting_started_and_examples.md:7`

`Response::json` لا تُسلسل شيئًا بنفسها ولا تقبل `&serializable`؛ هي تأخذ `Bytes`، و`json_status`
تأخذ أي `Into<Bytes>`. ولا وجود لدالة `.with_json(..)` على الاستجابة — الحالة والـ JSON يُختاران
بدوال البناء نفسها. - `docs/08_getting_started_and_examples.md:66`

### 3. تخصيص حدود الأمان والـ Timeouts - `docs/08_getting_started_and_examples.md:105`

> `AetherConfig` هو الواجهة العامة للحدود: كل حقل فيه يُترجَم إلى `ServerLimits` التي ينفذها
> المحلّل وطبقة HTTP/2. أما `max_connections` و`read_timeout` و`tls_handshake_timeout` فلا تزال
> قيم ثابتة على `ServerLimits::default()` ولا تُضبط من `AetherConfig`. - `docs/08_getting_started_and_examples.md:133`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 08. دليل البدء السريع وأمثلة الاستخدام (Getting Started & Examples) | 1 | 1 |
| 1. تطبيق بسيط (Hello World & JSON API) | 7 | 3 |
| 2. إدارة الحالة المشتركة (Shared State) | 72 | 0 |
| 3. تخصيص حدود الأمان والـ Timeouts | 105 | 3 |

per-file cap: 577 quoted decision lines

