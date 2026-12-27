# Corpus index (derived)

Built 2026-12-21T11:07:43Z from 258 source(s) in 14 declared root(s). 4775 KiB indexed.

Policy: `notes/2026-11-16-summarization-policy.md`. Rebuild: `python -B .project-governance/tools/digest_corpus.py build`. Verify: `python -B .project-governance/tools/digest_corpus.py check`.

## How to read this

- "what is true now" - the `live` table, then the governance rules in `WISDOM.md`.
- "what was measured" - the `dated` table: each row belongs to the tree it ran on.
- "what is still open" - `SECTIONS.md`, which quotes the handoff and decision sections.
- "where did this number come from" - `FACTS.md`, every line with `path:line`.
- "is this copy or the original" - the mirror table proves identity by sha256.

## live (176)

These may be quoted in the present tense.

| source | role | KiB | lines | hook |
|---|---|---|---|---|
| [`docs/00_framework_specification_ar.md`](cards/docs__docs__00_framework_specification_ar.md) | docs | 21.8 | 284 | دليل المواصفات والوظائف الشامل لإطار عمل Aether (بالعربية) |
| [`docs/00_framework_specification_en.md`](cards/docs__docs__00_framework_specification_en.md) | docs | 17.7 | 279 | Aether Web Framework — Complete Framework Specification (English) |
| [`docs/01_architecture_and_lifecycle.md`](cards/docs__docs__01_architecture_and_lifecycle.md) | docs | 5.3 | 59 | 01. نظرة عامة على المعمارية ودورة حياة الطلب (Architecture & Request Lifecycle) |
| [`docs/02_tcp_framing_and_buffering.md`](cards/docs__docs__02_tcp_framing_and_buffering.md) | docs | 5.1 | 101 | 02. معالجة شبكة TCP والتأطير (TCP Framing & Connection Buffering) |
| [`docs/03_routing_and_radix_trie.md`](cards/docs__docs__03_routing_and_radix_trie.md) | docs | 3.9 | 88 | 03. محرك التوجيه وخوارزمية الـ Radix Trie (Routing Engine) |
| [`docs/04_security_and_rfc9112.md`](cards/docs__docs__04_security_and_rfc9112.md) | docs | 16.7 | 192 | 04. معالجة الترويسات وحماية الـ Request Smuggling (RFC 9112 Security) |
| [`docs/05_request_context_and_memory.md`](cards/docs__docs__05_request_context_and_memory.md) | docs | 8.4 | 142 | 05. السياق وتفادي الـ Allocations (RequestContext & Memory Management) |
| [`docs/06_middleware_and_performance.md`](cards/docs__docs__06_middleware_and_performance.md) | docs | 2.8 | 43 | 06. البرمجيات الوسيطة والأداء (Middleware & Hot-Path Optimization) |
| [`docs/07_limits_and_dos_mitigation.md`](cards/docs__docs__07_limits_and_dos_mitigation.md) | docs | 9.2 | 128 | 07. الحدود، المهلات، والأمان ضد هجمات الـ DoS (Limits & Slowloris Mitigation) |
| [`docs/08_getting_started_and_examples.md`](cards/docs__docs__08_getting_started_and_examples.md) | docs | 4.9 | 135 | 08. دليل البدء السريع وأمثلة الاستخدام (Getting Started & Examples) |
| [`docs/09_api_reference.md`](cards/docs__docs__09_api_reference.md) | docs | 44.0 | 629 | 09. المرجع الشامل لدوال وكائنات Aether البرمجية (API Reference) |
| [`docs/11_migration_0_1_to_0_2.md`](cards/docs__docs__11_migration_0_1_to_0_2.md) | docs | 5.5 | 112 | Aether 0.2 — migrating from 0.1 |
| [`docs/README.md`](cards/docs__docs__README.md) | docs | 3.0 | 33 | Aether Web Framework — Developer & Architectural Documentation |
| [`docs/USAGE_GUIDE_AR.md`](cards/docs__docs__USAGE_GUIDE_AR.md) | docs | 22.5 | 663 | دليل الاستخدام الكامل — إطار عمل Aether Web Framework |
| [`framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md`](cards/framework-docs__framework__docs__ACTIX_VS_AETHER_AXIS_STUDY.md) | framework-docs | 10.8 | 58 | Actix Web vs Aether — Axis-by-Axis Study |
| [`framework/docs/ADAPTIVE_TREE_SCHEDULING_DESIGN.md`](cards/framework-docs__framework__docs__ADAPTIVE_TREE_SCHEDULING_DESIGN.md) | framework-docs | 13.4 | 240 | Adaptive Tree Scheduling — Executive Design |
| [`framework/docs/adr/ADR-001-algorithm-strategy.md`](cards/framework-docs__framework__docs__adr__ADR-001-algorithm-strategy.md) | framework-docs | 5.9 | 72 | ADR-001 — Algorithm & data-structure strategy (2026-10-20) |
| [`framework/docs/AETHER_CORE_CAPABILITIES.md`](cards/framework-docs__framework__docs__AETHER_CORE_CAPABILITIES.md) | framework-docs | 16.1 | 116 | AETHER CORE CAPABILITIES SPECIFICATION & ARCHITECTURAL PROTECTION MATRIX |
| [`framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md`](cards/framework-docs__framework__docs__ARCHITECTURAL_CHECK_AXUM_AETHER.md) | framework-docs | 2.5 | 37 | Architectural check: Aether vs Axum (2026-12-19 parity round) |
| [`framework/docs/ARCHITECTURE.md`](cards/framework-docs__framework__docs__ARCHITECTURE.md) | framework-docs | 14.7 | 193 | Aether Architecture & Design Specification |
| [`framework/docs/AXUM_ARCHITECTURAL_ANALYSIS.md`](cards/framework-docs__framework__docs__AXUM_ARCHITECTURAL_ANALYSIS.md) | framework-docs | 2.1 | 15 | 11. Simple improvement candidates (Aether side) |
| [`framework/docs/BENCHMARKS.md`](cards/framework-docs__framework__docs__BENCHMARKS.md) | framework-docs | 27.3 | 388 | Aether Benchmark Methodology & Empirical Verification |
| [`framework/docs/C_CPP_AND_INFRA_COMPARATIVE_STUDY.md`](cards/framework-docs__framework__docs__C_CPP_AND_INFRA_COMPARATIVE_STUDY.md) | framework-docs | 10.7 | 106 | C/C++ Frameworks + Infra Comparative Study (Aether-focused) |
| [`framework/docs/DEPLOYMENT.md`](cards/framework-docs__framework__docs__DEPLOYMENT.md) | framework-docs | 10.9 | 186 | Aether Production Deployment Guide |
| [`framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md`](cards/framework-docs__framework__docs__DROGON_VS_AETHER_AXIS_STUDY.md) | framework-docs | 7.7 | 55 | Drogon (C++) vs Aether — Axis-by-Axis Study |
| [`framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md`](cards/framework-docs__framework__docs__engineering-implementation__BENCHMARK_METHODOLOGY.md) | framework-docs | 5.7 | 126 | Benchmark Methodology (Aether) |
| [`framework/docs/engineering-implementation/BENCHMARKS.md`](cards/framework-docs__framework__docs__engineering-implementation__BENCHMARKS.md) | framework-docs | 4.6 | 114 | Benchmark Baseline (Aether) |
| [`framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md`](cards/framework-docs__framework__docs__engineering-implementation__CROSS-LANGUAGE-EVALUATION.md) | framework-docs | 2.9 | 66 | Cross-Language Evaluation - byte scanning (measured) |
| [`framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md`](cards/framework-docs__framework__docs__engineering-implementation__DESIGN-ws-permessage-deflate.md) | framework-docs | 5.5 | 112 | Design - WebSocket permessage-deflate (RFC 7692) |
| [`framework/docs/engineering-implementation/FN-PROFILE.md`](cards/framework-docs__framework__docs__engineering-implementation__FN-PROFILE.md) | framework-docs | 5.0 | 122 | Per-function timing (fn-profile) |
| [`framework/docs/engineering-implementation/PROGRESS.md`](cards/framework-docs__framework__docs__engineering-implementation__PROGRESS.md) | framework-docs | 75.5 | 1051 | Implementation Progress |
| [`framework/docs/engineering-implementation/README.md`](cards/framework-docs__framework__docs__engineering-implementation__README.md) | framework-docs | 1.1 | 25 | Index |
| [`framework/docs/engineering-research/aether/architecture.md`](cards/framework-docs__framework__docs__engineering-research__aether__architecture.md) | framework-docs | 2.9 | 41 | Aether Architecture (Baseline) |
| [`framework/docs/engineering-research/aether/concurrency-and-scheduling.md`](cards/framework-docs__framework__docs__engineering-research__aether__concurrency-and-scheduling.md) | framework-docs | 1.1 | 22 | Aether Concurrency and Scheduling (Baseline) |
| [`framework/docs/engineering-research/aether/file-inventory.md`](cards/framework-docs__framework__docs__engineering-research__aether__file-inventory.md) | framework-docs | 8.5 | 199 | (no heading) |
| [`framework/docs/engineering-research/aether/memory-management.md`](cards/framework-docs__framework__docs__engineering-research__aether__memory-management.md) | framework-docs | 1.6 | 24 | Aether Memory Management (Baseline) |
| [`framework/docs/engineering-research/aether/middleware.md`](cards/framework-docs__framework__docs__engineering-research__aether__middleware.md) | framework-docs | 1.0 | 15 | Aether Middleware (Baseline) |
| [`framework/docs/engineering-research/aether/networking-and-http.md`](cards/framework-docs__framework__docs__engineering-research__aether__networking-and-http.md) | framework-docs | 1.0 | 21 | Aether Networking and HTTP (Baseline) |
| [`framework/docs/engineering-research/aether/performance-analysis.md`](cards/framework-docs__framework__docs__engineering-research__aether__performance-analysis.md) | framework-docs | 1.3 | 22 | Aether Performance Analysis (Baseline, evidence-limited) |
| [`framework/docs/engineering-research/aether/request-lifecycle.md`](cards/framework-docs__framework__docs__engineering-research__aether__request-lifecycle.md) | framework-docs | 2.2 | 29 | Aether Request Lifecycle (Baseline) |
| [`framework/docs/engineering-research/aether/routing.md`](cards/framework-docs__framework__docs__engineering-research__aether__routing.md) | framework-docs | 1.1 | 20 | Aether Routing (Baseline) |
| [`framework/docs/engineering-research/aether/websocket.md`](cards/framework-docs__framework__docs__engineering-research__aether__websocket.md) | framework-docs | 0.5 | 13 | Aether WebSocket (Baseline) |
| [`framework/docs/engineering-research/benchmarks/benchmark-audit.md`](cards/framework-docs__framework__docs__engineering-research__benchmarks__benchmark-audit.md) | framework-docs | 2.2 | 29 | Scope |
| [`framework/docs/engineering-research/benchmarks/benchmark-proposals.md`](cards/framework-docs__framework__docs__engineering-research__benchmarks__benchmark-proposals.md) | framework-docs | 0.2 | 1 | (no heading) |
| [`framework/docs/engineering-research/benchmarks/benchmark-results.md`](cards/framework-docs__framework__docs__engineering-research__benchmarks__benchmark-results.md) | framework-docs | 0.1 | 1 | (no heading) |
| [`framework/docs/engineering-research/c-libraries/facil-cstl-08x.md`](cards/framework-docs__framework__docs__engineering-research__c-libraries__facil-cstl-08x.md) | framework-docs | 0.1 | 1 | (no heading) |
| [`framework/docs/engineering-research/c-libraries/facil-io-07x.md`](cards/framework-docs__framework__docs__engineering-research__c-libraries__facil-io-07x.md) | framework-docs | 0.1 | 1 | (no heading) |
| [`framework/docs/engineering-research/c-libraries/facil-io.md`](cards/framework-docs__framework__docs__engineering-research__c-libraries__facil-io.md) | framework-docs | 2.4 | 38 | facil.io (source study, no measurements) |
| [`framework/docs/engineering-research/comparisons/architecture.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__architecture.md) | framework-docs | 0.5 | 8 | Architecture Comparison |
| [`framework/docs/engineering-research/comparisons/concurrency-and-scheduling.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__concurrency-and-scheduling.md) | framework-docs | 0.5 | 8 | Concurrency and Scheduling Comparison |
| [`framework/docs/engineering-research/comparisons/developer-experience.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__developer-experience.md) | framework-docs | 0.5 | 8 | Developer Experience Comparison |
| [`framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__hotpath-deep-dive-rust.md) | framework-docs | 3.2 | 42 | Hot-path Deep Dive (Rust reference frameworks) — no measurements |
| [`framework/docs/engineering-research/comparisons/http-and-networking.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__http-and-networking.md) | framework-docs | 0.5 | 8 | HTTP and Networking Comparison |
| [`framework/docs/engineering-research/comparisons/memory-and-allocation.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__memory-and-allocation.md) | framework-docs | 0.5 | 8 | Memory and Allocation Comparison |
| [`framework/docs/engineering-research/comparisons/middleware.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__middleware.md) | framework-docs | 0.5 | 8 | Middleware Comparison |
| [`framework/docs/engineering-research/comparisons/routing.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__routing.md) | framework-docs | 0.5 | 8 | Routing Comparison |
| [`framework/docs/engineering-research/comparisons/websocket.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__websocket.md) | framework-docs | 0.5 | 8 | WebSocket Comparison |
| [`framework/docs/engineering-research/cpp-frameworks/cinatra.md`](cards/framework-docs__framework__docs__engineering-research__cpp-frameworks__cinatra.md) | framework-docs | 3.0 | 46 | Cinatra (source study, no measurements) |
| [`framework/docs/engineering-research/cpp-frameworks/drogon.md`](cards/framework-docs__framework__docs__engineering-research__cpp-frameworks__drogon.md) | framework-docs | 2.9 | 42 | Drogon (source study, no measurements) |
| [`framework/docs/engineering-research/cpp-frameworks/oatpp.md`](cards/framework-docs__framework__docs__engineering-research__cpp-frameworks__oatpp.md) | framework-docs | 1.8 | 25 | Oat++ (source study, no measurements) |
| [`framework/docs/engineering-research/cpp-frameworks/uwebsockets.md`](cards/framework-docs__framework__docs__engineering-research__cpp-frameworks__uwebsockets.md) | framework-docs | 2.9 | 35 | uWebSockets (source study, no measurements) |
| [`framework/docs/engineering-research/EXECUTIVE_SUMMARY.md`](cards/framework-docs__framework__docs__engineering-research__EXECUTIVE_SUMMARY.md) | framework-docs | 2.8 | 43 | Status |
| [`framework/docs/engineering-research/findings/confirmed-issues.md`](cards/framework-docs__framework__docs__engineering-research__findings__confirmed-issues.md) | framework-docs | 1.7 | 33 | Confirmed Issues (source-evidence) |
| [`framework/docs/engineering-research/findings/cross-framework-insights.md`](cards/framework-docs__framework__docs__engineering-research__findings__cross-framework-insights.md) | framework-docs | 1.4 | 16 | Cross-Framework Insights (initial) |
| [`framework/docs/engineering-research/findings/findings-register.md`](cards/framework-docs__framework__docs__engineering-research__findings__findings-register.md) | framework-docs | 15.1 | 87 | Findings Register |
| [`framework/docs/engineering-research/findings/id-namespaces.md`](cards/framework-docs__framework__docs__engineering-research__findings__id-namespaces.md) | framework-docs | 2.4 | 46 | Finding ID namespaces |
| [`framework/docs/engineering-research/findings/potential-issues.md`](cards/framework-docs__framework__docs__engineering-research__findings__potential-issues.md) | framework-docs | 1.1 | 22 | Potential Issues / Hypotheses |
| [`framework/docs/engineering-research/hamza-aether-architecture.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-architecture.md) | framework-docs | 6.0 | 104 | hamza-aether-architecture — Aether Application Architecture |
| [`framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-concurrency-and-scheduling.md) | framework-docs | 4.7 | 91 | hamza-aether-concurrency-and-scheduling — Aether Concurrency and Scheduling |
| [`framework/docs/engineering-research/hamza-aether-memory-management.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-memory-management.md) | framework-docs | 6.4 | 115 | hamza-aether-memory-management — Aether Memory Management |
| [`framework/docs/engineering-research/hamza-aether-middleware.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-middleware.md) | framework-docs | 4.5 | 107 | hamza-aether-middleware — Aether Middleware and Extractors |
| [`framework/docs/engineering-research/hamza-aether-networking-and-http.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-networking-and-http.md) | framework-docs | 5.5 | 122 | hamza-aether-networking-and-http — Aether Networking and HTTP |
| [`framework/docs/engineering-research/hamza-aether-performance-analysis.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-performance-analysis.md) | framework-docs | 3.7 | 79 | hamza-aether-performance-analysis — Aether Performance Analysis |
| [`framework/docs/engineering-research/hamza-aether-request-lifecycle.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-request-lifecycle.md) | framework-docs | 8.1 | 165 | hamza-aether-request-lifecycle — Aether Request Lifecycle |
| [`framework/docs/engineering-research/hamza-aether-routing.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-routing.md) | framework-docs | 4.7 | 94 | hamza-aether-routing — Aether Routing |
| [`framework/docs/engineering-research/hamza-aether-websocket.md`](cards/framework-docs__framework__docs__engineering-research__hamza-aether-websocket.md) | framework-docs | 3.1 | 68 | hamza-aether-websocket — Aether WebSocket |
| [`framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md`](cards/framework-docs__framework__docs__engineering-research__hamza-benchmarks-benchmark-audit.md) | framework-docs | 3.7 | 77 | hamza-benchmarks-benchmark-audit — Benchmark Audit |
| [`framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md`](cards/framework-docs__framework__docs__engineering-research__hamza-benchmarks-benchmark-proposals.md) | framework-docs | 7.6 | 239 | hamza-benchmarks-benchmark-proposals — Benchmark Proposals |
| [`framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md`](cards/framework-docs__framework__docs__engineering-research__hamza-benchmarks-benchmark-results.md) | framework-docs | 2.6 | 59 | hamza-benchmarks-benchmark-results — Benchmark Results |
| [`framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md`](cards/framework-docs__framework__docs__engineering-research__hamza-c-libraries-facil-cstl-08x.md) | framework-docs | 3.1 | 75 | hamza-c-libraries-facil-cstl-08x — facil.io CSTL 0.8.x (C) |
| [`framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md`](cards/framework-docs__framework__docs__engineering-research__hamza-c-libraries-facil-io-07x.md) | framework-docs | 3.0 | 73 | hamza-c-libraries-facil-io-07x — facil.io 0.7.x (C) |
| [`framework/docs/engineering-research/hamza-c-libraries-facil-io.md`](cards/framework-docs__framework__docs__engineering-research__hamza-c-libraries-facil-io.md) | framework-docs | 1.4 | 30 | hamza-c-libraries-facil-io — facil.io (wrapper/documentation repo) |
| [`framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md`](cards/framework-docs__framework__docs__engineering-research__hamza-common-architectures-across-frameworks.md) | framework-docs | 14.4 | 221 | Common Architectures Across Web Frameworks |
| [`framework/docs/engineering-research/hamza-cpp-frameworks-cinatra.md`](cards/framework-docs__framework__docs__engineering-research__hamza-cpp-frameworks-cinatra.md) | framework-docs | 1.5 | 45 | hamza-cpp-frameworks-cinatra — Cinatra (C++) |
| [`framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md`](cards/framework-docs__framework__docs__engineering-research__hamza-cpp-frameworks-drogon.md) | framework-docs | 2.7 | 57 | hamza-cpp-frameworks-drogon — Drogon (C++) |
| [`framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md`](cards/framework-docs__framework__docs__engineering-research__hamza-cpp-frameworks-oatpp.md) | framework-docs | 2.1 | 49 | hamza-cpp-frameworks-oatpp — Oat++ (C++) |
| [`framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md`](cards/framework-docs__framework__docs__engineering-research__hamza-cpp-frameworks-uwebsockets.md) | framework-docs | 2.6 | 61 | hamza-cpp-frameworks-uwebsockets — uWebSockets (C++) |
| [`framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md`](cards/framework-docs__framework__docs__engineering-research__hamza-EXECUTIVE_SUMMARY.md) | framework-docs | 5.1 | 58 | hamza-EXECUTIVE_SUMMARY — Overall Assessment of Aether |
| [`framework/docs/engineering-research/hamza-findings-aether-confirmed.md`](cards/framework-docs__framework__docs__engineering-research__hamza-findings-aether-confirmed.md) | framework-docs | 11.6 | 270 | hamza-findings-aether-confirmed — Aether Confirmed Findings (Source-Verified) |
| [`framework/docs/engineering-research/hamza-findings-confirmed-issues.md`](cards/framework-docs__framework__docs__engineering-research__hamza-findings-confirmed-issues.md) | framework-docs | 22.6 | 527 | hamza-findings-confirmed-issues — Confirmed Issues |
| [`framework/docs/engineering-research/hamza-findings-cross-framework-insights.md`](cards/framework-docs__framework__docs__engineering-research__hamza-findings-cross-framework-insights.md) | framework-docs | 7.1 | 129 | hamza-findings-cross-framework-insights — Cross-Framework Insights |
| [`framework/docs/engineering-research/hamza-findings-findings-register.md`](cards/framework-docs__framework__docs__engineering-research__hamza-findings-findings-register.md) | framework-docs | 4.5 | 65 | hamza-findings-findings-register — Complete Findings Register |
| [`framework/docs/engineering-research/hamza-findings-potential-issues.md`](cards/framework-docs__framework__docs__engineering-research__hamza-findings-potential-issues.md) | framework-docs | 8.8 | 206 | hamza-findings-potential-issues — Potential / Hypothesis Issues |
| [`framework/docs/engineering-research/hamza-findings-strong-confirmed.md`](cards/framework-docs__framework__docs__engineering-research__hamza-findings-strong-confirmed.md) | framework-docs | 10.1 | 214 | hamza-findings-strong-confirmed — Strong Confirmed Findings Only |
| [`framework/docs/engineering-research/hamza-learning-cross-framework.md`](cards/framework-docs__framework__docs__engineering-research__hamza-learning-cross-framework.md) | framework-docs | 15.6 | 230 | hamza-learning-cross-framework — أنماط قابلة للنقل من الأطر المرجعية إلى Aether |
| [`framework/docs/engineering-research/hamza-README.md`](cards/framework-docs__framework__docs__engineering-research__hamza-README.md) | framework-docs | 3.1 | 58 | hamza-README — Aether Engineering Research Mission |
| [`framework/docs/engineering-research/hamza-recommendations-alternative-designs.md`](cards/framework-docs__framework__docs__engineering-research__hamza-recommendations-alternative-designs.md) | framework-docs | 7.8 | 250 | hamza-recommendations-alternative-designs — Alternative Designs |
| [`framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md`](cards/framework-docs__framework__docs__engineering-research__hamza-recommendations-improvement-roadmap.md) | framework-docs | 11.0 | 302 | hamza-recommendations-improvement-roadmap — Improvement Roadmap |
| [`framework/docs/engineering-research/hamza-recommendations-prioritization.md`](cards/framework-docs__framework__docs__engineering-research__hamza-recommendations-prioritization.md) | framework-docs | 5.0 | 102 | hamza-recommendations-prioritization — Prioritization |
| [`framework/docs/engineering-research/hamza-recommendations-validation-strategy.md`](cards/framework-docs__framework__docs__engineering-research__hamza-recommendations-validation-strategy.md) | framework-docs | 10.3 | 330 | hamza-recommendations-validation-strategy — Validation Strategy |
| [`framework/docs/engineering-research/hamza-RESEARCH_INDEX.md`](cards/framework-docs__framework__docs__engineering-research__hamza-RESEARCH_INDEX.md) | framework-docs | 7.1 | 123 | hamza-RESEARCH_INDEX — Central Navigation |
| [`framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md`](cards/framework-docs__framework__docs__engineering-research__hamza-RESEARCH_PROGRESS.md) | framework-docs | 8.5 | 145 | hamza-RESEARCH_PROGRESS — Checkpoint Tracking |
| [`framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md`](cards/framework-docs__framework__docs__engineering-research__hamza-rust-frameworks-actix-web.md) | framework-docs | 4.8 | 104 | hamza-rust-frameworks-actix-web — Actix Web (4.17.0) + actix-http (3.19.0) |
| [`framework/docs/engineering-research/hamza-rust-frameworks-axum.md`](cards/framework-docs__framework__docs__engineering-research__hamza-rust-frameworks-axum.md) | framework-docs | 4.9 | 98 | hamza-rust-frameworks-axum — Axum (0.8.9) + axum-core (0.5.6) |
| [`framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md`](cards/framework-docs__framework__docs__engineering-research__hamza-rust-frameworks-hyper-tokio-tower.md) | framework-docs | 3.3 | 81 | hamza-rust-frameworks-hyper-tokio-tower — Hyper, Tokio, Tower, Bytes |
| [`framework/docs/engineering-research/hamza-rust-frameworks-ntex.md`](cards/framework-docs__framework__docs__engineering-research__hamza-rust-frameworks-ntex.md) | framework-docs | 2.7 | 61 | hamza-rust-frameworks-ntex — ntex |
| [`framework/docs/engineering-research/hamza-rust-frameworks-rocket.md`](cards/framework-docs__framework__docs__engineering-research__hamza-rust-frameworks-rocket.md) | framework-docs | 2.1 | 50 | hamza-rust-frameworks-rocket — Rocket |
| [`framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md`](cards/framework-docs__framework__docs__engineering-research__hamza-rust-frameworks-xitca-web.md) | framework-docs | 3.3 | 74 | hamza-rust-frameworks-xitca-web — Xitca-web |
| [`framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md`](cards/framework-docs__framework__docs__engineering-research__hamza-strategic-redesign-roadmap.md) | framework-docs | 14.6 | 193 | AETHER — Strategic Redesign & Cross-Language Roadmap |
| [`framework/docs/engineering-research/README.md`](cards/framework-docs__framework__docs__engineering-research__README.md) | framework-docs | 2.3 | 50 | Scope |
| [`framework/docs/engineering-research/recommendations/alternative-designs.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__alternative-designs.md) | framework-docs | 0.1 | 1 | (no heading) |
| [`framework/docs/engineering-research/recommendations/design-borrowed-params-gat.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__design-borrowed-params-gat.md) | framework-docs | 2.7 | 63 | Design - borrowed params (Xitca-style GAT extraction) |
| [`framework/docs/engineering-research/recommendations/design-perf-001-http-001.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__design-perf-001-http-001.md) | framework-docs | 1.6 | 34 | Design (No Code): PERF-001 + HTTP-001 |
| [`framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__design-perf-002-003-perf-004-arch-003.md) | framework-docs | 2.4 | 44 | Design (No Code): PERF-002/003, PERF-004, ARCH-003 |
| [`framework/docs/engineering-research/recommendations/improvement-roadmap.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__improvement-roadmap.md) | framework-docs | 0.2 | 1 | (no heading) |
| [`framework/docs/engineering-research/recommendations/master-redesign-plan.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__master-redesign-plan.md) | framework-docs | 6.3 | 106 | Aether Master Redesign Plan (consolidated) |
| [`framework/docs/engineering-research/recommendations/next-implementation-design.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__next-implementation-design.md) | framework-docs | 2.9 | 44 | What we learned (applied already) |
| [`framework/docs/engineering-research/recommendations/prioritization.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__prioritization.md) | framework-docs | 0.1 | 1 | (no heading) |
| [`framework/docs/engineering-research/recommendations/README.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__README.md) | framework-docs | 0.4 | 7 | Recommendations (Design-only) |
| [`framework/docs/engineering-research/recommendations/roadmap.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__roadmap.md) | framework-docs | 2.9 | 36 | Priority 0 (safety/correctness-preserving, low risk) |
| [`framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__strategic-redesign-roadmap.md) | framework-docs | 10.4 | 150 | Mission boundary (current session) |
| [`framework/docs/engineering-research/recommendations/validation-strategy.md`](cards/framework-docs__framework__docs__engineering-research__recommendations__validation-strategy.md) | framework-docs | 0.2 | 1 | (no heading) |
| [`framework/docs/engineering-research/RESEARCH_INDEX.md`](cards/framework-docs__framework__docs__engineering-research__RESEARCH_INDEX.md) | framework-docs | 4.0 | 70 | Core tracking |
| [`framework/docs/engineering-research/RESEARCH_PROGRESS.md`](cards/framework-docs__framework__docs__engineering-research__RESEARCH_PROGRESS.md) | framework-docs | 4.7 | 79 | Mission constraints (active) |
| [`framework/docs/engineering-research/rust-frameworks/actix-web.md`](cards/framework-docs__framework__docs__engineering-research__rust-frameworks__actix-web.md) | framework-docs | 4.3 | 54 | Sources inspected |
| [`framework/docs/engineering-research/rust-frameworks/axum.md`](cards/framework-docs__framework__docs__engineering-research__rust-frameworks__axum.md) | framework-docs | 2.8 | 35 | Sources inspected |
| [`framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md`](cards/framework-docs__framework__docs__engineering-research__rust-frameworks__hyper-tokio-tower.md) | framework-docs | 2.1 | 33 | Scope (no measurements) |
| [`framework/docs/engineering-research/rust-frameworks/ntex.md`](cards/framework-docs__framework__docs__engineering-research__rust-frameworks__ntex.md) | framework-docs | 3.5 | 43 | Sources inspected |
| [`framework/docs/engineering-research/rust-frameworks/rocket.md`](cards/framework-docs__framework__docs__engineering-research__rust-frameworks__rocket.md) | framework-docs | 3.2 | 42 | Sources inspected |
| [`framework/docs/engineering-research/rust-frameworks/xitca-web.md`](cards/framework-docs__framework__docs__engineering-research__rust-frameworks__xitca-web.md) | framework-docs | 2.3 | 33 | Sources inspected |
| [`framework/docs/ERROR_HANDLING_GUIDE_AR.md`](cards/framework-docs__framework__docs__ERROR_HANDLING_GUIDE_AR.md) | framework-docs | 19.9 | 239 | دليل معالجة الأخطاء والتشخيص في إطار عمل Aether ⚡ |
| [`framework/docs/FEATURE_COMPLETENESS_MATRIX.md`](cards/framework-docs__framework__docs__FEATURE_COMPLETENESS_MATRIX.md) | framework-docs | 155.1 | 822 | Aether Feature-Completeness Matrix |
| [`framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md`](cards/framework-docs__framework__docs__FRAMEWORK_COMPARATIVE_STUDY_RUST.md) | framework-docs | 12.2 | 135 | Rust Framework Comparative Study (Aether-focused) |
| [`framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md`](cards/framework-docs__framework__docs__FULL_FRAMEWORK_DOCUMENTATION_AR.md) | framework-docs | 71.3 | 1129 | 📚 التوثيق الشامل والرسمي لإطار عمل Aether Web Framework ⚡ |
| [`framework/docs/GETTING_STARTED_AR.md`](cards/framework-docs__framework__docs__GETTING_STARTED_AR.md) | framework-docs | 26.5 | 511 | الدليل المرجعي والتوثيق الشامل لإطار عمل Aether Web Framework ⚡ |
| [`framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md`](cards/framework-docs__framework__docs__NTEX_VS_AETHER_AXIS_STUDY.md) | framework-docs | 9.6 | 57 | ntex vs Aether — Axis-by-Axis Study |
| [`framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md`](cards/framework-docs__framework__docs__OWNER_AB_MEASUREMENT_RUNBOOK.md) | framework-docs | 5.3 | 107 | Owner A/B measurement runbook (Aether vs Actix Web) |
| [`framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md`](cards/framework-docs__framework__docs__ROCKET_VS_AETHER_AXIS_STUDY.md) | framework-docs | 7.5 | 55 | Rocket vs Aether — Axis-by-Axis Study |
| [`framework/docs/USER_GUIDE_AR.md`](cards/framework-docs__framework__docs__USER_GUIDE_AR.md) | framework-docs | 20.1 | 618 | دليل المستخدم الشامل — إطار عمل Aether للإنتاج التجريبي |
| [`framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md`](cards/framework-docs__framework__docs__XITCA_VS_AETHER_AXIS_STUDY.md) | framework-docs | 8.8 | 57 | Xitca-web vs Aether — Axis-by-Axis Study |
| [`framework/README.md`](cards/framework-readme__framework__README.md) | framework-readme | 40.5 | 684 | Aether Web Framework |
| [`AGENTS.md`](cards/repo-root__AGENTS.md) | repo-root | 1.9 | 24 | Project Governance Rules (AGENTS) |
| [`README.md`](cards/repo-root__README.md) | repo-root | 4.0 | 73 | Aether Web Framework |
| [`.project-governance/CHECKLISTS.md`](cards/governance__.project-governance__CHECKLISTS.md) | governance | 1.4 | 27 | Gates / Checklists (short) |
| [`.project-governance/OWNER_PROFILE.md`](cards/governance__.project-governance__OWNER_PROFILE.md) | governance | 0.9 | 20 | Owner Profile (decision/style memory) |
| [`.project-governance/OWNER_VISION.md`](cards/governance__.project-governance__OWNER_VISION.md) | governance | 16.9 | 271 | Aether — Deep Engineering Learning, Innovation, and Competitive Development |
| [`.project-governance/PROJECT_MAP.md`](cards/governance__.project-governance__PROJECT_MAP.md) | governance | 26.5 | 190 | PROJECT MAP - Current Repository Evidence Map |
| [`.project-governance/SYSTEM_PROMPT.md`](cards/governance__.project-governance__SYSTEM_PROMPT.md) | governance | 16.6 | 124 | Generic Project Governance Agent |
| [`.project-governance/TASK_SPLIT.md`](cards/governance__.project-governance__TASK_SPLIT.md) | governance | 1.1 | 17 | Task split defaults (owner-editable) |
| [`.project-governance/TRACK_INDEX.md`](cards/governance__.project-governance__TRACK_INDEX.md) | governance | 62.7 | 194 | Track index |
| [`.project-governance/WISDOM.md`](cards/governance__.project-governance__WISDOM.md) | governance | 12.6 | 132 | Project wisdom (derived) |
| [`.project-governance/WORKING_CONTEXT.md`](cards/governance__.project-governance__WORKING_CONTEXT.md) | governance | 39.5 | 304 | Current goal and status |
| [`.project-governance/notes/2026-10-20-chat-paste.md`](cards/governance-notes__.project-governance__notes__2026-10-20-chat-paste.md) | governance-notes | 31.8 | 435 | Chat transcript accidentally pasted into OWNER_VISION.md |
| [`.project-governance/notes/2026-10-21-improvement-register.md`](cards/governance-notes__.project-governance__notes__2026-10-21-improvement-register.md) | governance-notes | 1237.6 | 11856 | Improvement register — 2026-10-21 (pre-commit audit, Gates 4–6) |
| [`.project-governance/notes/2026-10-26-remediation-roadmap.md`](cards/governance-notes__.project-governance__notes__2026-10-26-remediation-roadmap.md) | governance-notes | 141.8 | 718 | Remediation & improvement roadmap — drafted 2026-10-26 |
| [`.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md`](cards/governance-notes__.project-governance__notes__2026-10-29-track-100-streaming-request-body-design.md) | governance-notes | 4.6 | 69 | Track 100 design note — a request body the handler reads while it arrives |
| [`.project-governance/notes/2026-10-29-track-98-threat-note.md`](cards/governance-notes__.project-governance__notes__2026-10-29-track-98-threat-note.md) | governance-notes | 9.1 | 139 | Track 98 threat note — CSRF, bearer authentication, and forwarded client identity |
| [`.project-governance/notes/2026-11-05-native-code-boundary-policy.md`](cards/governance-notes__.project-governance__notes__2026-11-05-native-code-boundary-policy.md) | governance-notes | 3.1 | 54 | Native code (C / C++) at a measured boundary - owner directive 2026-11-05 |
| [`.project-governance/notes/2026-11-05-principal-directive-ranked-audit.md`](cards/governance-notes__.project-governance__notes__2026-11-05-principal-directive-ranked-audit.md) | governance-notes | 9.8 | 153 | Principal directive record and ranked problem audit — 2026-11-05 |
| [`.project-governance/notes/2026-11-14-cpu-sampling-protocol.md`](cards/governance-notes__.project-governance__notes__2026-11-14-cpu-sampling-protocol.md) | governance-notes | 7.6 | 127 | CPU-sampling protocol for the Aether/Actix gap |
| [`.project-governance/notes/2026-11-16-summarization-policy.md`](cards/governance-notes__.project-governance__notes__2026-11-16-summarization-policy.md) | governance-notes | 13.0 | 186 | Summarization policy (delivered 2026-11-16) |
| [`.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md`](cards/governance-notes__.project-governance__notes__2026-11-22-prob0037-0038-owner-measurement-runbook.md) | governance-notes | 7.2 | 133 | PROB-0037 / PROB-0038 owner-measurement runbook (prepared 2026-11-22) |
| [`.project-governance/notes/2026-12-05-release-candidate-summary.md`](cards/governance-notes__.project-governance__notes__2026-12-05-release-candidate-summary.md) | governance-notes | 24.1 | 427 | Release-candidate summary — 2026-12-05 (smart summary, RC preparation day) |
| [`.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md`](cards/governance-notes__.project-governance__notes__2026-12-18-thread-per-core-experiment-design.md) | governance-notes | 3.2 | 77 | Thread-per-core experiment design (Aether serve path) |
| [`.project-governance/notes/2026-12-19-engineering-status.md`](cards/governance-notes__.project-governance__notes__2026-12-19-engineering-status.md) | governance-notes | 11.0 | 160 | Engineering status — 2026-12-19 (Windows / MSVC only) |
| [`.project-governance/notes/README.md`](cards/governance-notes__.project-governance__notes__README.md) | governance-notes | 0.5 | 7 | Notes (AI knowledge store) |
| [`.project-governance/notes/skills-recurring.md`](cards/governance-notes__.project-governance__notes__skills-recurring.md) | governance-notes | 0.5 | 13 | Skills / Recurring Problems (project memory) |
| [`.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md`](cards/agent-team__.project-governance__agent-team__consults__20261116-184723-ec8dc1__decision.md) | agent-team | 3.4 | 28 | Decision: 20261116-184723-ec8dc1 |
| [`.project-governance/agent-team/consults/20261116-184723-ec8dc1/opinions/architect.md`](cards/agent-team__.project-governance__agent-team__consults__20261116-184723-ec8dc1__opinions__architect.md) | agent-team | 7.9 | 29 | Opinion: architect |
| [`.project-governance/agent-team/consults/20261116-184723-ec8dc1/opinions/critic.md`](cards/agent-team__.project-governance__agent-team__consults__20261116-184723-ec8dc1__opinions__critic.md) | agent-team | 5.2 | 15 | Opinion: critic |
| [`.project-governance/agent-team/consults/20261116-184723-ec8dc1/opinions/pragmatist.md`](cards/agent-team__.project-governance__agent-team__consults__20261116-184723-ec8dc1__opinions__pragmatist.md) | agent-team | 7.2 | 23 | Opinion: pragmatist |
| [`.project-governance/agent-team/consults/20261116-184723-ec8dc1/question.md`](cards/agent-team__.project-governance__agent-team__consults__20261116-184723-ec8dc1__question.md) | agent-team | 1.5 | 3 | Question |
| [`.project-governance/agent-team/consults/20261116-184723-ec8dc1/synthesis.md`](cards/agent-team__.project-governance__agent-team__consults__20261116-184723-ec8dc1__synthesis.md) | agent-team | 8.1 | 22 | (no heading) |
| [`.project-governance/agent-team/HANDOFF.md`](cards/agent-team__.project-governance__agent-team__HANDOFF.md) | agent-team | 14.4 | 174 | Team handoff |
| [`.project-governance/agent-team/README.md`](cards/agent-team__.project-governance__agent-team__README.md) | agent-team | 11.6 | 195 | Agent team |
| [`.project-governance/agent-team/jobs/digest.md`](cards/agent-team-digest__.project-governance__agent-team__jobs__digest.md) | agent-team-digest | 3.9 | 30 | Job digest |

## dated (47)

Each of these states what was true for its own tree; cite the date with the number.

| source | role | KiB | lines | hook |
|---|---|---|---|---|
| [`docs/10_competitive_engineering_report_ar.md`](cards/docs__docs__10_competitive_engineering_report_ar.md) | docs | 4.2 | 45 | 10. التقرير الهندسي الشامل لعملية التحول وحماية النواة (Engineering Transformation Report) |
| [`docs/10_competitive_engineering_report_en.md`](cards/docs__docs__10_competitive_engineering_report_en.md) | docs | 2.9 | 45 | 10. Comprehensive Engineering Transformation Report |
| [`framework/docs/ACTIX_FAIR_COMPARISON.md`](cards/framework-docs__framework__docs__ACTIX_FAIR_COMPARISON.md) | framework-docs | 14.2 | 113 | Aether vs Actix Web — fair-comparison re-benchmark and robustness audit (2026-10-18) |
| [`framework/docs/BASELINE_MEASUREMENTS.md`](cards/framework-docs__framework__docs__BASELINE_MEASUREMENTS.md) | framework-docs | 18.2 | 342 | Aether Baseline Measurements |
| [`framework/docs/CONSOLIDATED_FINAL_REPORT.md`](cards/framework-docs__framework__docs__CONSOLIDATED_FINAL_REPORT.md) | framework-docs | 10.3 | 177 | Aether Web Framework - Consolidated Final Report |
| [`framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md`](cards/framework-docs__framework__docs__engineering-research__comparisons__cross-framework-axis-comparison.md) | framework-docs | 3.4 | 49 | 1) Dispatch / handler model |
| [`framework/docs/engineering-research/hamza-comparison-gaps.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparison-gaps.md) | framework-docs | 16.0 | 323 | hamza-comparison-gaps — نقاط القوة في الأطر الأخرى مقابل نقاط الضعف في Aether |
| [`framework/docs/engineering-research/hamza-comparisons-architecture.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-architecture.md) | framework-docs | 4.2 | 66 | hamza-comparisons-architecture — Architecture Comparison |
| [`framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-concurrency-and-scheduling.md) | framework-docs | 3.5 | 64 | hamza-comparisons-concurrency-and-scheduling — Concurrency and Scheduling Comparison |
| [`framework/docs/engineering-research/hamza-comparisons-developer-experience.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-developer-experience.md) | framework-docs | 3.0 | 65 | hamza-comparisons-developer-experience — Developer Experience Comparison |
| [`framework/docs/engineering-research/hamza-comparisons-http-and-networking.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-http-and-networking.md) | framework-docs | 3.9 | 73 | hamza-comparisons-http-and-networking — HTTP and Networking Comparison |
| [`framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-memory-and-allocation.md) | framework-docs | 3.5 | 58 | hamza-comparisons-memory-and-allocation — Memory and Allocation Comparison |
| [`framework/docs/engineering-research/hamza-comparisons-middleware.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-middleware.md) | framework-docs | 2.9 | 55 | hamza-comparisons-middleware — Middleware Comparison |
| [`framework/docs/engineering-research/hamza-comparisons-routing.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-routing.md) | framework-docs | 2.4 | 56 | hamza-comparisons-routing — Routing Comparison |
| [`framework/docs/engineering-research/hamza-comparisons-websocket.md`](cards/framework-docs__framework__docs__engineering-research__hamza-comparisons-websocket.md) | framework-docs | 2.1 | 44 | hamza-comparisons-websocket — WebSocket Comparison |
| [`framework/docs/FINAL_REPORT.md`](cards/framework-docs__framework__docs__FINAL_REPORT.md) | framework-docs | 17.7 | 508 | Aether Web Framework - Production Readiness Final Report |
| [`framework/docs/perf-baseline/BASELINE-2026-10-19.md`](cards/framework-docs__framework__docs__perf-baseline__BASELINE-2026-10-19.md) | framework-docs | 17.6 | 119 | Performance Baseline — 2026-10-19 (pre-optimization) |
| [`framework/docs/perf-baseline/BASELINE-2026-10-20-SCHED-ROTATION.md`](cards/framework-docs__framework__docs__perf-baseline__BASELINE-2026-10-20-SCHED-ROTATION.md) | framework-docs | 9.4 | 172 | BASELINE 2026-10-20 — scheduler rotation index fix (`tree.active` → `tree.divisible`) |
| [`framework/docs/perf-baseline/bench-accurate-2026-10-19-session5-healthy.txt`](cards/framework-docs__framework__docs__perf-baseline__bench-accurate-2026-10-19-session5-healthy.md) | framework-docs | 1.7 | 22 | (no heading) |
| [`framework/docs/perf-baseline/bench-accurate-2026-10-19.txt`](cards/framework-docs__framework__docs__perf-baseline__bench-accurate-2026-10-19.md) | framework-docs | 1.7 | 23 | (no heading) |
| [`framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt`](cards/framework-docs__framework__docs__perf-baseline__bench-after-datecache-2026-10-19-session2-noisystate.md) | framework-docs | 1.7 | 22 | (no heading) |
| [`framework/docs/perf-baseline/bench-stageA-2026-10-19-session3.txt`](cards/framework-docs__framework__docs__perf-baseline__bench-stageA-2026-10-19-session3.md) | framework-docs | 1.7 | 22 | (no heading) |
| [`framework/docs/perf-baseline/code-hashes-2026-10-19.txt`](cards/framework-docs__framework__docs__perf-baseline__code-hashes-2026-10-19.md) | framework-docs | 1.8 | 23 | sha256 of the five files the 2026-10-19 baseline expected to change. No command line was |
| [`framework/docs/perf-baseline/code-hashes-2026-10-20.txt`](cards/framework-docs__framework__docs__perf-baseline__code-hashes-2026-10-20.md) | framework-docs | 0.6 | 11 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/after_ladder.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__after_ladder.md) | framework-docs | 2.9 | 48 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/after_ladder_256x8.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__after_ladder_256x8.md) | framework-docs | 1.2 | 20 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/after_ladder_tight.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__after_ladder_tight.md) | framework-docs | 1.9 | 32 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/after_pump_cost.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__after_pump_cost.md) | framework-docs | 1.1 | 30 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/after_trace.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__after_trace.md) | framework-docs | 40.7 | 1051 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/before_pump_cost.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__before_pump_cost.md) | framework-docs | 1.1 | 30 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/before_trace.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__before_trace.md) | framework-docs | 40.4 | 1043 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/run1.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__run1.md) | framework-docs | 4.4 | 52 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/run2_controls.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__run2_controls.md) | framework-docs | 3.2 | 28 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/run3_sites.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__run3_sites.md) | framework-docs | 4.0 | 42 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/run4_pacer_control.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__run4_pacer_control.md) | framework-docs | 5.4 | 52 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/run5_paced_fixed.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__run5_paced_fixed.md) | framework-docs | 5.9 | 56 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/run6_repeats.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__run6_repeats.md) | framework-docs | 1.9 | 18 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/suite-2026-10-20-precommit.txt`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__suite-2026-10-20-precommit.md) | framework-docs | 28.7 | 607 | (no heading) |
| [`framework/docs/perf-baseline/lock-split-2026-10-20/SUMMARY.md`](cards/framework-docs__framework__docs__perf-baseline__lock-split-2026-10-20__SUMMARY.md) | framework-docs | 6.8 | 100 | Engine Mutex: WAIT vs HOLD, measured separately (2026-10-20) |
| [`framework/docs/perf-baseline/sweep-concurrency-2026-10-19-session3.txt`](cards/framework-docs__framework__docs__perf-baseline__sweep-concurrency-2026-10-19-session3.md) | framework-docs | 0.6 | 9 | (no heading) |
| [`framework/docs/perf-baseline/sweep-concurrency-refined-2026-10-19-session4.txt`](cards/framework-docs__framework__docs__perf-baseline__sweep-concurrency-refined-2026-10-19-session4.md) | framework-docs | 1.2 | 17 | (no heading) |
| [`framework/docs/perf-baseline/wire-diff-2026-10-19-session5.txt`](cards/framework-docs__framework__docs__perf-baseline__wire-diff-2026-10-19-session5.md) | framework-docs | 3.4 | 47 | capture at 2026-10-19 03:25:45 local, idle machine, both Release |
| [`framework/docs/PRODUCTION_READINESS_REPORT.md`](cards/framework-docs__framework__docs__PRODUCTION_READINESS_REPORT.md) | framework-docs | 190.4 | 1958 | Aether Production-Readiness Report |
| [`framework/docs/SCHEDULING_COMPARISON.md`](cards/framework-docs__framework__docs__SCHEDULING_COMPARISON.md) | framework-docs | 37.7 | 520 | Scheduling Policy Comparison — Measured Results |
| [`.project-governance/notes/2026-11-13-doc-language-report.md`](cards/governance-notes__.project-governance__notes__2026-11-13-doc-language-report.md) | governance-notes | 7.4 | 104 | 2026-11-13 — Documentation language pass (Arabic and English prose) |
| [`.project-governance/notes/2026-11-16-census-and-retention.md`](cards/governance-notes__.project-governance__notes__2026-11-16-census-and-retention.md) | governance-notes | 3.4 | 47 | Census and retention, 2026-11-16: the nine-gate ladder on the uncommitted tree, and what was deleted |
| [`.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md`](cards/governance-notes__.project-governance__notes__2026-11-22-prob0012-linux-verification-checklist.md) | governance-notes | 3.3 | 72 | PROB-0012 Linux verification checklist (prepared 2026-11-22) |

## external (32)

Scratch evidence under `C:/tmp`. Purgeable; a missing file is a warning, not a lost record.

| source | role | KiB | lines | hook |
|---|---|---|---|---|
| [`C:/tmp/profgen/_fz_v2_backup.md`](cards/external-profgen__C-tmp__profgen___fz_v2_backup.md) | external-profgen | 16.9 | 283 | Pre-run freeze record — noise-control block (revision 2) |
| [`C:/tmp/profgen/_h.txt`](cards/external-profgen__C-tmp__profgen___h.md) | external-profgen | 0.0 | 2 | (no heading) |
| [`C:/tmp/profgen/_review_raw.txt`](cards/external-profgen__C-tmp__profgen___review_raw.md) | external-profgen | 14.3 | 55 | (no heading) |
| [`C:/tmp/profgen/_wtest.txt`](cards/external-profgen__C-tmp__profgen___wtest.md) | external-profgen | 0.0 | 1 | (no heading) |
| [`C:/tmp/profgen/count.txt`](cards/external-profgen__C-tmp__profgen__count.md) | external-profgen | 0.0 | 1 | (no heading) |
| [`C:/tmp/profgen/design_noise_control.md`](cards/external-profgen__C-tmp__profgen__design_noise_control.md) | external-profgen | 22.6 | 368 | Next phase - a paired per-round noise control (design; nothing run yet) |
| [`C:/tmp/profgen/design_pair_round.md`](cards/external-profgen__C-tmp__profgen__design_pair_round.md) | external-profgen | 19.5 | 304 | Paired Aether/Actix round — design (awaiting owner approval; nothing run yet) |
| [`C:/tmp/profgen/expect.txt`](cards/external-profgen__C-tmp__profgen__expect.md) | external-profgen | 0.0 | 1 | (no heading) |
| [`C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md`](cards/external-profgen__C-tmp__profgen__FREEZE_PRERUN_2026-11-15.md) | external-profgen | 21.2 | 330 | Pre-run freeze record — noise-control block (revision 3) |
| [`C:/tmp/profgen/MANIFEST.txt`](cards/external-profgen__C-tmp__profgen__MANIFEST.md) | external-profgen | 16.2 | 262 | profgen evidence manifest |
| [`C:/tmp/profgen/PAIR_MANIFEST.txt`](cards/external-profgen__C-tmp__profgen__PAIR_MANIFEST.md) | external-profgen | 27.4 | 344 | round: paired Aether/Actix block (design_pair_round.md, owner conditions section 11) |
| [`C:/tmp/profgen/report_final.txt`](cards/external-profgen__C-tmp__profgen__report_final.md) | external-profgen | 10.6 | 180 | (no heading) |
| [`C:/tmp/profgen/report_final_part1.txt`](cards/external-profgen__C-tmp__profgen__report_final_part1.md) | external-profgen | 1.6 | 29 | (no heading) |
| [`C:/tmp/profgen/review_2026-11-15_design_and_provenance.md`](cards/external-profgen__C-tmp__profgen__review_2026-11-15_design_and_provenance.md) | external-profgen | 26.1 | 224 | Independent review record: unit-cost provenance and the next-phase noise-control design |
| [`C:/tmp/profgen/review_2026-11-15_tools_prerun.md`](cards/external-profgen__C-tmp__profgen__review_2026-11-15_tools_prerun.md) | external-profgen | 31.6 | 445 | Fourth review of the noise-control tools — record and disposition |
| [`C:/tmp/profgen/causal/design_causal_364.md`](cards/external-profgen-causal__C-tmp__profgen__causal__design_causal_364.md) | external-profgen-causal | 30.9 | 502 | Causal phase #364 - pre-registration (DRAFT, not frozen) |
| [`C:/tmp/profgen/causal/design_causal_364_v2.md`](cards/external-profgen-causal__C-tmp__profgen__causal__design_causal_364_v2.md) | external-profgen-causal | 64.2 | 1007 | Causal phase #364 - pre-registration v2 (DRAFT for owner review, NOT frozen) |
| [`C:/tmp/profgen/causal/design_causal_364_v3.md`](cards/external-profgen-causal__C-tmp__profgen__causal__design_causal_364_v3.md) | external-profgen-causal | 79.5 | 1225 | Causal phase #364 - pre-registration v3 (DRAFT for owner review, NOT frozen) |
| [`C:/tmp/profgen/causal/design_causal_364_v31.md`](cards/external-profgen-causal__C-tmp__profgen__causal__design_causal_364_v31.md) | external-profgen-causal | 95.7 | 1438 | Causal phase #364 - pre-registration v3.1 (DRAFT for owner review, NOT frozen) |
| [`C:/tmp/profgen/causal/design_causal_364_v32.md`](cards/external-profgen-causal__C-tmp__profgen__causal__design_causal_364_v32.md) | external-profgen-causal | 106.2 | 1569 | Causal phase #364 - pre-registration v3.2 (DRAFT for owner review, NOT frozen) |
| [`C:/tmp/profgen/causal/design_causal_364_v33.md`](cards/external-profgen-causal__C-tmp__profgen__causal__design_causal_364_v33.md) | external-profgen-causal | 109.6 | 1608 | Causal phase #364 - pre-registration v3.3 (DRAFT for owner review, NOT frozen) |
| [`C:/tmp/profgen/causal/design_causal_364_v34.md`](cards/external-profgen-causal__C-tmp__profgen__causal__design_causal_364_v34.md) | external-profgen-causal | 118.3 | 1715 | Causal phase #364 - pre-registration v3.4 (DRAFT for owner review, NOT frozen) |
| [`C:/tmp/profgen/causal/review_causal_364.md`](cards/external-profgen-causal__C-tmp__profgen__causal__review_causal_364.md) | external-profgen-causal | 24.9 | 429 | Independent review of `design_causal_364.md` - consolidated report |
| [`C:/tmp/profgen/causal/review_causal_364_v31.md`](cards/external-profgen-causal__C-tmp__profgen__causal__review_causal_364_v31.md) | external-profgen-causal | 22.4 | 377 | Independent review - causal phase #364, pre-registration v3.1 |
| [`C:/tmp/profgen/causal/review_causal_364_v32.md`](cards/external-profgen-causal__C-tmp__profgen__causal__review_causal_364_v32.md) | external-profgen-causal | 14.7 | 114 | Hashes |
| [`C:/tmp/profgen/causal/review_causal_364_v33.md`](cards/external-profgen-causal__C-tmp__profgen__causal__review_causal_364_v33.md) | external-profgen-causal | 20.0 | 291 | Hashes |
| [`C:/tmp/profgen/causal/verification_causal_364_v2.md`](cards/external-profgen-causal__C-tmp__profgen__causal__verification_causal_364_v2.md) | external-profgen-causal | 16.6 | 288 | Verification report - causal #364 v2 (round 2) |
| [`C:/tmp/profgen/causal/verification_causal_364_v3.md`](cards/external-profgen-causal__C-tmp__profgen__causal__verification_causal_364_v3.md) | external-profgen-causal | 23.8 | 401 | Verification report - causal #364 v3 (round 3) |
| [`C:/tmp/profgen/causal/verification_causal_364_v31.md`](cards/external-profgen-causal__C-tmp__profgen__causal__verification_causal_364_v31.md) | external-profgen-causal | 18.3 | 330 | Verification record - causal phase #364, pre-registration v3.1 |
| [`C:/tmp/profgen/causal/verification_causal_364_v32.md`](cards/external-profgen-causal__C-tmp__profgen__causal__verification_causal_364_v32.md) | external-profgen-causal | 18.9 | 311 | Verification of Causal #364 v3.2 |
| [`C:/tmp/profgen/causal/verification_causal_364_v33.md`](cards/external-profgen-causal__C-tmp__profgen__causal__verification_causal_364_v33.md) | external-profgen-causal | 19.2 | 317 | Verification of Causal #364 v3.3 |
| [`C:/tmp/profgen/causal/verification_causal_364_v34.md`](cards/external-profgen-causal__C-tmp__profgen__causal__verification_causal_364_v34.md) | external-profgen-causal | 20.6 | 342 | Verification of Causal #364 v3.4 |

## transcripts (0)

Agent job event streams; keep the first line, not the stream.

(none)

## data (3)

Counted, never interpreted: a statistic that matters must already be in a report.

| source | role | KiB | what the file holds |
|---|---|---|---|
| `C:/tmp/fnscan/functions.csv` | external-fnscan | 193.0 | 1543 data row(s); columns: crate, file, owner, owner_kind, name, start, end, loc, body_loc, test, hot, score (first 12) |
| `C:/tmp/fnscan/hot.csv` | external-fnscan | 97.3 | 851 data row(s); columns: crate, file, owner, owner_kind, name, start, end, loc, body_loc, test, hot, score (first 12) |
| `C:/tmp/fnscan/reachable.csv` | external-fnscan | 12.7 | 109 data row(s); columns: crate, file, owner, owner_kind, name, start, end, loc, body_loc, test, hot, score (first 12) |
