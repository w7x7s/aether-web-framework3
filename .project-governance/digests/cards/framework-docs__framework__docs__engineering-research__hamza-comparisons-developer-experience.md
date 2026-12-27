# hamza-comparisons-developer-experience — Developer Experience Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-developer-experience.md`
- role: framework-docs / kind: markdown / status: dated
- size: 3.0 KiB, 65 line(s), sha256 `4f2a01ad6e83`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source inspection + module docs) **Sources:** hamza-aether-middleware.md, hamza-rust-frameworks-* - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:3`

## Headings

- # hamza-comparisons-developer-experience — Developer Experience Comparison
- ## 1. API ergonomics
- ## 2. Handler arity
- ## 3. State injection
- ## 4. Middleware authoring
- ## 5. Documentation and discoverability
- ## Related findings

## Decision coverage (verbatim)

### hamza-comparisons-developer-experience — Developer Experience Comparison - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source inspection + module docs)
**Sources:** hamza-aether-middleware.md, hamza-rust-frameworks-* - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:3`

### 2. Handler arity - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:18`

**Aether weakness:** `Handler` trait implemented manually for tuples up to 4 arguments (`()`, `(E1,)`, `(P1,E2)`, `(P1,P2,E3)`, `(P1,P2,P3,E4)`). Axum supports 16 via macros; Rocket has no practical limit. - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:27`

### 3. State injection - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:29`

**Aether weakness:** Runtime `TypeId` downcast is less ergonomic and slower than compile-time generics (Axum) or `Arc<T>` (Actix). - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:38`

### 4. Middleware authoring - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:40`

**Aether weakness:** Type-erased `Arc<dyn Fn>` prevents inlining and adds indirection per middleware call. - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:49`

### 5. Documentation and discoverability - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:51`

**Xitca lesson:** Comprehensive feature-flag documentation in `lib.rs` helps users understand what's available. Aether's `lib.rs` docs are good but could list features more systematically. - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:60`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:62`

- DX-001: handler/extractor arity limited - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:64`

- AXUM + NTEX: Composable service architecture - `framework/docs/engineering-research/hamza-comparisons-developer-experience.md:65`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-developer-experience — Developer Experience Comparison | 1 | 4 |
| 1. API ergonomics | 8 | 0 |
| 2. Handler arity | 18 | 1 |
| 3. State injection | 29 | 1 |
| 4. Middleware authoring | 40 | 1 |
| 5. Documentation and discoverability | 51 | 1 |
| Related findings | 62 | 2 |

per-file cap: 577 quoted decision lines

