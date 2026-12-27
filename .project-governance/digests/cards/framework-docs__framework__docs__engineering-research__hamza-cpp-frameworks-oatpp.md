# hamza-cpp-frameworks-oatpp — Oat++ (C++)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.1 KiB, 49 line(s), sha256 `9d8800e3e4e6`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source partially inspected — src/oatpp structure) **Source:** `C:\tmp\oatpp-src\` (src/oatpp/async, base, codegen, concurrency, data, encoding, json, macro, network, orm, provider, utils, web) - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:3`

## Headings

- # hamza-cpp-frameworks-oatpp — Oat++ (C++)
- ## 1. Architecture philosophy
- ## 2. Key modules
- ## 3. Comparison with Aether
- ## 4. Lessons for Aether
- ## 5. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-cpp-frameworks-oatpp — Oat++ (C++) - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — src/oatpp structure)
**Source:** `C:\tmp\oatpp-src\` (src/oatpp/async, base, codegen, concurrency, data, encoding, json, macro, network, orm, provider, utils, web) - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:8`

Oat++ is a C++ web framework with modular component design. Separate modules for web, network, data, JSON, async, concurrency, ORM, etc. - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:10`

### 4. Lessons for Aether - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:35`

- **Adopt**: Explicit module separation — Oat++ clearly separates network, web, data, JSON. Aether's workspace already does this (http, core, middleware, websocket, security) but could be clearer - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:37`

- **Adopt**: Data transfer objects with type mapping — Aether uses serde for JSON; Oat++'s DTO approach could inform typed response handling - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:38`

- **Combine**: Oat++'s async coroutines + Tokio — both are async models; coroutines could be an alternative to async/await for certain workloads - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:39`

### 5. Open questions - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:41`

- Oat++ HTTP server implementation details not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:43`

- Oat++ routing, middleware, body handling not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:44`

- Oat++ concurrency model (thread pool, event loop) not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:45`

### Related findings - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:47`

- Memory-and-allocation comparison (explicit resource separation) - `framework/docs/engineering-research/hamza-cpp-frameworks-oatpp.md:49`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-cpp-frameworks-oatpp — Oat++ (C++) | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key modules | 12 | 0 |
| 3. Comparison with Aether | 25 | 0 |
| 4. Lessons for Aether | 35 | 3 |
| 5. Open questions | 41 | 3 |
| Related findings | 47 | 1 |

per-file cap: 577 quoted decision lines

