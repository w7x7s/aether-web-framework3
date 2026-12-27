# hamza-rust-frameworks-rocket — Rocket

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.1 KiB, 50 line(s), sha256 `5a934de0e9cc`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source partially inspected — root structure only) **Source:** `C:\tmp\rocket-src\` (workspace: core, contrib, docs, examples) - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:3`

## Headings

- # hamza-rust-frameworks-rocket — Rocket
- ## 1. Architecture philosophy
- ## 2. Key patterns (from source structure)
- ### Core (`core/`)
- ### Contrib (`contrib/`)
- ### Routing
- ## 3. Comparison with Aether
- ## 4. Lessons for Aether
- ## 5. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-rust-frameworks-rocket — Rocket - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — root structure only)
**Source:** `C:\tmp\rocket-src\` (workspace: core, contrib, docs, examples) - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:8`

Rocket is a Rust web framework focused on developer experience, ease of use, and type safety. Uses proc macros extensively for routing (`#[get]`, `#[post]`, etc.) and has guards for declarative request filtering. - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:10`

### Core (`core/`) - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:14`

- Core framework types, routing, request handling - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:15`

### Contrib (`contrib/`) - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:17`

- Additional functionality (templating, etc.) - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:18`

### Routing - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:20`

- Proc-macro based: `#[get("/path")]`, `#[post]`, `#[put]`, `#[delete]`, etc. - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:21`

- Guards — declarative types that implement `FromRequest` for route-level access control - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:22`

- Type-safe route parameters via `FromParam` - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:23`

### 4. Lessons for Aether - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:35`

- **Adapt**: Rocket's guards pattern — declarative access control at route level — Aether could add guard-like extractors that run before handler execution - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:37`

- **Adapt**: Proc-macro route registration for less boilerplate — Aether's manual registration is more verbose - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:38`

- **Combine**: Rocket's ergonomics + Axum's tower middleware — Aether could have both ergonomic macros and composable middleware - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:39`

### 5. Open questions - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:41`

- Rocket's core routing implementation not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:43`

- Rocket's request lifecycle and body handling not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:44`

- Rocket's concurrency model (Tokio vs custom) not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:45`

- Rocket's middleware architecture not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:46`

### Related findings - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:48`

- DX-001: handler/extractor arity limited (Aether — Rocket's macros handle arbitrary arity) - `framework/docs/engineering-research/hamza-rust-frameworks-rocket.md:50`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-rust-frameworks-rocket — Rocket | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key patterns (from source structure) | 12 | 0 |
| Core (`core/`) | 14 | 1 |
| Contrib (`contrib/`) | 17 | 1 |
| Routing | 20 | 3 |
| 3. Comparison with Aether | 25 | 0 |
| 4. Lessons for Aether | 35 | 3 |
| 5. Open questions | 41 | 4 |
| Related findings | 48 | 1 |

per-file cap: 577 quoted decision lines

