# Hot-path Deep Dive (Rust reference frameworks) — no measurements

Scope: line-level source evidence for dispatch/extract/response hot paths. No benchmarks run.

## Aether (baseline)
- Dispatch: `aether/src/serve.rs` builds `RequestContext` and dispatches through `HandlerEntry`/`dispatch`; handler entry is cloned in dispatch (`PERF-001`, see findings). Post-process inserts request id / defaults / content-type / Allow handling (`HTTP-001`).
- Extractors: `aether/src/extract.rs` split `FromRequestParts` (borrow) and `FromRequest` (consume). Body extraction consumes context.
- Router: `router/src/trie.rs` segment trie, static > param > wildcard; match clones param map into result (`PERF-004`).
- Response: `http/src/response.rs` central writer controls framing (`write_http1_to`).

## Actix-web (VERIFIED)
- Source: `actix-web-4.17.0/src/handler.rs`.
- `Handler` implemented for function arities via macro (`factory_tuple!`) with `Clone + 'static` bound.
- `handler_service` wraps handler in service factory; per request clones handler (`let handler = handler.clone();`), extracts args via `Args::from_request(&req, &mut payload).await`, calls handler, converts via `Responder`.
- Comparison: confirms handler-clone pattern is common; Aether can still remove avoidable clone because `HandlerEntry` already owns Arc-backed state.

## Axum (VERIFIED)
- Source: `axum-0.8.9/src/routing/method_routing.rs` (entry) and previously inspected route/method/router modules.
- Method routing composes per-method services/handlers into `MethodRouter`; routing integrates with Tower `Service` and route futures.
- Comparison: Axum pays abstraction/composition cost for ecosystem flexibility; Aether has direct dispatch path with fewer generic layers.

## Xitca (VERIFIED)
- Sources: `xitca-http/src/util/service/handler.rs` (from prior pass), `xitca-http/src/h1/dispatcher.rs`.
- Handler service awaits `FromRequest::from_request(&req)` then calls handler and responds; dispatcher explicitly drives decode->service->encode/write with timers/buffers.
- Comparison: very generic/typed zero-cost abstraction style; Aether simpler/concrete. Aether should borrow state-audit clarity, not generic complexity.

## ntex (VERIFIED)
- Source: `ntex-http/src/body.rs` + web module shape.
- Body abstraction is trait/type-erased (`BodySize`, `MessageBody`, `Body`/`ResponseBody`) supporting stream/boxed bodies.
- Comparison: extensible but more abstract than Aether's `Bytes + optional stream handle`; Aether should keep simple unless extensibility need is proven.

## Hot-path opportunities (evidence-backed, no numbers)
1. Remove Aether dispatch clone (PERF-001) — safe local change; mirrors/removes common clone pattern.
2. Request-id ownership redesign (PERF-002/003) — bigger but high-value; must preserve mutable contract behavior.
3. Router param move/borrow (PERF-004) — avoid `params.clone()` on matches.
4. Header insertion discipline (HTTP-001) — set Allow only when absent.
5. Rate limiter sharding (PERF-005 hypothesis) — only after contention evidence.

## Rejected hot-path directions
- No framework-wide rewrite to Tower/Actix service stacks.
- No generic body trait erasure in Aether without proven need.
- No unsafe micro-optimizations in parsing/routing hot path.
