# Aether Networking and HTTP (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/networking-and-http.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.0 KiB, 21 line(s), sha256 `ced1a9887d6f`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `transport.rs` abstracts `Plain`/`Tls` stream and classifies by peeking initial bytes. - `framework/docs/engineering-research/aether/networking-and-http.md:4`

## Headings

- # Aether Networking and HTTP (Baseline)
- ## Transport
- ## HTTP parsing/limits
- ## HTTP/2
- ## TLS
- ## Observations

## Key lines (verbatim)

- [decision] Handles h2c opt-in and TLS-required/plaintext-refused decisions. - `framework/docs/engineering-research/aether/networking-and-http.md:5`

## Decision coverage (verbatim)

### Transport - `framework/docs/engineering-research/aether/networking-and-http.md:3`

- `transport.rs` abstracts `Plain`/`Tls` stream and classifies by peeking initial bytes. - `framework/docs/engineering-research/aether/networking-and-http.md:4`

- Handles h2c opt-in and TLS-required/plaintext-refused decisions. - `framework/docs/engineering-research/aether/networking-and-http.md:5`

### HTTP parsing/limits - `framework/docs/engineering-research/aether/networking-and-http.md:7`

- `http/src/parser.rs` (large, 2442 lines) implements request parsing; `RequestView::parse` returns parsed request + consumed bytes. - `framework/docs/engineering-research/aether/networking-and-http.md:8`

- `http/src/limits.rs` defines header/body/stream/concurrency/time limits and documents wire-vs-decoded body accounting (chunked case). - `framework/docs/engineering-research/aether/networking-and-http.md:9`

- `http/src/response.rs` owns HTTP/1 serialization/framing; prevents malformed framing by deriving Content-Length/TE. - `framework/docs/engineering-research/aether/networking-and-http.md:10`

### HTTP/2 - `framework/docs/engineering-research/aether/networking-and-http.md:12`

- Feature-gated (`http2`); `aether/src/http2.rs` exists and app/serve include HTTP/2 frontend integration. - `framework/docs/engineering-research/aether/networking-and-http.md:13`

- h2 crate used (0.4.20 floor pinned in aether Cargo.toml with security/race rationale). - `framework/docs/engineering-research/aether/networking-and-http.md:14`

### TLS - `framework/docs/engineering-research/aether/networking-and-http.md:16`

- Feature-gated rustls/ring stack. `tls.rs` exists; ALPN selects h2/http1. - `framework/docs/engineering-research/aether/networking-and-http.md:17`

### Observations - `framework/docs/engineering-research/aether/networking-and-http.md:19`

- Strong correctness focus in limits/docs/error mapping. - `framework/docs/engineering-research/aether/networking-and-http.md:20`

- Large parser/app/serve files are maintainability hotspots. - `framework/docs/engineering-research/aether/networking-and-http.md:21`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Networking and HTTP (Baseline) | 1 | 0 |
| Transport | 3 | 2 |
| HTTP parsing/limits | 7 | 3 |
| HTTP/2 | 12 | 2 |
| TLS | 16 | 1 |
| Observations | 19 | 2 |

per-file cap: 577 quoted decision lines

