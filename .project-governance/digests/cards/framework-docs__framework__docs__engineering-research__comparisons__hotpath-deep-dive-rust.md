# Hot-path Deep Dive (Rust reference frameworks) — no measurements

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.2 KiB, 42 line(s), sha256 `39a730802ed0`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Scope: line-level source evidence for dispatch/extract/response hot paths. No benchmarks run. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:3`

## Headings

- # Hot-path Deep Dive (Rust reference frameworks) — no measurements
- ## Aether (baseline)
- ## Actix-web (VERIFIED)
- ## Axum (VERIFIED)
- ## Xitca (VERIFIED)
- ## ntex (VERIFIED)
- ## Hot-path opportunities (evidence-backed, no numbers)
- ## Rejected hot-path directions

## Key lines (verbatim)

- [decision] Request-id ownership redesign (PERF-002/003) — bigger but high-value; must preserve mutable contract behavior. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:34`

## Decision coverage (verbatim)

### Hot-path Deep Dive (Rust reference frameworks) — no measurements - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:1`

Scope: line-level source evidence for dispatch/extract/response hot paths. No benchmarks run. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:3`

### Aether (baseline) - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:5`

- Dispatch: `aether/src/serve.rs` builds `RequestContext` and dispatches through `HandlerEntry`/`dispatch`; handler entry is cloned in dispatch (`PERF-001`, see findings). Post-process inserts request id / defaults / content-type / Allow handling (`HTTP-001`). - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:6`

- Extractors: `aether/src/extract.rs` split `FromRequestParts` (borrow) and `FromRequest` (consume). Body extraction consumes context. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:7`

- Router: `router/src/trie.rs` segment trie, static > param > wildcard; match clones param map into result (`PERF-004`). - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:8`

- Response: `http/src/response.rs` central writer controls framing (`write_http1_to`). - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:9`

### Actix-web (VERIFIED) - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:11`

- Source: `actix-web-4.17.0/src/handler.rs`. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:12`

- `Handler` implemented for function arities via macro (`factory_tuple!`) with `Clone + 'static` bound. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:13`

- `handler_service` wraps handler in service factory; per request clones handler (`let handler = handler.clone();`), extracts args via `Args::from_request(&req, &mut payload).await`, calls handler, converts via `Responder`. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:14`

- Comparison: confirms handler-clone pattern is common; Aether can still remove avoidable clone because `HandlerEntry` already owns Arc-backed state. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:15`

### Axum (VERIFIED) - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:17`

- Source: `axum-0.8.9/src/routing/method_routing.rs` (entry) and previously inspected route/method/router modules. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:18`

- Method routing composes per-method services/handlers into `MethodRouter`; routing integrates with Tower `Service` and route futures. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:19`

- Comparison: Axum pays abstraction/composition cost for ecosystem flexibility; Aether has direct dispatch path with fewer generic layers. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:20`

### Xitca (VERIFIED) - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:22`

- Sources: `xitca-http/src/util/service/handler.rs` (from prior pass), `xitca-http/src/h1/dispatcher.rs`. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:23`

- Handler service awaits `FromRequest::from_request(&req)` then calls handler and responds; dispatcher explicitly drives decode->service->encode/write with timers/buffers. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:24`

- Comparison: very generic/typed zero-cost abstraction style; Aether simpler/concrete. Aether should borrow state-audit clarity, not generic complexity. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:25`

### ntex (VERIFIED) - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:27`

- Source: `ntex-http/src/body.rs` + web module shape. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:28`

- Body abstraction is trait/type-erased (`BodySize`, `MessageBody`, `Body`/`ResponseBody`) supporting stream/boxed bodies. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:29`

- Comparison: extensible but more abstract than Aether's `Bytes + optional stream handle`; Aether should keep simple unless extensibility need is proven. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:30`

### Hot-path opportunities (evidence-backed, no numbers) - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:32`

1. Remove Aether dispatch clone (PERF-001) — safe local change; mirrors/removes common clone pattern. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:33`

2. Request-id ownership redesign (PERF-002/003) — bigger but high-value; must preserve mutable contract behavior. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:34`

3. Router param move/borrow (PERF-004) — avoid `params.clone()` on matches. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:35`

4. Header insertion discipline (HTTP-001) — set Allow only when absent. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:36`

5. Rate limiter sharding (PERF-005 hypothesis) — only after contention evidence. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:37`

### Rejected hot-path directions - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:39`

- No framework-wide rewrite to Tower/Actix service stacks. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:40`

- No generic body trait erasure in Aether without proven need. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:41`

- No unsafe micro-optimizations in parsing/routing hot path. - `framework/docs/engineering-research/comparisons/hotpath-deep-dive-rust.md:42`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Hot-path Deep Dive (Rust reference frameworks) — no measurements | 1 | 1 |
| Aether (baseline) | 5 | 4 |
| Actix-web (VERIFIED) | 11 | 4 |
| Axum (VERIFIED) | 17 | 3 |
| Xitca (VERIFIED) | 22 | 3 |
| ntex (VERIFIED) | 27 | 3 |
| Hot-path opportunities (evidence-backed, no numbers) | 32 | 5 |
| Rejected hot-path directions | 39 | 3 |

per-file cap: 577 quoted decision lines

