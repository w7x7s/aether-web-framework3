# Aether Web Framework — Developer & Architectural Documentation

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/README.md`
- role: docs / kind: markdown / status: live
- size: 3.0 KiB, 33 line(s), sha256 `dec790a687a3`
- modified: 2026-11-06

## Gist (first paragraph, verbatim)

- مرحباً بك في التوثيق الهندسي الشامل لإطار عمل **Aether** المكتوب بلغة Rust. تم تصميم Aether ليكون إطار عمل فائق السرعة، خالي من الـ Allocations غير الضرورية (Near Zero-Copy)، ومتوافقاً بشكل صارم مع معايير الأمان وشبكات الويب الحديثة (RFC 9112). - `docs/README.md:3`

## Headings

- # Aether Web Framework — Developer & Architectural Documentation
- ## فهرس المحتويات (Table of Contents)
- ## المعايير الأساسية لفريق التطوير (Core Engineering Principles)

## Decision coverage (verbatim)

### Aether Web Framework — Developer & Architectural Documentation - `docs/README.md:1`

مرحباً بك في التوثيق الهندسي الشامل لإطار عمل **Aether** المكتوب بلغة Rust.
تم تصميم Aether ليكون إطار عمل فائق السرعة، خالي من الـ Allocations غير الضرورية (Near Zero-Copy)، ومتوافقاً بشكل صارم مع معايير الأمان وشبكات الويب الحديثة (RFC 9112). - `docs/README.md:3`

### فهرس المحتويات (Table of Contents) - `docs/README.md:8`

1. [📑 الدليل الشامل والمواصفات الكاملة لكافة الوظائف (بالعربية)](./00_framework_specification_ar.md) - `docs/README.md:10`

2. [📑 Complete Comprehensive Framework Specification (English)](./00_framework_specification_en.md) - `docs/README.md:11`

3. [نظرة عامة على المعمارية (Architecture Overview)](./01_architecture_and_lifecycle.md) - `docs/README.md:12`

4. [معالجة شبكة TCP والتأطير (TCP Framing & Connection Buffering)](./02_tcp_framing_and_buffering.md) - `docs/README.md:13`

5. [محرك التوجيه وخوارزمية الـ Radix Trie (Routing Engine)](./03_routing_and_radix_trie.md) - `docs/README.md:14`

6. [معالجة الترويسات وحماية الـ Request Smuggling (RFC 9112 Security)](./04_security_and_rfc9112.md) - `docs/README.md:15`

7. [السياق وتفادي الـ Allocations (RequestContext & Memory Management)](./05_request_context_and_memory.md) - `docs/README.md:16`

8. [البرمجيات الوسيطة والأداء (Middleware & Hot-Path Optimization)](./06_middleware_and_performance.md) - `docs/README.md:17`

9. [الحدود، المهلات، والأمان ضد هجمات الـ DoS (Limits & Slowloris Mitigation)](./07_limits_and_dos_mitigation.md) - `docs/README.md:18`

10. [دليل البدء السريع وأمثلة الاستخدام (Getting Started & Examples)](./08_getting_started_and_examples.md) - `docs/README.md:19`

11. [المرجع الشامل لدوال وكائنات Aether باللغة العربية (API Reference)](./09_api_reference.md) - `docs/README.md:20`

12. [تقرير التحول الهندسي ودراسة القدرات التنافسية (بالعربية)](./10_competitive_engineering_report_ar.md) - `docs/README.md:21`

13. [Comprehensive Engineering Transformation & Capability Report (English)](./10_competitive_engineering_report_en.md) - `docs/README.md:22`

14. [دليل الترقية 0.1 → 0.2 (Migration Guide)](./11_migration_0_1_to_0_2.md) - `docs/README.md:23`

### المعايير الأساسية لفريق التطوير (Core Engineering Principles) - `docs/README.md:27`

$$\text{Correctness} \longrightarrow \text{Security} \longrightarrow \text{Predictability} \longrightarrow \text{Measured Performance} \longrightarrow \text{Maintainability}$$ - `docs/README.md:29`

- **Zero Global Contention:** لا نستخدم أي أقفال عامة (`Mutex` أو قفل `stdout` عبر `println!`) في الـ Hot Path. - `docs/README.md:31`

- **Strict RFC Conformance:** رفض أي طلب يخالف معايير بروتوكول HTTP أو يحتوي على علامات تلاعب (Request Smuggling / Path Traversal). - `docs/README.md:32`

- **Stack-First Allocations:** تفضيل التخصيص على الـ Stack عبر `SmallVec` بدلاً من الـ Heap كلما أمكن. - `docs/README.md:33`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Web Framework — Developer & Architectural Documentation | 1 | 2 |
| فهرس المحتويات (Table of Contents) | 8 | 14 |
| المعايير الأساسية لفريق التطوير (Core Engineering Principles) | 27 | 4 |

per-file cap: 577 quoted decision lines

