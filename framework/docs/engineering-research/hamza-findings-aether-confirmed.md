# hamza-findings-aether-confirmed — Aether Confirmed Findings (Source-Verified)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (every claim backed by exact source line numbers)
**Source:** `framework/aether/src/` and `framework/http/src/` — deep-read in this session

---

## EX-001 — No derive macros for custom extractors (VERIFIED)

**Category:** Developer Experience
**Subsystem:** middleware / extractors
**Severity:** High
**Evidence:** `framework/aether/src/extract.rs:46-628`

**Source evidence:** The file defines two traits, `FromRequestParts` (line 46) and `FromRequest` (line 52), and implements them manually for `Path<T>` (line 476), `Query<T>` (line 488), `State<T>` (line 520), `Extension<T>` (line 532), `Json<T>` (line 544), `Form<T>` (line 576), and `RequestContext` (line 615). There is **no** `#[derive(FromRequestParts)]` or `#[derive(FromRequest)]` macro anywhere in the file. A custom extractor must be implemented by hand for each type.

**Reference comparison:** Axum provides `#[derive(FromRequestParts)]` / `#[derive(FromRequest)]`. Rocket uses proc macros for arbitrary arity and extraction.

**Status:** Confirmed — DX-002 upgraded from INFERRED to VERIFIED.

---

## EX-002 — Extension pricing is opt-in and best-effort (VERIFIED)

**Category:** Memory
**Subsystem:** memory-management
**Severity:** Medium
**Evidence:** `framework/aether/src/extensions.rs:124-173`, `extensions.rs:187-191`, `extensions.rs:451-480`

**Source evidence:**
- `Extensions::insert()` (line 124) calls `insert_sized(value, 0)` — declares zero heap bytes.
- `Extensions::insert_sized()` (line 136) computes `price = EXTENSION_ENTRY_MEMORY + size_of::<T>() + owned_heap` (line 141). A 1 MiB `String` inserted via `insert()` is charged only `size_of::<String>()` (24 bytes) plus the container constant — the megabyte behind it is invisible (test at lines 451-480 proves this: a 1 MiB string undeclared is charged as `string_price`, not `string_price + 1 MiB`).
- `Extensions::get_mut()` (lines 187-191) mutates the value **without re-pricing** — heap growth via `get_mut` is invisible to the budget.

**Status:** Confirmed — MEM-001 upgraded from INFERRED to VERIFIED.

---

## TLS-001 — `TlsAcceptor::accept()` has no internal deadline (VERIFIED)

**Category:** Networking / Security
**Subsystem:** networking-and-http
**Severity:** Medium
**Evidence:** `framework/aether/src/tls.rs:823-830`, `tls.rs:820-822`

**Source evidence:**
```rust
pub async fn accept<S>(&self, stream: S) -> io::Result<tokio_rustls::server::TlsStream<S>>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    tokio_rustls::TlsAcceptor::from(Arc::clone(&self.config))
        .accept(stream)
        .await
}
```
The comment at lines 820-822 explicitly states: "The caller must bound this future with a timeout: a client that completes a TCP handshake and then dribbles ClientHello bytes holds a task and a buffer otherwise." There is no `tokio::time::timeout` wrapping inside `accept()`.

**Status:** Confirmed — NET-002 upgraded from DOCUMENTED to VERIFIED.

---

## TLS-002 — Certificate resolution uses one `Mutex` per acceptor (VERIFIED)

**Category:** Concurrency
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence:** `framework/aether/src/tls.rs:757-768`

**Source evidence:**
```rust
struct AetherResolves {
    live: Mutex<Arc<SharedCerts>>,
}
impl ResolvesServerCert for AetherResolves {
    fn resolve(&self, client_hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let shared = self.live.lock().ok()?;
        Some(shared.pick(client_hello.server_name()))
    }
}
```
Every TLS handshake acquires `self.live.lock()` to resolve the certificate. One mutex serializes all SNI lookups on the acceptor.

**Status:** New confirmed finding.

---

## WS-004 — permessage-deflate extension not implemented (VERIFIED)

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence:** `framework/websocket/src/lib.rs:7-8`

**Source evidence:** The module doc states: "Extensions (permessage-deflate) are not implemented."

**Status:** New confirmed finding.

---

## WS-005 — WebSocket frame parser validates minimal length encoding (VERIFIED)

**Category:** WebSocket / Security
**Subsystem:** websocket
**Severity:** — (strength)
**Evidence:** `framework/websocket/src/lib.rs:51-126`, `lib.rs:242-261`

**Source evidence:** `parse_frame()` rejects:
- Non-minimal 16-bit length (126 encoded in 7-bit form) — test at line 242-249
- Non-minimal 64-bit length (value < 65536 encoded as 127) — test at line 251-255
- MSB set in 64-bit length — test at line 257-260
- Reserved RSV bits (0x40, 0x20, 0x10) — line 58-60
- Reserved opcodes (0x3-0x7, 0xB-0xF) — line 70-72
- Control frames that are not final or exceed 125 bytes — line 100-103
- Unmasked client frames — line 137-139

**Status:** New confirmed finding (strength).

---

## HTTP2-001 — HTTP/2 frontend is implemented and answers identically to HTTP/1 (VERIFIED)

**Category:** Architecture
**Subsystem:** networking-and-http
**Severity:** — (strength)
**Evidence:** `framework/aether/src/http2.rs:1-24`, `http2.rs:282-283`

**Source evidence:** Module doc (lines 1-24): "The HTTP/2 frontend: `h2`'s stream machinery wired onto the same [`ServiceCore`] that answers HTTP/1." Line 283: "Both frontends answer one request identically because they call one implementation." HTTP/2 is reachable over TLS with ALPN `h2`, and over plaintext via `AetherApp::enable_h2c` (line 6).

**Status:** New confirmed finding (strength).

---

## HTTP2-002 — HTTP/2 forbids WebSocket upgrades (VERIFIED)

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence:** `framework/aether/src/http2.rs:462-464`, `http2.rs:600-601`

**Source evidence:** Both `serve_request` (line 464) and `serve_streamed` (line 600) set `allows_upgrade: false`. Line 462-463: "RFC 9113 §8.1: HTTP/2 has no Upgrade mechanism, so the core answers a WebSocket route with 400 instead of emitting a 101 that would mis-frame the stream."

**Status:** New confirmed finding.

---

## HTTP2-003 — HTTP/2 stream budget refusal returns 503 with Retry-After (VERIFIED)

**Category:** Concurrency / Memory
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence:** `framework/aether/src/http2.rs:1376-1380`, `http2.rs:189-201`

**Source evidence:** `Charge::Refused` state (line 1390) triggers `over_budget()` (lines 1376-1380) which returns `503 Service Unavailable` with `Retry-After: 1`. The stream task is dropped before allocating a body buffer (lines 189-201).

**Status:** New confirmed finding.

---

## HTTP2-004 — HTTP/2 `write_timeout` is an interval bound, not a total cap (VERIFIED)

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence:** `framework/aether/src/http2.rs:982-998`, `http2.rs:1201-1272`

**Source evidence:** Lines 982-998 explain: "HTTP/2 multiplexes responses on one connection, so a total per-response cap would cut the wrong unit. Here `write_timeout` is the longest interval the peer may leave this stream with no send progress." `MIN_PROGRESS_FOR_RENEWAL = 1024` (line 980) — the deadline renews only after 1024 bytes are earned per interval.

**Status:** New confirmed finding.

---

## HTTP2-005 — HTTP/2 does not send RST_STREAM after answering (VERIFIED)

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence:** `framework/aether/src/http2.rs:624-628`

**Source evidence:** Lines 624-628: "RST_STREAM(NO_ERROR) — RFC 9113 §8.1's own way to end an answered request — is not sent, and that is a measured decision: h2 implements a reset by dropping the stream's queued frames, so a reset issued just after the response is queued destroys the response it was meant to follow."

**Status:** New confirmed finding.

---

## HTTP2-006 — HTTP/2 response body priced by allocation block, not length (VERIFIED)

**Category:** Memory
**Subsystem:** memory-management
**Severity:** — (strength)
**Evidence:** `framework/aether/src/http2.rs:1151-1161`, `http2.rs:2059-2100`

**Source evidence:** `price_response_body()` (lines 1151-1161) uses `body.try_into_mut()` to recover the allocation block and registers `block.capacity()` — not `body.len()`. Test at lines 2059-2100 confirms: a 1 MiB body inside a 1.25 MiB block is registered as `CONN_BASE_MEMORY + STREAM_BASE_MEMORY + BLOCK` (1.25 MiB), not by length.

**Status:** New confirmed finding (strength).

---

## HTTP2-007 — HTTP/2 stream charge released on Drop (VERIFIED)

**Category:** Memory / Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** — (strength)
**Evidence:** `framework/aether/src/http2.rs:1450-1456`

**Source evidence:**
```rust
impl Drop for StreamCharge {
    fn drop(&mut self) {
        if self.held != 0 {
            self.layer.adjust_memory(self.conn_job, -(self.held as i64));
        }
    }
}
```
The registration is released exactly when the stream task ends — handler panic, client reset, or drain timeout all trigger `Drop`.

**Status:** New confirmed finding (strength).

---

## MID-001 — Middleware crate has 8 modules, no compression by default (VERIFIED)

**Category:** Developer Experience / Architecture
**Subsystem:** middleware
**Severity:** Low
**Evidence:** `framework/middleware/src/lib.rs:1-19`

**Source evidence:** Modules: `compression` (behind `cfg(feature = "compression")`), `cors`, `forwarded`, `host_validation`, `logger`, `rate_limit`, `security`. Compression is opt-in via feature flag; all others are unconditional.

**Status:** New confirmed finding.

---

## AUTH-001 — Bearer auth middleware attaches Principal with declared heap (VERIFIED)

**Category:** Security
**Subsystem:** security
**Severity:** — (strength)
**Evidence:** `framework/aether/src/auth.rs:59-71`

**Source evidence:** `require_bearer()` (lines 59-71) calls `ctx.insert_extension_sized(principal, owned_heap)` (line 66) — using the opt-in sized declaration so the Principal's heap is actually priced against the memory budget. This is the correct usage pattern for `insert_sized`.

**Status:** New confirmed finding (strength).

---

## Summary: upgraded findings

| Old ID | New ID | Title | Old Evidence | New Evidence |
|---|---|---|---|---|
| DX-002 | EX-001 | No derive macros for extractors | INFERRED | VERIFIED (`extract.rs:46-628`) |
| MEM-001 | EX-002 | Extension pricing best-effort | INFERRED | VERIFIED (`extensions.rs:124-173`) |
| NET-002 | TLS-001 | TLS `accept()` no internal deadline | DOCUMENTED | VERIFIED (`tls.rs:820-830`) |
| — | TLS-002 | Cert resolution uses one Mutex | — | VERIFIED (`tls.rs:757-768`) |
| — | WS-004 | permessage-deflate not implemented | — | VERIFIED (`websocket/lib.rs:7-8`) |
| — | WS-005 | Frame parser validates minimal length | — | VERIFIED (`websocket/lib.rs:51-126`) |
| — | HTTP2-001 | HTTP/2 implemented, answers like HTTP/1 | — | VERIFIED (`http2.rs:1-24`) |
| — | HTTP2-002 | HTTP/2 forbids WebSocket upgrades | — | VERIFIED (`http2.rs:462-464`) |
| — | HTTP2-003 | Stream budget refusal → 503 + Retry-After | — | VERIFIED (`http2.rs:1376-1380`) |
| — | HTTP2-004 | `write_timeout` is interval bound | — | VERIFIED (`http2.rs:982-998`) |
| — | HTTP2-005 | No RST_STREAM after answering | — | VERIFIED (`http2.rs:624-628`) |
| — | HTTP2-006 | Body priced by allocation block | — | VERIFIED (`http2.rs:1151-1161`) |
| — | HTTP2-007 | Stream charge released on Drop | — | VERIFIED (`http2.rs:1450-1456`) |
| — | MID-001 | 8 middleware modules, compression opt-in | — | VERIFIED (`middleware/lib.rs:1-19`) |
| — | AUTH-001 | Bearer auth uses `insert_extension_sized` | — | VERIFIED (`auth.rs:59-71`) |

**Total confirmed VERIFIED findings:** 15 (including the 2 previous: SEC-001, HTTP-002)
