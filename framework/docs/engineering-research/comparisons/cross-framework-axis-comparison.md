# Cross-framework axis comparison (consolidated, source evidence / no measurements)

## 1) Dispatch / handler model
- **Aether**: concrete dispatch in `aether/src/serve.rs` + `Handler` wrappers in `aether/src/handler.rs`; clones handler entry per dispatch (PERF-001). Simple, auditable.
- **Axum**: Tower service/layer composition; handler traits/extractors over service stack.
- **Actix**: service factory + handler service; extractors from `HttpRequest`/payload.
- **ntex/Xitca**: service-composition models, generic typed services.
- **Rocket**: route handler trait objects + lifecycle/fairings.
- **Drogon/Oat++/uWS/Cinatra/facil**: framework-specific dispatch (C++ object/callback/event-loop models; facil C handler model).
**Decision:** keep Aether concrete dispatch; fix PERF-001; reject heavy service/object indirection unless needed.

## 2) Routing
- **Aether**: segment trie (`router/src/trie.rs`), method bitmask, static > param > wildcard precedence, params copied into small map (PERF-004). No regex.
- **Axum**: `matchit` radix router.
- **Actix**: `ResourceDef` / router composition.
- **Xitca**: `matchit`-like/tree router (`xitca-router`).
- **Rocket**: route table + ranking/forwarding semantics.
- **C/C++**: varies (Drogon internal routers/controllers, Cinatra router, Oat++ router, uWS routing tree, facil http routing glue).
**Decision:** keep Aether router; optimize param ownership; add tests for Allow/405 behavior.

## 3) Request extraction / body
- **Aether**: split `FromRequestParts`/`FromRequest` (`aether/src/extract.rs`) enforces body-consumption boundary; request body buffered/stream lane (`request_body.rs`, `body_pump.rs`).
- **Axum**: similar split; mature extractor ecosystem.
- **Actix/ntex**: FromRequest over request+payload.
- **Xitca**: service/request abstractions with typed extraction patterns.
- **Rocket**: guards/data guards with outcome semantics.
**Decision:** keep Aether split (good safety/clarity). Borrow ergonomics only.

## 4) Response / headers / framing
- **Aether**: `Response::write_http1_to` central framing (`http/src/response.rs`); post-process in `serve.rs` adds Date/X-Request-ID/content-type defaults and manages body streaming.
- **Axum/Actix**: response types integrated with service stacks.
- **facil/Drogon/uWS**: framework-specific response writers.
**Decision:** keep central writer; fix Allow insertion rule (HTTP-001); preserve no-body invariants.

## 5) Runtime / concurrency / scheduling
- **Aether**: Tokio runtime (`aether-runtime` legacy prototype exists; production path in `aether/src`). Optional deterministic scheduler (`aether-scheduler`) integrated via `scheduling.rs`.
- **Axum/Actix/ntex/Xitca/Rocket**: Tokio/service ecosystems (different abstractions).
- **Oat++**: thread/connection handler model (observed header-level evidence).
- **uWS**: event-loop/native performance-focused architecture.
**Decision:** keep Tokio + explicit runtime; keep scheduler optional; no thread-per-connection.

## 6) Security
- **Aether**: parser limits/smuggling checks, host validation, forwarded trust, CORS, rate limit, auth/JWT/CSRF/cookie/CSP primitives, TLS/rustls.
- **Others**: vary widely; some delegate to middleware/proxies.
**Decision:** Aether has strong baseline; improve rate-limit scaling and keep fail-closed invariants.

## 7) Benchmarks
- Existing comparator/micro/simulator evidence is narrow. No new measurements run.
**Decision:** treat perf claims as unproven until reproducible A/B with raw artifacts.
