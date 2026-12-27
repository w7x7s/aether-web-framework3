# Cross-Framework Insights (initial)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/findings/cross-framework-insights.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.4 KiB, 16 line(s), sha256 `a9d2496833ce`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Axum: extractor split (FromRequestParts/FromRequest) and conservative Allow/Content-Length handling. Aether already aligns on split; Allow-if-absent is a small adaptation candidate. - `framework/docs/engineering-research/findings/cross-framework-insights.md:4`

## Headings

- # Cross-Framework Insights (initial)
- ## Adopt/adapt candidates (evidence-backed, not implemented)
- ## Aether strengths to preserve

## Key lines (verbatim)

- [decision] uWebSockets/facil.io/Drogon/Cinatra/Oat++: useful for event-loop/buffer/precomputation/write-coalescing ideas; must be translated through Rust safety/ownership. - `framework/docs/engineering-research/findings/cross-framework-insights.md:9`

## Decision coverage (verbatim)

### Adopt/adapt candidates (evidence-backed, not implemented) - `framework/docs/engineering-research/findings/cross-framework-insights.md:3`

- Axum: extractor split (FromRequestParts/FromRequest) and conservative Allow/Content-Length handling. Aether already aligns on split; Allow-if-absent is a small adaptation candidate. - `framework/docs/engineering-research/findings/cross-framework-insights.md:4`

- Actix: explicit lifecycle/state-machine discipline for HTTP/1 dispatcher. Aether has guards but can document/audit state transitions more explicitly. - `framework/docs/engineering-research/findings/cross-framework-insights.md:5`

- ntex: inline future/lifetime minimization patterns and server status/metrics model. Useful as design references; inline-future transplant is high-risk. - `framework/docs/engineering-research/findings/cross-framework-insights.md:6`

- Xitca: borrowed parse + explicit buffer ownership + const limits. Aether already has borrowed/zero-copy directions (parser view, streamed lane, MVP10 body slice noted in prior context). - `framework/docs/engineering-research/findings/cross-framework-insights.md:7`

- Rocket: DX ergonomics (guards/fairings) are reference-only; not a hot-path model. - `framework/docs/engineering-research/findings/cross-framework-insights.md:8`

- uWebSockets/facil.io/Drogon/Cinatra/Oat++: useful for event-loop/buffer/precomputation/write-coalescing ideas; must be translated through Rust safety/ownership. - `framework/docs/engineering-research/findings/cross-framework-insights.md:9`

### Aether strengths to preserve - `framework/docs/engineering-research/findings/cross-framework-insights.md:11`

- Rust safety + explicit framing authority (http/src/response.rs). - `framework/docs/engineering-research/findings/cross-framework-insights.md:12`

- Request parsing/limits with smuggling-aware posture (http/src/parser.rs, http/src/limits.rs). - `framework/docs/engineering-research/findings/cross-framework-insights.md:13`

- Clear extractor consumption boundary (ether/src/extract.rs). - `framework/docs/engineering-research/findings/cross-framework-insights.md:14`

- Backpressure-aware streamed body lane (ether/src/request_body.rs, ody_pump.rs). - `framework/docs/engineering-research/findings/cross-framework-insights.md:15`

- Feature-gated optional components (ether/Cargo.toml). - `framework/docs/engineering-research/findings/cross-framework-insights.md:16`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Cross-Framework Insights (initial) | 1 | 0 |
| Adopt/adapt candidates (evidence-backed, not implemented) | 3 | 6 |
| Aether strengths to preserve | 11 | 5 |

per-file cap: 577 quoted decision lines

