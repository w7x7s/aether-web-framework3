# Aether Architecture (Baseline)

## Workspace (VERIFIED)
Source: `framework/Cargo.toml`.
- Members (19): `core`, `http`, `router`, `runtime`, `middleware`, `validation`, `dependency`, `security`, `websocket`, `openapi`, `scheduler`, `benchmarks`, `fuzz`, `examples`, `tests`, `aether`.
- Default members: `examples`.
- Rust edition 2024. Release profile: `opt-level=3`, `lto=fat`, `codegen-units=1`, `panic=unwind`, `strip=true`.
- Dev/test profiles reduce debug info (`debug=1`).

## Core crate roles (VERIFIED by manifests/src)
- `aether` (`framework/aether`): public framework facade. Owns app builder, server, transport classification, protocol frontends (HTTP/1, HTTP/2), handler dispatch, extractors, config, diagnostics, optional TLS/WS/security/openapi integration.
- `aether-core`: diagnostic/error/arena/bitset/CCB primitives (`core/src/lib.rs` exports `RequestArena`, `Bitset64`, `ConnectionControlBlock`, `Diagnostic`, `AetherError`).
- `aether-http`: parsing/limits/method/header/multipart/response/static/url (`http/src/lib.rs`).
- `aether-router`: segment trie router (`router/src/lib.rs`, `trie.rs`).
- `aether-runtime`: legacy prototype worker loop (explicitly not production path; `runtime/src/lib.rs`).
- `aether-middleware`: cors/compression/logger/rate_limit/security/host_validation/forwarded (`middleware/src/lib.rs`).
- `aether-scheduler`: adaptive scheduling engine/quota/policy/resources.
- `aether-security`: auth/cookie/csp/csrf/jwt/constant-time/smuggling helpers.
- `aether-websocket`: handshake/connection/limits.
- `aether-validation`, `aether-dependency`, `aether-openapi`: support crates.

## Feature gating (VERIFIED)
Source: `framework/aether/Cargo.toml`.
- Default: no optional features.
- Optional: `tls`, `http2`, `websocket`, `security`, `compression`, `openapi`, `full`.
- `compression` forwards to `aether-middleware/compression`.
- `http2` adds `h2` + `http` crates.
- `tls` adds rustls stack + x509-parser + ring.

## Entry points / API surface (VERIFIED)
Source: `framework/aether/src/lib.rs`.
- Re-exports core HTTP types, router/app/handler/extract/test client/config/diagnostics.
- Optional re-exports gated by features (websocket/security/openapi/tls).
- Modules: `app`, `serve`, `transport`, `http2` (feature), `body_pump`, `request_body`, `scheduling`, `extensions`, `handler`, `extract`, `config`, `diagnostics`, `static_dir`, `test_client`, `tls` (feature), `auth/cookie` (feature).

## Key architectural decisions
- Transport-first classification (`transport.rs`) peeks bytes to choose TLS/plain/h2/h2c path before serving.
- Protocol-independent service core (`serve.rs`) centralizes routing/security/dispatch/post-process; frontends handle framing/socket specifics.
- Handler model supports sync and async (`handler.rs`), typed extractors up to 4 args.
- Request context carries method/path/headers/params/body/peer/extensions/state (`app.rs`).
- Memory-aware scheduling is opt-in and RAII-guarded (`scheduling.rs`).
