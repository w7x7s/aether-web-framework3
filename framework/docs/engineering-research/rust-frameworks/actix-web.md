# Actix Web / Actix HTTP (source study, no measurements)

## Sources inspected
- `actix-web-4.17.0/src/{handler.rs,extract.rs,service.rs,app_service.rs}`
- `actix-http-3.19.0/src/h1/dispatcher.rs`
- `actix-router-0.5.4/src/router.rs`

## Architecture / routing
- `actix-router::Router<T,U>` stores ordered `Vec<(ResourceDef, T, U)>`; `recognize*` scans routes and uses `ResourceDef::capture_match_info_fn` (linear/ordered recognition with predicate). Source: `actix-router/src/router.rs`.
- App service/router stack is built through service factories (`app_service.rs`, `service.rs`), separating app construction from request service.

## Handler/dispatch model
- `Handler` trait for async handlers with tuple args; handler service clones handler per request and extracts args via `FromRequest` (`handler.rs`: `handler_service` clones handler; `Args::from_request(&req, &mut payload)`; then `handler.call(arg).await`).
- Response conversion goes through `Responder`; errors map via `HttpResponse::from_error` in handler service path.

## Extraction model
- Single `FromRequest` trait (`extract.rs`) for all extractors (`&HttpRequest`, `&mut Payload`); tuple `FromRequest` polls tuple elements.
- Ergonomic `Option<T>` / `Result<T,E>` extractor impls exist (docs show failure becomes `None`/`Err`).
- Comparison to Aether: Actix uses one extraction trait over request+payload; Aether splits `FromRequestParts` (borrow) and `FromRequest` (consume body/context) (`framework/aether/src/extract.rs`), making body-consumption boundary more explicit.

## HTTP/1 dispatcher
- `actix-http/h1/dispatcher.rs` is an explicit state machine (flags for started/keepalive/shutdown/read/write disconnect/linger/draining, timer states, payload sender, pipelined queue). Strong lifecycle discipline for edge cases.

## Aether takeaways
- Keep Aether extractor split (safety/clarity).
- Consider Actix-style explicit state-matrix audit for HTTP/1 lifecycle (not code copy).
- Handler clone is not unique to Aether; but Aether can still remove avoidable clone (`PERF-001`) safely.


## Deeper source pass (H1 dispatcher state machine)

### actix-http H1 dispatcher (VERIFIED)
- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-http-3.19.0\src\h1\dispatcher.rs`.
- `Dispatcher`/`InnerDispatcher` are pin-projected state machines over framed codec + service/expect/upgrade services.
- Explicit flag set tracks lifecycle: `STARTED`, `FINISHED`, `KEEP_ALIVE`, `SHUTDOWN`, `READ_DISCONNECT`, `WRITE_DISCONNECT`, `LINGER`, `DRAINING`.
- Includes pipelining/message queue pressure constants (`MAX_PIPELINED_MESSAGES`, buffer low/high watermarks) and timer/payload status handling.

### Comparison vs Aether
- Actix has very explicit state flags for many HTTP/1 edge cases (drain vs linger vs shutdown) which is strong for correctness under partial I/O.
- Aether's serve/transport loops are simpler and easier to audit but spread state across loop/control flow rather than a single flag-bit state machine.
- Takeaway: borrow the *audit checklist shape* (state matrix / invariant table), not Actix's full architecture.

Evidence details (same source):
- `DRAINING` keeps current request/response polling but blocks new queued work; `LINGER` is separate for clean close after early response to unread payload.
- Linger path uses shutdown timer (`ensure_linger_timer`/`poll_linger`) and transitions to `READ_DISCONNECT|SHUTDOWN` or `SHUTDOWN|FINISHED` depending on read/close state.
- Constants include `MAX_PIPELINED_MESSAGES=16` and buffer watermarks (`LW_BUFFER_SIZE`, `HW_BUFFER_SIZE`).

## Deeper source pass (H1 decoder)

- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-http-3.19.0\src\h1\decoder.rs`.
- Constants: `MAX_BUFFER_SIZE = 131_072` and `MAX_HEADERS = 96`.
- `set_headers` rejects a second `Content-Length`, a second `Transfer-Encoding`, a second `Host`, a `+`-prefixed `Content-Length`, and non-numeric lengths. `HeaderValue` is built with `from_maybe_shared_unchecked` after httparse (an `unsafe` justified by httparse's ASCII guarantee).
- Comparison: Aether uses the same httparse foundation without `unsafe`, has a 100-line/8 KiB head budget, and additionally rejects `TE + CL`, non-chunked `TE`, and obfuscated TE spellings. Actix keeps a larger 128 KiB buffer allowance.
- Takeaway: Aether's posture is at least as strict with a smaller budget; no change recommended.
