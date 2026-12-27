# Aether Networking and HTTP (Baseline)

## Transport
- `transport.rs` abstracts `Plain`/`Tls` stream and classifies by peeking initial bytes.
- Handles h2c opt-in and TLS-required/plaintext-refused decisions.

## HTTP parsing/limits
- `http/src/parser.rs` (large, 2442 lines) implements request parsing; `RequestView::parse` returns parsed request + consumed bytes.
- `http/src/limits.rs` defines header/body/stream/concurrency/time limits and documents wire-vs-decoded body accounting (chunked case).
- `http/src/response.rs` owns HTTP/1 serialization/framing; prevents malformed framing by deriving Content-Length/TE.

## HTTP/2
- Feature-gated (`http2`); `aether/src/http2.rs` exists and app/serve include HTTP/2 frontend integration.
- h2 crate used (0.4.20 floor pinned in aether Cargo.toml with security/race rationale).

## TLS
- Feature-gated rustls/ring stack. `tls.rs` exists; ALPN selects h2/http1.

## Observations
- Strong correctness focus in limits/docs/error mapping.
- Large parser/app/serve files are maintainability hotspots.
