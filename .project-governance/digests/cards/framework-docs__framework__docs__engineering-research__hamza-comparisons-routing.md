# hamza-comparisons-routing — Routing Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-routing.md`
- role: framework-docs / kind: markdown / status: dated
- size: 2.4 KiB, 56 line(s), sha256 `fcaa905554be`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / VERIFIED (source inspection) **Sources:** hamza-aether-routing.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-* - `framework/docs/engineering-research/hamza-comparisons-routing.md:3`

## Headings

- # hamza-comparisons-routing — Routing Comparison
- ## 1. Router implementation
- ## 2. Parameter extraction cost
- ## 3. HEAD handling
- ## 4. OPTIONS handling
- ## Related findings

## Decision coverage (verbatim)

### hamza-comparisons-routing — Routing Comparison - `framework/docs/engineering-research/hamza-comparisons-routing.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-routing.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-* - `framework/docs/engineering-research/hamza-comparisons-routing.md:3`

### 2. Parameter extraction cost - `framework/docs/engineering-research/hamza-comparisons-routing.md:20`

**Aether weakness:** `OwnedRoute::from_match()` copies captures into `HashMap<String,String>` on every match. Xitca's `PathRef` borrows directly — zero allocation. - `framework/docs/engineering-research/hamza-comparisons-routing.md:29`

### 3. HEAD handling - `framework/docs/engineering-research/hamza-comparisons-routing.md:31`

**Aether strength:** Correct RFC 9112 §9.3.2 HEAD→GET fallback implemented in `serve()`. - `framework/docs/engineering-research/hamza-comparisons-routing.md:40`

### 4. OPTIONS handling - `framework/docs/engineering-research/hamza-comparisons-routing.md:42`

**Aether strength:** Three OPTIONS paths (server-wide, CORS preflight, generic fallback) all handled in `ServiceCore::serve()`. - `framework/docs/engineering-research/hamza-comparisons-routing.md:50`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-routing.md:52`

- ROUTER-001: uncompressed segment trie by design - `framework/docs/engineering-research/hamza-comparisons-routing.md:54`

- PERF-004: router params clone on match - `framework/docs/engineering-research/hamza-comparisons-routing.md:55`

- DX-001: handler/extractor arity limited - `framework/docs/engineering-research/hamza-comparisons-routing.md:56`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-routing — Routing Comparison | 1 | 4 |
| 1. Router implementation | 8 | 0 |
| 2. Parameter extraction cost | 20 | 1 |
| 3. HEAD handling | 31 | 1 |
| 4. OPTIONS handling | 42 | 1 |
| Related findings | 52 | 3 |

per-file cap: 577 quoted decision lines

