# Cross-Framework Insights (initial)

## Adopt/adapt candidates (evidence-backed, not implemented)
- Axum: extractor split (FromRequestParts/FromRequest) and conservative Allow/Content-Length handling. Aether already aligns on split; Allow-if-absent is a small adaptation candidate.
- Actix: explicit lifecycle/state-machine discipline for HTTP/1 dispatcher. Aether has guards but can document/audit state transitions more explicitly.
- ntex: inline future/lifetime minimization patterns and server status/metrics model. Useful as design references; inline-future transplant is high-risk.
- Xitca: borrowed parse + explicit buffer ownership + const limits. Aether already has borrowed/zero-copy directions (parser view, streamed lane, MVP10 body slice noted in prior context).
- Rocket: DX ergonomics (guards/fairings) are reference-only; not a hot-path model.
- uWebSockets/facil.io/Drogon/Cinatra/Oat++: useful for event-loop/buffer/precomputation/write-coalescing ideas; must be translated through Rust safety/ownership.

## Aether strengths to preserve
- Rust safety + explicit framing authority (http/src/response.rs).
- Request parsing/limits with smuggling-aware posture (http/src/parser.rs, http/src/limits.rs).
- Clear extractor consumption boundary (ether/src/extract.rs).
- Backpressure-aware streamed body lane (ether/src/request_body.rs, ody_pump.rs).
- Feature-gated optional components (ether/Cargo.toml).
