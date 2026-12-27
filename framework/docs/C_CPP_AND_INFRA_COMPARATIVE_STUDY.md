# C/C++ Frameworks + Infra Comparative Study (Aether-focused)

Date: 2026-12-19  
Status: research only (no code changes)  
Method: read Aether implementation first, read other framework implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject.  
Constraint noted from owner: hybrid C/C++/Rust/Python is allowed when it gives measurable performance/speed/power integration and preserves safety/correctness/maintainability.

## Downloaded paths (this session)

- Drogon (C++): `C:\tmp\drogon-src\`
- Cinatra (C++): `C:\tmp\cinatra-src\`
- Oat++ (C++): `C:\tmp\oatpp-src\`
- uWebSockets (C++): `C:\tmp\uwebsockets-src\`
- facil.io (C) repo/docs wrapper: `C:\tmp\facil-io-src\` (README points code to CSTL / 0.7.x)
- facil.io 0.7.x source: `C:\tmp\facil-io-0.7x-src\`
- facil.io CSTL (0.8.x source): `C:\tmp\facil-cstl-src\`

## Aether baseline (reference for all comparisons)

- Concrete dispatch with explicit safety envelope (admission, timeout, disconnect, panic catch): `framework/aether/src/serve.rs`.
- Split extractor contract: `FromRequestParts` borrows, `FromRequest` consumes last (`framework/aether/src/extract.rs`).
- Custom RadixRouter, static-before-param, method-bitmask 405 Allow, duplicate panic (`framework/router/src/trie.rs`).
- Response writer is sole HTTP/1 framing authority; response headers in `SmallVec` (`framework/http/src/response.rs`).
- Zero-copy HTTP/1 framed body slice (MVP10) and borrowed parser view (`framework/aether/src/app.rs`, `framework/http/src/parser.rs`).

## 1) Drogon (C++)

**Evidence read:** `lib/src/HttpServer.cc`, `lib/src/HttpRequestImpl.h`, `lib/src/HttpControllersRouter.cc`, `lib/src/HttpResponseImpl.h`.

| Axis | Aether | Drogon | Mechanism difference | Decision for Aether |
|---|---|---|---|---|
| Dispatch/runtime | Tokio async tasks, explicit `serve` outcome. | trantor event loop/TcpServer callbacks (`HttpServer.cc` sets connection/recv callbacks, idle timeout). Tracks in-flight requests with thread-local/shared atomic (`PendingHttpRequest`/`requestsInFlight()`). | Drogon uses callback-driven C++ event loop and explicit in-flight counters. Aether uses Rust async tasks and type-safe ownership. | Keep Aether runtime. **Adapt** optional in-flight counter/drain metric pattern. |
| Routing | Radix trie lookup per request. | Precomputes middleware chains and CORS methods per binder at init (`HttpControllersRouter.cc`). | Drogon shifts work to init (precomposed metadata). | **Adapt** where measurable (precomputed Allow strings/route metadata), keep trie semantics. |
| Request/body state | Narrow typed context + extractor boundary. | Rich mutable request object (headers/cookies/json/cache file/stream status/attrs) (`HttpRequestImpl.h`). | Drogon is feature-rich but mutable and larger surface. Aether is simpler/safer. | Keep Aether. |
| Response | Writer computes framing; no rendered-string cache. | Response caches/render invalidates on status/version/connection changes (`HttpResponseImpl.h`). | Cache can save CPU for repeated responses but has invalidation risk. | **Research only** (static-response cache) behind strict tests/bench. |

## 2) Cinatra (C++ coroutine)

**Evidence read:** `include/cinatra/coro_http_server.hpp`, `coro_http_connection.hpp`, `coro_http_router.hpp`, `http_parser.hpp`.

| Axis | Aether | Cinatra | Mechanism difference | Decision for Aether |
|---|---|---|---|---|
| Dispatch/runtime | Tokio + explicit service loop. | Coroutine-based server/connection (`coro_http_server`, `coro_http_connection`) with async handlers (`Lazy<void>`). | Cinatra uses C++20 coroutines and template composition; similar async intent, different safety model. | Keep Rust async model. |
| Routing | RadixRouter with method bitmask. | Router stores handlers in map/regex/radix tree variants (`coro_http_router.hpp`, `coro_radix_tree.hpp`), supports aspect before/after hooks. | Cinatra chooses structure by path shape (plain/param/regex). Flexible, but more matching modes. | Keep Aether one router model. **Adapt** preclassification idea only if profiling shows routing overhead. |
| HTTP parsing | Custom parser/request view with smuggling guards. | Uses `picohttpparser.h` integration (`http_parser.hpp`). | Reusing a tiny proven parser is pragmatic in C++; Aether already owns parser with security checks. | Keep Aether parser; study picohttpparser only for algorithmic ideas, not replacement. |
| Static/compression behavior | Aether has explicit middleware/static handling features. | Server has precompressed file selection (br/gzip) and default header controls (`select_precompressed_file`, response header options). | Practical content-negotiation optimization for static files. | **Adapt idea** for static-file serving path if Aether exposes static files (already has static_dir feature) — evidence-gated. |

## 3) Oat++ (C++)

**Evidence read:** `src/oatpp/web/server/HttpProcessor.hpp`, `HttpRouter.hpp`, `AsyncHttpConnectionHandler.hpp`.

| Axis | Aether | Oat++ | Mechanism difference | Decision for Aether |
|---|---|---|---|---|
| Dispatch/pipeline | Concrete serve/dispatch. | `HttpProcessor` composes router, interceptors, error handler, body decoder, buffer config (`HttpProcessor.hpp`). | Oat++ has explicit componentized HTTP processing pipeline and buffer-size config. | **Adapt** config-surface clarity (buffer sizes/limits docs), not object graph style. |
| Request/response interceptors | Middleware around handler/context. | Distinct request/response interceptor lists. | Similar concern separation; naming is explicit. | Keep Aether middleware model. |
| Memory/config | Runtime config + Bytes buffers. | Config includes headers in/out initial buffer, read chunk size, max header size. | Oat++ exposes buffer tuning knobs. Aether has limits; may benefit from documented buffer tuning points. | **Adapt** measurement-backed buffer tuning knobs only. |
| Async model | Rust futures/Tokio. | Async connection handler and oatpp async processors. | Different runtime; Oat++ manages object lifetimes manually/ref-counted. | Keep Rust model. |

## 4) uWebSockets (C++)

**Evidence read:** `src/HttpParser.h`, `src/HttpResponse.h`, `src/HttpContext.h`, `src/HttpRouter.h`.

| Axis | Aether | uWebSockets | Mechanism difference | Decision for Aether |
|---|---|---|---|---|
| HTTP parsing | Aether parser returns request view/slices and enforces smuggling rules. | Highly optimized parser with fixed header arrays, bloom filter, query/parser utilities (`HttpParser.h`: `Header headers[UWS_HTTP_MAX_HEADERS_COUNT]`, BloomFilter, etc.). | uWS trades flexibility for tight memory/layout and fast checks. Strong for perf; more constrained. | **Adapt ideas**: header lookup fast-path/bloom/filter only if profiling proves header lookup cost; keep Aether safety checks. |
| Response writing | Aether central writer with explicit framing rules. | Response object tightly coupled to socket/context with corking/backpressure-aware fast paths (`HttpResponse.h` exists; design is perf-first). | uWS is highly specialized for throughput/latency. | **Research** corking/backpressure write coalescing in Aether HTTP/1 writer; preserve framing correctness. |
| Router/dispatch | RadixRouter method+path. | Specialized `HttpRouter` and compile/runtime optimized handlers. | Both route by method/path; uWS optimized for minimal overhead. | Keep Aether router; consider micro-optimizations only after profile. |
| Safety model | Rust memory safety + explicit checks. | C++ manual discipline and performance-oriented constraints. | uWS can be very fast but requires careful C++ invariants. | No direct code copy. |

## 5) facil.io (C / CSTL)

**Evidence read:** `facil-io-0.7x-src/lib/facil/http/http1.c` (0.7.x), CSTL repo cloned for 0.8.x reference (`/tmp/facil-cstl-src/`).

| Axis | Aether | facil.io | Mechanism difference | Decision for Aether |
|---|---|---|---|---|
| Runtime model | Rust async/Tokio. | Evented C network toolbox; HTTP/1 parser/protocol objects manage per-connection state (`http1pr_s` contains parser/request/buffer/flags). | facil.io uses compact C structs and event callbacks. Similar "state object per connection" pattern. | Keep Aether; **Adapt** state-struct clarity/audit mindset. |
| Buffer/headers | Bytes/SmallVec/HeaderStore. | Fixed/managed buffers in protocol object; header writing iterates FIOBJ structures (`http1.c`). | C implementation minimizes abstraction but has manual memory management. | Keep Rust structures. |
| Parser/HTTP1 | Custom Rust parser with strict guards. | Dedicated HTTP/1 parser and connection protocol (`http1_parser.h`, `http1.c`). | Similar separation of parser and protocol state. | Keep Aether parser; compare edge-case behavior only. |
| API model | Framework API (Aether). | Toolbox/STL style (C macros/types/functions). | facil.io is lower-level building blocks. | No API copy. |

## Hyper / Tokio / Tower (infra notes)

- **Hyper (Rust, low-level HTTP):** validates the value of separating protocol engine from framework API. Aether already owns HTTP implementation; do not replace with hyper blindly, but use hyper/axum behavior as reference for framing/lifecycle expectations.
- **Tokio:** Aether already uses Tokio runtime; focus on reducing avoidable allocations/clones and task churn, not runtime replacement.
- **Tower:** useful as ecosystem composition model (Axum). Aether should only borrow narrow adapter ideas if they do not add hot-path overhead or API complexity.

## Hybrid (C/C++/Rust/Python) guidance

Owner permission allows hybrid C/C++/Rust/Python. Apply only with evidence:

- **Allowed direction:** keep Aether public API and safety-critical logic in Rust; consider isolated C/C++/Rust micro-component only for proven hot spot behind safe FFI boundary.
- **Python role:** tooling/benchmarks/analysis (already used in repo) — not request-path hot loop.
- **Reject by default:** moving parser/router/dispatch core to C/C++ without measured win; FFI per-request overhead can erase gains.
- **Requirement before hybrid core change:** benchmark baseline, prototype, fuzz/tests, rollback plan.

## Cross-ecosystem conclusions (phase 2)

1. The strongest transferable C/C++ ideas are **precomputation**, **explicit state machines/counters**, **tight buffer/layout discipline**, and **measured write coalescing** — not language choice.
2. Aether's main advantage to preserve is **Rust safety + explicit framing/extractor boundaries**.
3. No C/C++ framework justifies a wholesale Aether rewrite. Hybrid work is acceptable only for isolated, measured hotspots.

## Next actions

- Start MVP-A (remove `HandlerEntry` clone in dispatch) and MVP-B (Allow insert-if-absent) as safe Rust-only changes.
- If pursuing perf further, build a microbench/probe for: dispatch clone, Allow formatting, response write coalescing, router lookup.
- Phase 3 (if needed): design a Rust-first "static response/render cache" experiment inspired by Drogon/uWS, with invalidation proof.
