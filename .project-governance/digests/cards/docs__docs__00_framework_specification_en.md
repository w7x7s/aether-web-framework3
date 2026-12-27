# Aether Web Framework — Complete Framework Specification (English)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `docs/00_framework_specification_en.md`
- role: docs / kind: markdown / status: live
- size: 17.7 KiB, 279 line(s), sha256 `cfc30e49fa10`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Welcome to the comprehensive, production-grade technical specification and functional documentation for the **Aether Web Framework** in Rust. - `docs/00_framework_specification_en.md:3`

## Headings

- ## 3. Zero-Copy HTTP/1.1 Parser & RFC 9112 Security Engine
- ### Security Hardening (RFC 9112 Conformance):
- ## 4. Deterministic Radix Trie Router & Method Bitmask Matching
- ### Algorithm:
- ## 5. Request Context & Memory Architecture (`RequestContext`)
- ### Key Functions & APIs:
- ## 6. Response Construction & Zero-Allocation Serialization (`Response`)
- ### Response Constructors:
- ### Direct Buffer Serialization (`write_http1_to`):
- ## 7. Dependency Injection & Shared Application State (`AppStateContainer`)
- ## 8. Middleware Subsystems
- ## 9. Resource Limits, Concurrency Semaphores & Slowloris Mitigation (`ServerLimits`)
- ## 10. Error Handling Subsystem (`AetherError`)
- ## 11. End-to-End Developer Examples

## Key lines (verbatim)

- [decision] **Dual Content-Length Attack Prevention:** If multiple `Content-Length` headers or comma-separated lists are received, the request is rejected with `400 Bad Request`. - `docs/00_framework_specification_en.md:85`
- [decision] **CL.TE / TE.CL Desync Prevention:** Combining `Transfer-Encoding` with `Content-Length` is strictly forbidden and rejected immediately. - `docs/00_framework_specification_en.md:86`
- [decision] **Integer Overflow & Negative Range Protection:** All payload lengths are safely validated against `usize::MAX` and `ServerLimits::max_body_bytes`. That is the *decoded* bound; HTTP/1.1 refuses a request earlier against a *wire* budget of `max_header_bytes + max_body_bytes`, so a chunked body meets the socket bound before the parser meets the decoded one (`docs/07_limits_and_dos_mitigation.md` §4, pinned by a test). - `docs/00_framework_specification_en.md:87`
- [decision] **Request-Target Forms (RFC 9112 §3.2):** Only a target in one of the four defined forms is routed — `/path`, `http(s)://authority/path`, the `CONNECT` authority, and `*` for server-wide `OPTIONS`. Anything else is `400`, not a path: before this rule `GET hello` matched the route `/hello`. An absolute-form target supplies the `Host` (§3.2.2), replacing the received field so the host allow-list, CORS and handlers all read the same authority, while a missing `Host` on HTTP/1.1 stays a `400` and more than one `Host` field is a `400` on every version. A `CONNECT` that carries a well-formed authority is answered `501 Not Implemented`: this framework establishes no tunnel and RFC 9110 §9.3.6 offers `405` or `501` to a server without one, while a router `404` would blame the named host and port for a capability the server itself lacks. Security decisions still come first — a `Host` outside the allow-list is a `400` before that capability answer. The same set is what HTTP/2's `:path` may carry (RFC 9113 §8.3.1): a server-wide `OPTIONS` arrives as `:path` `*` and gets the identical `204` + `Allow`, a `*` on any other method is answered `400` rather than routed as a path, an empty, absolute-form or slash-less `:path` is malformed (§8.1.1) and costs only its stream a `PROTOCOL_ERROR` reset, and a `CONNECT` — which omits `:scheme` and `:path` entirely and ends its stream only once a tunnel exists (§8.5) — is answered `501` from the head instead of waiting for a body that conformant clients never send. One asymmetry belongs above this layer: `h2` removes a `#` fragment from `:path` before the request is handed over, so HTTP/1's `#` refusal has no HTTP/2 counterpart, and both protocols still identify the same target resource. - `docs/00_framework_specification_en.md:89`

## Decision coverage (verbatim)

### Aether Web Framework — Complete Framework Specification (English) - `docs/00_framework_specification_en.md:1`

Welcome to the comprehensive, production-grade technical specification and functional documentation for the **Aether Web Framework** in Rust. - `docs/00_framework_specification_en.md:3`

Aether is an ultra-high-throughput, zero-copy, memory-safe asynchronous web framework engineered with strict RFC 9112 conformance, deterministic routing, and zero lock-contention hot paths. - `docs/00_framework_specification_en.md:5`

### 📑 Complete Functional Table of Contents - `docs/00_framework_specification_en.md:9`

1. [Architecture & Request Execution Pipeline](#1-architecture--request-execution-pipeline) - `docs/00_framework_specification_en.md:11`

2. [Socket Layer & Adaptive Two-Tier TCP Framing](#2-socket-layer--adaptive-two-tier-tcp-framing) - `docs/00_framework_specification_en.md:12`

3. [Zero-Copy HTTP/1.1 Parser & RFC 9112 Security Engine](#3-zero-copy-http11-parser--rfc-9112-security-engine) - `docs/00_framework_specification_en.md:13`

4. [Deterministic Radix Trie Router & Method Bitmask Matching](#4-deterministic-radix-trie-router--method-bitmask-matching) - `docs/00_framework_specification_en.md:14`

5. [Request Context & Memory Architecture (`RequestContext`)](#5-request-context--memory-architecture-requestcontext) - `docs/00_framework_specification_en.md:15`

6. [Response Construction & Zero-Allocation Serialization (`Response`)](#6-response-construction--zero-allocation-serialization-response) - `docs/00_framework_specification_en.md:16`

7. [Dependency Injection & Shared Application State (`AppStateContainer`)](#7-dependency-injection--shared-application-state-appstatecontainer) - `docs/00_framework_specification_en.md:17`

8. [Middleware Subsystems (CORS, Security Headers, Tracing, Logger)](#8-middleware-subsystems) - `docs/00_framework_specification_en.md:18`

9. [Resource Limits, Concurrency Semaphores & Slowloris Mitigation (`ServerLimits`)](#9-resource-limits-concurrency-semaphores--slowloris-mitigation-serverlimits) - `docs/00_framework_specification_en.md:19`

10. [Error Handling Subsystem (`AetherError`)](#10-error-handling-subsystem-aethererror) - `docs/00_framework_specification_en.md:20`

11. [End-to-End Developer Examples](#11-end-to-end-developer-examples) - `docs/00_framework_specification_en.md:21`

### 1. Architecture & Request Execution Pipeline - `docs/00_framework_specification_en.md:25`

Aether executes requests along an explicit, non-blocking asynchronous pipeline designed to minimize cache-misses and eliminate global locking: - `docs/00_framework_specification_en.md:27`

### The Problem: - `docs/00_framework_specification_en.md:70`

TCP is a byte-stream protocol. A single HTTP request may arrive across multiple fragmented TCP packets, or multiple HTTP requests may arrive clustered together in a single read (HTTP Pipelining / Keep-Alive). - `docs/00_framework_specification_en.md:71`

### The Aether Solution: - `docs/00_framework_specification_en.md:73`

- **Fast-Path (Stack-Read):** Reads into a local 8 KB stack buffer. - `docs/00_framework_specification_en.md:74`

- **Accumulator Buffer (`BytesMut`):** If `parse_request_incremental` returns `Ok(None)` (partial request), the bytes are safely preserved in `conn_buf`, and the next socket chunk is awaited (`framework/aether/src/app.rs:2987` for the call, `app.rs:3376` for the timeout, which is `keep_alive_timeout` once the socket is idle between requests). - `docs/00_framework_specification_en.md:75`

- **Zero-Copy Slicing (`split_to`):** Once a request of length $N$ is consumed, `conn_buf.split_to(consumed)` advances the buffer in $O(1)$ time without memory reallocation, immediately evaluating any remaining pipelined bytes. - `docs/00_framework_specification_en.md:76`

### 3. Zero-Copy HTTP/1.1 Parser & RFC 9112 Security Engine - `docs/00_framework_specification_en.md:80`

The parser constructs a borrowed `RequestView<'req>` directly over socket bytes: - `docs/00_framework_specification_en.md:82`

### Security Hardening (RFC 9112 Conformance): - `docs/00_framework_specification_en.md:84`

1. **Dual Content-Length Attack Prevention:** If multiple `Content-Length` headers or comma-separated lists are received, the request is rejected with `400 Bad Request`. - `docs/00_framework_specification_en.md:85`

2. **CL.TE / TE.CL Desync Prevention:** Combining `Transfer-Encoding` with `Content-Length` is strictly forbidden and rejected immediately. - `docs/00_framework_specification_en.md:86`

3. **Integer Overflow & Negative Range Protection:** All payload lengths are safely validated against `usize::MAX` and `ServerLimits::max_body_bytes`. That is the *decoded* bound; HTTP/1.1 refuses a request earlier against a *wire* budget of `max_header_bytes + max_body_bytes`, so a chunked body meets the socket bound before the parser meets the decoded one (`docs/07_limits_and_dos_mitigation.md` §4, pinned by a test). - `docs/00_framework_specification_en.md:87`

4. **Header Limits:** Header block size is capped by `max_header_bytes` (returns `431 Request Header Fields Too Large` on violation). - `docs/00_framework_specification_en.md:88`

5. **Request-Target Forms (RFC 9112 §3.2):** Only a target in one of the four defined forms is routed — `/path`, `http(s)://authority/path`, the `CONNECT` authority, and `*` for server-wide `OPTIONS`. Anything else is `400`, not a path: before this rule `GET hello` matched the route `/hello`. An absolute-form target supplies the `Host` (§3.2.2), replacing the received field so the host allow-list, CORS and handlers all read the same authority, while a missing `Host` on HTTP/1.1 stays a `400` and more than one `Host` field is a `400` on every version. A `CONNECT` that carries a well-formed authority is answered `501 Not Implemented`: this framework establishes no tunnel and RFC 9110 §9.3.6 offers `405` or `501` to a server without one, while a router `404` would blame the named host and port for a capability the server itself lacks. Security decisions still come first — a `Host` outside the allow-list is a `400` before that capability answer. The same set is what HTTP/2's `:path` may carry (RFC 9113 §8.3.1): a server-wide `OPTIONS` arrives as `:path` `*` and gets the identical `204` + `Allow`, a `*` on any other method is answered `400` rather than routed as a path, an empty, absolute-form or slash-less `:path` is malformed (§8.1.1) and costs only its stream a `PROTOCOL_ERROR` reset, and a `CONNECT` — which omits `:scheme` and `:path` entirely and ends its stream only once a tunnel exists (§8.5) — is answered `501` from the head instead of waiting for a body that conformant clients never send. One asymmetry belongs above this layer: `h2` removes a `#` fragment from `:path` before the request is handed over, so HTTP/1's `#` refusal has no HTTP/2 counterpart, and both protocols still identify the same target resource. - `docs/00_framework_specification_en.md:89`

### Algorithm: - `docs/00_framework_specification_en.md:95`

- **Radix Trie with Segment Sorting:** Routes are indexed as hierarchical segment trees. - `docs/00_framework_specification_en.md:96`

- **Deterministic Precedence:** - `docs/00_framework_specification_en.md:97`

  1. **Static Segments** (`/users/me`) -> Checked first. - `docs/00_framework_specification_en.md:98`

  2. **Parameterized Segments** (`/users/{id}`) -> Checked second. Braces are the only accepted
     parameter form; a `/users/:id` route stays a *literal* segment (see `router/src/trie.rs:126`). - `docs/00_framework_specification_en.md:99`

  3. **Catch-All Wildcards** (`/static/*filepath`) -> Checked last. - `docs/00_framework_specification_en.md:101`

- **Zero-Allocation Stack Traversal:** Path splitting uses `SmallVec<[&str; 8]>` on the CPU stack. - `docs/00_framework_specification_en.md:102`

- **64-bit Method Bitmask:** Checking whether a route supports `GET`, `POST`, `PUT`, `DELETE`, etc., is executed in a **single CPU instruction**. Each method owns one bit of the node's `allowed_methods: u64` (`framework/http/src/method.rs:25-43` numbers the bits, `framework/router/src/node.rs:42-44` is the test): - `docs/00_framework_specification_en.md:103`

### 5. Request Context & Memory Architecture (`RequestContext`) - `docs/00_framework_specification_en.md:110`

`RequestContext` is passed to every route handler with strictly scoped lifetimes, preventing memory leaks (eliminated all `Box::leak` calls): - `docs/00_framework_specification_en.md:112`

### Response Constructors: - `docs/00_framework_specification_en.md:133`

- `Response::ok()`: an empty `200 OK`. It takes no body — the body-carrying constructors below set
  `Content-Type` and `Content-Length` themselves. - `docs/00_framework_specification_en.md:134`

- `Response::text(&'static str)` / `Response::text_dynamic(impl Into<String>)`: `text/plain`. - `docs/00_framework_specification_en.md:136`

- `Response::json(Bytes)` / `Response::json_status(u16, &'static str, impl Into<Bytes>)`: attaches
  `Content-Type: application/json`. **It does not serialize anything** — the caller passes the bytes
  (`serde_json::to_string(&data).unwrap().into()`), which is why the type the argument resolves to
  has to be `Bytes` and no `Response::json(&Serializable)` exists. - `docs/00_framework_specification_en.md:137`

- `Response::status(code, text)`: Creates a custom status response (e.g. `201 Created`, `404 Not Found`). - `docs/00_framework_specification_en.md:141`

### Direct Buffer Serialization (`write_http1_to`): - `docs/00_framework_specification_en.md:143`

Writes headers and body directly into `BytesMut` using `bytes::BufMut::writer`, completely bypassing intermediate `String` or `format!()` heap allocations. - `docs/00_framework_specification_en.md:144`

### 7. Dependency Injection & Shared Application State (`AppStateContainer`) - `docs/00_framework_specification_en.md:148`

Aether includes a thread-safe DI container keyed by `TypeId`. The registration method on the app is
`manage`, and a handler reads the value back by type through `ctx.state::<T>()` (an `Arc<T>`): - `docs/00_framework_specification_en.md:150`

There is no public `app.state_container` field and no `AetherApp::with_state(..)`; `manage` is the
registration path. - `docs/00_framework_specification_en.md:165`

### 8. Middleware Subsystems - `docs/00_framework_specification_en.md:170`

- **`CorsMiddleware`**: Configurable CORS policies (Origins, Methods, Headers, Max Age). - `docs/00_framework_specification_en.md:172`

- **`SecurityHeadersMiddleware`**: Injects HSTS, X-Frame-Options (`DENY`), X-Content-Type-Options (`nosniff`), and CSP. - `docs/00_framework_specification_en.md:173`

- **`LoggerMiddleware`**: Zero-cost abstraction (`#[inline(always)]`), disabled on hot-paths by default to prevent `stdout` global mutex contention. - `docs/00_framework_specification_en.md:174`

### 10. Error Handling Subsystem (`AetherError`) - `docs/00_framework_specification_en.md:197`

The variants are `HeaderTooLarge`, `BodyLimitExceeded`, `MalformedRequest`, `RouteNotFound`,
`MethodNotAllowed`, `ValidationFailed(String)`, `DependencyCycleDetected(String)`, `Timeout`,
`Io`, `Serialization(String)`, `Custom(String)` (`framework/core/src/error.rs:5-19`). There is no
`PayloadTooLarge` variant. What the parse loop does with them is a three-arm match at
`framework/aether/src/app.rs:3291`: - `docs/00_framework_specification_en.md:199`

- `AetherError::HeaderTooLarge` -> Returns `431 Request Header Fields Too Large`. - `docs/00_framework_specification_en.md:205`

- `AetherError::BodyLimitExceeded` -> Returns `413 Content Too Large`. - `docs/00_framework_specification_en.md:206`

- any other parse error -> Returns `400 Bad Request`. - `docs/00_framework_specification_en.md:207`

- every one of the three is written with `Connection: close` (`app.rs:3291`), so the socket is not
  reused after a framing error. - `docs/00_framework_specification_en.md:208`

- `AetherError::Timeout` is not answered by that match: a handler that overruns
  `request_timeout` gets `504 Gateway Timeout` plus `Connection: close` from the serve layer
  (`framework/aether/src/serve.rs:990-1001`), and the handler future is dropped, so its work stops
  at its next await point. - `docs/00_framework_specification_en.md:210`

### 11. End-to-End Developer Examples - `docs/00_framework_specification_en.md:217`

This block was compile-checked on 2026-10-22: `cargo check` in a throwaway crate whose only
dependency is `aether` by path, with `serde`, `serde_json` and `tokio` alongside it — exit 0, no
warnings. It replaces an example that did not compile and could not have: `aether::context` and
`http::response::Response` are not our paths (the prelude re-exports `aether_http::response::Response`),
`Response::ok(body)` takes no body, `Response::json(&serializable)` and
`Response::status(..).with_json(..)` do not exist, `/users/:id` is a *literal* segment because the
trie only treats `{name}` as a parameter, and `app.get` with an `async move` closure is rejected —
`get_async`/`post_async` are the async forms. `main` returns `Box<dyn Error + Send + Sync>` because
that is what `listen` fails with; `Box<dyn Error>` alone does not compile with `?`. - `docs/00_framework_specification_en.md:271`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Web Framework — Complete Framework Specification (English) | 1 | 2 |
| 📑 Complete Functional Table of Contents | 9 | 11 |
| 1. Architecture & Request Execution Pipeline | 25 | 1 |
| 2. Socket Layer & Adaptive Two-Tier TCP Framing | 68 | 0 |
| The Problem: | 70 | 1 |
| The Aether Solution: | 73 | 3 |
| 3. Zero-Copy HTTP/1.1 Parser & RFC 9112 Security Engine | 80 | 1 |
| Security Hardening (RFC 9112 Conformance): | 84 | 5 |
| 4. Deterministic Radix Trie Router & Method Bitmask Matching | 93 | 0 |
| Algorithm: | 95 | 8 |
| 5. Request Context & Memory Architecture (`RequestContext`) | 110 | 1 |
| Key Functions & APIs: | 114 | 0 |
| 6. Response Construction & Zero-Allocation Serialization (`Response`) | 131 | 0 |
| Response Constructors: | 133 | 8 |
| Direct Buffer Serialization (`write_http1_to`): | 143 | 1 |
| 7. Dependency Injection & Shared Application State (`AppStateContainer`) | 148 | 4 |
| 8. Middleware Subsystems | 170 | 3 |
| 9. Resource Limits, Concurrency Semaphores & Slowloris Mitigation (`ServerLimits`) | 178 | 0 |
| 10. Error Handling Subsystem (`AetherError`) | 197 | 14 |
| 11. End-to-End Developer Examples | 217 | 9 |

per-file cap: 577 quoted decision lines

