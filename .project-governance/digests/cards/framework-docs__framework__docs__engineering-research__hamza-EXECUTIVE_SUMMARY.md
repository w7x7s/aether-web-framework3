# hamza-EXECUTIVE_SUMMARY — Overall Assessment of Aether

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md`
- role: framework-docs / kind: markdown / status: live
- size: 5.1 KiB, 58 line(s), sha256 `419dca431953`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence base:** Source-code inspection of `framework/aether/src/` and `framework/http/src/` (lib.rs, app.rs, serve.rs, transport.rs, handler.rs, scheduling.rs, body_pump.rs, request_body.rs, config.rs, http/parser.rs, http/response.rs, http/limits.rs). No measurements run yet. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:3`

## Headings

- # hamza-EXECUTIVE_SUMMARY — Overall Assessment of Aether
- ## Assessment
- ## Strengths (evidence-based)
- ## Weaknesses / gaps (evidence-based)
- ## Where Aether may already be better
- ## Immediate next steps
- ## Confidence

## Decision coverage (verbatim)

### hamza-EXECUTIVE_SUMMARY — Overall Assessment of Aether - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence base:** Source-code inspection of `framework/aether/src/` and `framework/http/src/` (lib.rs, app.rs, serve.rs, transport.rs, handler.rs, scheduling.rs, body_pump.rs, request_body.rs, config.rs, http/parser.rs, http/response.rs, http/limits.rs). No measurements run yet. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:3`

### Assessment - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:7`

Aether is a Rust web framework built on Tokio with a multi-threaded runtime, supporting HTTP/1.1 and HTTP/2 (plaintext and TLS) on a single listener, plus WebSocket upgrades over HTTP/1.1. The codebase shows deliberate engineering around RFC correctness, memory budgeting, and connection-level admission control. Several subsystems already implement patterns that match or exceed what reference frameworks do; others are at an early prototype stage. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:9`

### Strengths (evidence-based) - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:11`

1. **Protocol correctness and request smuggling resistance** — The HTTP/1 parser rejects duplicate Content-Length, TE+CL conflicts, and malformed TE spellings; httparse is used with strict framing validation. (`http/src/parser.rs`: `parse_head_into`, `validate_framed_head`, `body_framing`) — VERIFIED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:13`

2. **Explicit connection memory budget with per-chunk re-pricing** — `SchedulingLayer` charges `CONN_BASE_MEMORY` per socket and re-prices buffer/lane/lane-slot memory after every pump step via `reprice_conn_memory`. (`aether/src/scheduling.rs`, `aether/src/body_pump.rs`) — VERIFIED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:15`

3. **One-slot streamed body lane with true backpressure** — `RequestBody`/`BodyWriter` form a single-slot lane; the pump cannot read ahead of the handler, so the client's own TCP window is the backpressure. (`aether/src/request_body.rs`, `aether/src/body_pump.rs`) — VERIFIED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:17`

4. **Zero-copy header store with interned field names** — `HeaderStore` keeps header values in one contiguous `String` with `SmallVec` field entries; common header names are interned as `&'static str` to avoid per-line allocations. (`aether/src/app.rs`: `HeaderStore`, `INTERNED_FIELD_NAMES`, `intern_field_name`) — VERIFIED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:19`

5. **Handler panic isolation** — `poll_catching_unwind` catches panics per request and maps them to 500 without killing the connection task. (`aether/src/serve.rs`) — VERIFIED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:21`

6. **Typed error contract** — `IntoResponseError` requires error types to declare their own status, preventing internal failures from being misreported as 400. (`aether/src/app.rs`) — VERIFIED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:23`

### Weaknesses / gaps (evidence-based) - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:25`

1. **Handler arity limited to 4 arguments** — `Handler` is implemented manually for tuples up to 4 (`(), (E1,), (P1,E2), ...`). No variadic/macro-based extraction. (`aether/src/handler.rs`) — VERIFIED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:27`

2. **RadixRouter params cloned into HashMap on every match** — `OwnedRoute::from_match` copies captures into a `HashMap<String, String>`. (`aether/src/serve.rs`, `app.rs`) — INFERRED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:29`

3. **Handler future cloned at dispatch** — `dispatch` clones `HandlerEntry` (`Arc`) before running; the future itself is polled inline on the connection task rather than spawned. (`aether/src/serve.rs:961`) — INFERRED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:31`

4. **Request-id string generated and copied per request** — `next_request_id` formats a `String` and `serve` clones `parts.request_id` for the response header. (`aether/src/app.rs:73-90`, `serve.rs:327`) — INFERRED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:33`

5. **Runtime crate marked as legacy prototype** — `runtime/` exists but is not on the production serve path; Tokio is used directly. (`AGENTS.md`/progress notes) — INFERRED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:35`

6. **`AppStateContainer` uses `HashMap<TypeId, Arc<dyn Any>>`** — Downcast on every `state<T>()` lookup; no worker-local or sharded state. (`aether/src/app.rs:307-337`) — INFERRED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:37`

7. **`aether_core::RequestArena` exists but is unused by the default path** — Request-scoped bump arena available but bodies are copied into owned `Bytes` before handlers run. (`lib.rs` doc) — DOCUMENTED/INFERRED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:39`

8. **No HTTP/3 (QUIC)** — Documented as not implemented. (`lib.rs` module docs) — DOCUMENTED. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:41`

### Where Aether may already be better - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:43`

- The one-slot streamed body lane avoids the queue-ahead problem that frameworks with buffered request bodies face for large uploads. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:45`

- The connection memory budget with per-chunk re-pricing is more granular than a simple max-connections semaphore. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:46`

- HeaderStore's contiguous value buffer + interned names reduces per-request allocations versus a `HashMap<String,String>` per request. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:47`

### Immediate next steps - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:49`

1. Deep-read remaining Aether subsystem files (http2, tls, websocket, middleware, core, scheduler, runtime). - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:51`

2. Begin Phase 2: inspect Axum (composable service/tower architecture), Actix Web (actor + worker-local state), ntex, Xitca-web, Rocket. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:52`

3. Begin Phase 3: inspect C/C++ projects (Drogon, Cinatra, Oat++, uWebSockets, facil.io trees). - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:53`

4. Expand findings register with evidence-linked IDs. - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:54`

### Confidence - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:56`

This summary is based on direct source inspection. Performance claims (throughput, latency, memory) are NOT made here; no benchmarks have been run. All claims are classified as VERIFIED (source-confirmed), DOCUMENTED (in comments/docs), INFERRED (from implementation), or HYPOTHESIS (unverified). - `framework/docs/engineering-research/hamza-EXECUTIVE_SUMMARY.md:58`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-EXECUTIVE_SUMMARY — Overall Assessment of Aether | 1 | 3 |
| Assessment | 7 | 1 |
| Strengths (evidence-based) | 11 | 6 |
| Weaknesses / gaps (evidence-based) | 25 | 8 |
| Where Aether may already be better | 43 | 3 |
| Immediate next steps | 49 | 4 |
| Confidence | 56 | 1 |

per-file cap: 577 quoted decision lines

