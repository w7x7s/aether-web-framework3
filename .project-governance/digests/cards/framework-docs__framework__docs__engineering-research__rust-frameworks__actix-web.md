# Sources inspected

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/rust-frameworks/actix-web.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.3 KiB, 54 line(s), sha256 `1a7e77637f6f`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Actix Web / Actix HTTP (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/actix-web.md:1`

## Headings

- ## Sources inspected
- ## Architecture / routing
- ## Handler/dispatch model
- ## Extraction model
- ## HTTP/1 dispatcher
- ## Aether takeaways
- ## Deeper source pass (H1 dispatcher state machine)
- ### actix-http H1 dispatcher (VERIFIED)
- ### Comparison vs Aether
- ## Deeper source pass (H1 decoder)

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/rust-frameworks/actix-web.md:1`

﻿# Actix Web / Actix HTTP (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/actix-web.md:1`

### Sources inspected - `framework/docs/engineering-research/rust-frameworks/actix-web.md:3`

- `actix-web-4.17.0/src/{handler.rs,extract.rs,service.rs,app_service.rs}` - `framework/docs/engineering-research/rust-frameworks/actix-web.md:4`

- `actix-http-3.19.0/src/h1/dispatcher.rs` - `framework/docs/engineering-research/rust-frameworks/actix-web.md:5`

- `actix-router-0.5.4/src/router.rs` - `framework/docs/engineering-research/rust-frameworks/actix-web.md:6`

### Architecture / routing - `framework/docs/engineering-research/rust-frameworks/actix-web.md:8`

- `actix-router::Router<T,U>` stores ordered `Vec<(ResourceDef, T, U)>`; `recognize*` scans routes and uses `ResourceDef::capture_match_info_fn` (linear/ordered recognition with predicate). Source: `actix-router/src/router.rs`. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:9`

- App service/router stack is built through service factories (`app_service.rs`, `service.rs`), separating app construction from request service. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:10`

### Handler/dispatch model - `framework/docs/engineering-research/rust-frameworks/actix-web.md:12`

- `Handler` trait for async handlers with tuple args; handler service clones handler per request and extracts args via `FromRequest` (`handler.rs`: `handler_service` clones handler; `Args::from_request(&req, &mut payload)`; then `handler.call(arg).await`). - `framework/docs/engineering-research/rust-frameworks/actix-web.md:13`

- Response conversion goes through `Responder`; errors map via `HttpResponse::from_error` in handler service path. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:14`

### Extraction model - `framework/docs/engineering-research/rust-frameworks/actix-web.md:16`

- Single `FromRequest` trait (`extract.rs`) for all extractors (`&HttpRequest`, `&mut Payload`); tuple `FromRequest` polls tuple elements. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:17`

- Ergonomic `Option<T>` / `Result<T,E>` extractor impls exist (docs show failure becomes `None`/`Err`). - `framework/docs/engineering-research/rust-frameworks/actix-web.md:18`

- Comparison to Aether: Actix uses one extraction trait over request+payload; Aether splits `FromRequestParts` (borrow) and `FromRequest` (consume body/context) (`framework/aether/src/extract.rs`), making body-consumption boundary more explicit. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:19`

### HTTP/1 dispatcher - `framework/docs/engineering-research/rust-frameworks/actix-web.md:21`

- `actix-http/h1/dispatcher.rs` is an explicit state machine (flags for started/keepalive/shutdown/read/write disconnect/linger/draining, timer states, payload sender, pipelined queue). Strong lifecycle discipline for edge cases. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:22`

### Aether takeaways - `framework/docs/engineering-research/rust-frameworks/actix-web.md:24`

- Keep Aether extractor split (safety/clarity). - `framework/docs/engineering-research/rust-frameworks/actix-web.md:25`

- Consider Actix-style explicit state-matrix audit for HTTP/1 lifecycle (not code copy). - `framework/docs/engineering-research/rust-frameworks/actix-web.md:26`

- Handler clone is not unique to Aether; but Aether can still remove avoidable clone (`PERF-001`) safely. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:27`

### actix-http H1 dispatcher (VERIFIED) - `framework/docs/engineering-research/rust-frameworks/actix-web.md:32`

- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-http-3.19.0\src\h1\dispatcher.rs`. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:33`

- `Dispatcher`/`InnerDispatcher` are pin-projected state machines over framed codec + service/expect/upgrade services. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:34`

- Explicit flag set tracks lifecycle: `STARTED`, `FINISHED`, `KEEP_ALIVE`, `SHUTDOWN`, `READ_DISCONNECT`, `WRITE_DISCONNECT`, `LINGER`, `DRAINING`. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:35`

- Includes pipelining/message queue pressure constants (`MAX_PIPELINED_MESSAGES`, buffer low/high watermarks) and timer/payload status handling. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:36`

### Comparison vs Aether - `framework/docs/engineering-research/rust-frameworks/actix-web.md:38`

- Actix has very explicit state flags for many HTTP/1 edge cases (drain vs linger vs shutdown) which is strong for correctness under partial I/O. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:39`

- Aether's serve/transport loops are simpler and easier to audit but spread state across loop/control flow rather than a single flag-bit state machine. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:40`

- Takeaway: borrow the *audit checklist shape* (state matrix / invariant table), not Actix's full architecture. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:41`

Evidence details (same source): - `framework/docs/engineering-research/rust-frameworks/actix-web.md:43`

- `DRAINING` keeps current request/response polling but blocks new queued work; `LINGER` is separate for clean close after early response to unread payload. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:44`

- Linger path uses shutdown timer (`ensure_linger_timer`/`poll_linger`) and transitions to `READ_DISCONNECT|SHUTDOWN` or `SHUTDOWN|FINISHED` depending on read/close state. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:45`

- Constants include `MAX_PIPELINED_MESSAGES=16` and buffer watermarks (`LW_BUFFER_SIZE`, `HW_BUFFER_SIZE`). - `framework/docs/engineering-research/rust-frameworks/actix-web.md:46`

### Deeper source pass (H1 decoder) - `framework/docs/engineering-research/rust-frameworks/actix-web.md:48`

- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-http-3.19.0\src\h1\decoder.rs`. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:50`

- Constants: `MAX_BUFFER_SIZE = 131_072` and `MAX_HEADERS = 96`. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:51`

- `set_headers` rejects a second `Content-Length`, a second `Transfer-Encoding`, a second `Host`, a `+`-prefixed `Content-Length`, and non-numeric lengths. `HeaderValue` is built with `from_maybe_shared_unchecked` after httparse (an `unsafe` justified by httparse's ASCII guarantee). - `framework/docs/engineering-research/rust-frameworks/actix-web.md:52`

- Comparison: Aether uses the same httparse foundation without `unsafe`, has a 100-line/8 KiB head budget, and additionally rejects `TE + CL`, non-chunked `TE`, and obfuscated TE spellings. Actix keeps a larger 128 KiB buffer allowance. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:53`

- Takeaway: Aether's posture is at least as strict with a smaller budget; no change recommended. - `framework/docs/engineering-research/rust-frameworks/actix-web.md:54`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Sources inspected | 3 | 3 |
| Architecture / routing | 8 | 2 |
| Handler/dispatch model | 12 | 2 |
| Extraction model | 16 | 3 |
| HTTP/1 dispatcher | 21 | 1 |
| Aether takeaways | 24 | 3 |
| Deeper source pass (H1 dispatcher state machine) | 30 | 0 |
| actix-http H1 dispatcher (VERIFIED) | 32 | 4 |
| Comparison vs Aether | 38 | 7 |
| Deeper source pass (H1 decoder) | 48 | 5 |

per-file cap: 577 quoted decision lines

