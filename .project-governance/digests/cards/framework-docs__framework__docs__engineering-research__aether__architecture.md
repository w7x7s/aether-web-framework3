# Aether Architecture (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/architecture.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.9 KiB, 41 line(s), sha256 `92a85384f203`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Members (19): `core`, `http`, `router`, `runtime`, `middleware`, `validation`, `dependency`, `security`, `websocket`, `openapi`, `scheduler`, `benchmarks`, `fuzz`, `examples`, `tests`, `aether`. - `framework/docs/engineering-research/aether/architecture.md:5`

## Headings

- # Aether Architecture (Baseline)
- ## Workspace (VERIFIED)
- ## Core crate roles (VERIFIED by manifests/src)
- ## Feature gating (VERIFIED)
- ## Entry points / API surface (VERIFIED)
- ## Key architectural decisions

## Key lines (verbatim)

- [decision] `aether-scheduler`: adaptive scheduling engine/quota/policy/resources. - `framework/docs/engineering-research/aether/architecture.md:17`

## Decision coverage (verbatim)

### Workspace (VERIFIED) - `framework/docs/engineering-research/aether/architecture.md:3`

Source: `framework/Cargo.toml`. - `framework/docs/engineering-research/aether/architecture.md:4`

- Members (19): `core`, `http`, `router`, `runtime`, `middleware`, `validation`, `dependency`, `security`, `websocket`, `openapi`, `scheduler`, `benchmarks`, `fuzz`, `examples`, `tests`, `aether`. - `framework/docs/engineering-research/aether/architecture.md:5`

- Default members: `examples`. - `framework/docs/engineering-research/aether/architecture.md:6`

- Rust edition 2024. Release profile: `opt-level=3`, `lto=fat`, `codegen-units=1`, `panic=unwind`, `strip=true`. - `framework/docs/engineering-research/aether/architecture.md:7`

- Dev/test profiles reduce debug info (`debug=1`). - `framework/docs/engineering-research/aether/architecture.md:8`

### Core crate roles (VERIFIED by manifests/src) - `framework/docs/engineering-research/aether/architecture.md:10`

- `aether` (`framework/aether`): public framework facade. Owns app builder, server, transport classification, protocol frontends (HTTP/1, HTTP/2), handler dispatch, extractors, config, diagnostics, optional TLS/WS/security/openapi integration. - `framework/docs/engineering-research/aether/architecture.md:11`

- `aether-core`: diagnostic/error/arena/bitset/CCB primitives (`core/src/lib.rs` exports `RequestArena`, `Bitset64`, `ConnectionControlBlock`, `Diagnostic`, `AetherError`). - `framework/docs/engineering-research/aether/architecture.md:12`

- `aether-http`: parsing/limits/method/header/multipart/response/static/url (`http/src/lib.rs`). - `framework/docs/engineering-research/aether/architecture.md:13`

- `aether-router`: segment trie router (`router/src/lib.rs`, `trie.rs`). - `framework/docs/engineering-research/aether/architecture.md:14`

- `aether-runtime`: legacy prototype worker loop (explicitly not production path; `runtime/src/lib.rs`). - `framework/docs/engineering-research/aether/architecture.md:15`

- `aether-middleware`: cors/compression/logger/rate_limit/security/host_validation/forwarded (`middleware/src/lib.rs`). - `framework/docs/engineering-research/aether/architecture.md:16`

- `aether-scheduler`: adaptive scheduling engine/quota/policy/resources. - `framework/docs/engineering-research/aether/architecture.md:17`

- `aether-security`: auth/cookie/csp/csrf/jwt/constant-time/smuggling helpers. - `framework/docs/engineering-research/aether/architecture.md:18`

- `aether-websocket`: handshake/connection/limits. - `framework/docs/engineering-research/aether/architecture.md:19`

- `aether-validation`, `aether-dependency`, `aether-openapi`: support crates. - `framework/docs/engineering-research/aether/architecture.md:20`

### Feature gating (VERIFIED) - `framework/docs/engineering-research/aether/architecture.md:22`

Source: `framework/aether/Cargo.toml`. - `framework/docs/engineering-research/aether/architecture.md:23`

- Default: no optional features. - `framework/docs/engineering-research/aether/architecture.md:24`

- Optional: `tls`, `http2`, `websocket`, `security`, `compression`, `openapi`, `full`. - `framework/docs/engineering-research/aether/architecture.md:25`

- `compression` forwards to `aether-middleware/compression`. - `framework/docs/engineering-research/aether/architecture.md:26`

- `http2` adds `h2` + `http` crates. - `framework/docs/engineering-research/aether/architecture.md:27`

- `tls` adds rustls stack + x509-parser + ring. - `framework/docs/engineering-research/aether/architecture.md:28`

### Entry points / API surface (VERIFIED) - `framework/docs/engineering-research/aether/architecture.md:30`

Source: `framework/aether/src/lib.rs`. - `framework/docs/engineering-research/aether/architecture.md:31`

- Re-exports core HTTP types, router/app/handler/extract/test client/config/diagnostics. - `framework/docs/engineering-research/aether/architecture.md:32`

- Optional re-exports gated by features (websocket/security/openapi/tls). - `framework/docs/engineering-research/aether/architecture.md:33`

- Modules: `app`, `serve`, `transport`, `http2` (feature), `body_pump`, `request_body`, `scheduling`, `extensions`, `handler`, `extract`, `config`, `diagnostics`, `static_dir`, `test_client`, `tls` (feature), `auth/cookie` (feature). - `framework/docs/engineering-research/aether/architecture.md:34`

## Key architectural decisions - `framework/docs/engineering-research/aether/architecture.md:36`

- Transport-first classification (`transport.rs`) peeks bytes to choose TLS/plain/h2/h2c path before serving. - `framework/docs/engineering-research/aether/architecture.md:37`

- Protocol-independent service core (`serve.rs`) centralizes routing/security/dispatch/post-process; frontends handle framing/socket specifics. - `framework/docs/engineering-research/aether/architecture.md:38`

- Handler model supports sync and async (`handler.rs`), typed extractors up to 4 args. - `framework/docs/engineering-research/aether/architecture.md:39`

- Request context carries method/path/headers/params/body/peer/extensions/state (`app.rs`). - `framework/docs/engineering-research/aether/architecture.md:40`

- Memory-aware scheduling is opt-in and RAII-guarded (`scheduling.rs`). - `framework/docs/engineering-research/aether/architecture.md:41`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Architecture (Baseline) | 1 | 0 |
| Workspace (VERIFIED) | 3 | 5 |
| Core crate roles (VERIFIED by manifests/src) | 10 | 10 |
| Feature gating (VERIFIED) | 22 | 6 |
| Entry points / API surface (VERIFIED) | 30 | 4 |
| Key architectural decisions | 36 | 5 |

per-file cap: 577 quoted decision lines

