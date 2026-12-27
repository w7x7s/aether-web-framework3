# Executive Summary (Source Study, No Measurements)

## Status
- Research-only study completed as a documented pass. No code/config/test/benchmark changes. **No benchmarks run** (explicit constraint).
- Evidence base: direct source reads from Aether workspace and local reference repos (`C:\Users\hamza\.cargo\registry\...` and `C:\tmp\*`).
- Aether coverage: **191/191 deep** (`aether/file-inventory.md`), including `http2.rs`/`tls.rs` tail audit.

## Confirmed strengths (evidence)
- Explicit custom runtime/serving path over Tokio (`aether/src/{app,serve,transport}.rs`) with protocol-aware handling.
- Strict HTTP/1 parsing and limits (`http/src/parser.rs`, `http/src/limits.rs`, smuggling checks).
- Split extractor model (`FromRequestParts`/`FromRequest`) enforces body-consumption boundary (`aether/src/extract.rs`).
- Security posture: host validation, trusted forwarded handling, CORS hardening, bearer/JWT/CSRF/signed-cookie/CSP primitives, TLS config/reload/revocation checks (`middleware/*`, `security/*`, `aether/src/tls.rs`).
- Bounded WebSocket driver with timeouts/close handling (`websocket/src/connection.rs`).
- Deterministic scheduler engine/simulator with explicit clock model (`scheduler/*`).

## Main risks / improvement candidates
- **PERF-001**: avoidable handler clone in dispatch (`aether/src/serve.rs`).
- **PERF-002/003**: request-id alloc/copy per request; blocked by mutable `RequestContext.request_id` contract.
- **PERF-004**: router param clone on match (`router/src/trie.rs`).
- **HTTP-001**: unconditional Allow header push can duplicate.
- **PERF-005 (HYPOTHESIS)**: rate limiter global mutex contention under load.
- **ARCH-001**: large `app.rs`/`serve.rs`.
- **ARCH-003**: duplicate static-file implementations (`aether/src/static_dir.rs` vs `http/src/static_files.rs`).
- **TEST-001**: fuzz is outcome-guided, not coverage-guided.
- **BENCH-001**: existing benchmark evidence is narrow/synthetic; no new measurements.

## Reference frameworks (evidence-based)
- Rust: Axum, Actix-web, ntex, Xitca-web, Rocket, Hyper/Tokio/Tower.
- C/C++: Drogon, Cinatra, Oat++, uWebSockets, facil.io.
- facil.io treated as **separate lines**: 0.7.x vs CSTL/0.8.x (not conflated).

## Final recommendation posture
- Keep Aether's explicit runtime and safety boundaries.
- Apply small contract-safe fixes first (clone/Allow/duplication/docs naming).
- Redesign request-id ownership before claiming allocation wins.
- Do not copy external architectures blindly; adapt only proven patterns after tests/bench plan.

## Deliverables
- Inventory/progress: `aether/file-inventory.md`, `RESEARCH_PROGRESS.md`
- Findings: `findings/findings-register.md`, `benchmarks/benchmark-audit.md`
- Comparisons: `comparisons/cross-framework-axis-comparison.md`, `rust-frameworks/*`, `cpp-frameworks/*`, `c-libraries/*`
- Roadmap: `recommendations/roadmap.md`

