# Aether Production Deployment Guide

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/DEPLOYMENT.md`
- role: framework-docs / kind: markdown / status: live
- size: 10.9 KiB, 186 line(s), sha256 `14708f060588`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- For maximum throughput and minimal tail latency: - `framework/docs/DEPLOYMENT.md:4`

## Headings

- # Aether Production Deployment Guide
- ## 1. Compiler Optimizations (`Cargo.toml`)
- ## 2. Linux Kernel Sysctl Tuning
- ## 3. Container Dockerfile
- ## 4. TLS on the same port

## Key lines (verbatim)

- [decision] The runtime surface is feature-gated too: compile only the components the deployment serves. HTTP/1.1, JSON, routing, the runtime and the scheduler are always on; `tls`, `http2`, `websocket`, `security`, `compression` and `openapi` are opt-in, and `full` enables them all. A TLS deployment needs `--features tls` (add `http2` if ALPN should negotiate h2); a plaintext HTTP/1.1 service needs none. See the framework README's feature table and `tools/build_features.ps1`, which explains the resolved graph instead of guessing. The `tools/feature_matrix_gate.ps1` script runs the lean+full check/clippy/test matrix and both graph gates. - `framework/docs/DEPLOYMENT.md:33`
- [decision] TLS is terminated in-process by `aether::tls` (rustls, `ring` provider — aws-lc-rs is avoided because it compiles C through cmake and would make the Windows build depend on an external toolchain). One listener serves `http://` and `https://`: the framing is decided from each connection's first bytes, not from the port. - `framework/docs/DEPLOYMENT.md:95`
- [decision] **ALPN advertises `h2`, then `http/1.1`.** A client that offers both is served HTTP/2 on this same port; a client that offers only HTTP/1.1 (curl built without HTTP/2, for instance) is served HTTP/1.1 and sees nothing different. To pin a listener to one framing, build the acceptor with `TlsAcceptorBuilder::advertise_h2(false)`, which removes `h2` from the offer entirely — the HTTP/2 frontend then never sees that port. - `framework/docs/DEPLOYMENT.md:120`
- [decision] **Cleartext HTTP/2 is opt-in.** `AetherApp::enable_h2c` accepts RFC 9113 §3.3 *prior-knowledge* HTTP/2 on the same listener that serves plaintext HTTP/1.1: a connection that opens with the 24-byte preface is framed as HTTP/2, anything else stays HTTP/1.1. It is off by default because cleartext framing is what an intermediary can rewrite, and because a client that "tries h2 first" against a server that never agreed produces exactly the confusion this flag exists to make a deliberate choice. When it is on, nothing else changes: one `ServiceCore`, one set of limits, host validation, rate limiting, per-stream memory accounting and shutdown. A `require_tls(true)` acceptor still refuses every cleartext connection, including one carrying a preface. - `framework/docs/DEPLOYMENT.md:125`

## Decision coverage (verbatim)

### 1. Compiler Optimizations (`Cargo.toml`) - `framework/docs/DEPLOYMENT.md:3`

Build command: - `framework/docs/DEPLOYMENT.md:47`

### 2. Linux Kernel Sysctl Tuning - `framework/docs/DEPLOYMENT.md:52`

Apply the following kernel parameters for high concurrency: - `framework/docs/DEPLOYMENT.md:53`

### 3. Container Dockerfile - `framework/docs/DEPLOYMENT.md:72`

> This Dockerfile was not executed in the environment that produced the readiness report — every
> verification there ran on Windows (MSVC) and Linux parity is tracked separately. Treat it as a
> shape, not as a tested image. - `framework/docs/DEPLOYMENT.md:89`

### 4. TLS on the same port - `framework/docs/DEPLOYMENT.md:93`

TLS is terminated in-process by `aether::tls` (rustls, `ring` provider — aws-lc-rs is avoided
because it compiles C through cmake and would make the Windows build depend on an external
toolchain). One listener serves `http://` and `https://`: the framing is decided from each
connection's first bytes, not from the port. - `framework/docs/DEPLOYMENT.md:95`

```rust
// `get` takes a closure whose *return value* is the response; an `async` block is a future, not
// a response, so a handler that returns one must be registered with `get_async`.
// Every registration and TLS builder consumes the app and returns it, so the whole setup —
// routes and transport — is one expression.
// chain first, then the leaf's key; an encrypted key or a key that does not match the
// chain is refused here, at build time, not on the first client hello
let app = AetherApp::new()
    .get_async("/", |_: RequestContext| async move { "hello" })
    .tls_from_files("/etc/letsencrypt/live/example.com/fullchain.pem",
                    "/etc/letsencrypt/live/example.com/privkey.pem")?
    // opt-in: refuse plaintext instead of answering it on the same port
    .require_tls(true);
```

- source: `framework/docs/DEPLOYMENT.md:100`

(Since 0.2 every registration method takes `self` and returns `Self`, so routes and the TLS
builders chain into one expression. In statement form, rebind it: `app = app.get_async(..)`.) - `framework/docs/DEPLOYMENT.md:115`

Notes that matter in production: - `framework/docs/DEPLOYMENT.md:118`

- **ALPN advertises `h2`, then `http/1.1`.** A client that offers both is served HTTP/2 on this
  same port; a client that offers only HTTP/1.1 (curl built without HTTP/2, for instance) is
  served HTTP/1.1 and sees nothing different. To pin a listener to one framing, build the
  acceptor with `TlsAcceptorBuilder::advertise_h2(false)`, which removes `h2` from the offer
  entirely — the HTTP/2 frontend then never sees that port. - `framework/docs/DEPLOYMENT.md:120`

- **Cleartext HTTP/2 is opt-in.** `AetherApp::enable_h2c` accepts RFC 9113 §3.3 *prior-knowledge*
  HTTP/2 on the same listener that serves plaintext HTTP/1.1: a connection that opens with the
  24-byte preface is framed as HTTP/2, anything else stays HTTP/1.1. It is off by default because
  cleartext framing is what an intermediary can rewrite, and because a client that "tries h2 first"
  against a server that never agreed produces exactly the confusion this flag exists to make a
  deliberate choice. When it is on, nothing else changes: one `ServiceCore`, one set of limits,
  host validation, rate limiting, per-stream memory accounting and shutdown. A `require_tls(true)`
  acceptor still refuses every cleartext connection, including one carrying a preface. - `framework/docs/DEPLOYMENT.md:125`

- **`Upgrade: h2c` is not implemented, and is not planned.** RFC 9113 §3.1 deprecates the upgrade
  token and the `HTTP2-Settings` header, and RFC 7540 §3.2 requires the upgrade request itself to
  be answered as an implicitly half-closed stream 1 — a state `h2` does not synthesise. A client
  that insists on the exchange is served HTTP/1.1, which is the protocol it is speaking until the
  switch; a client that wants cleartext HTTP/2 today sends the preface. - `framework/docs/DEPLOYMENT.md:133`

- **A preface against a listener without `enable_h2c` is closed, not answered.** The client gets a
  graceful FIN, because an HTTP/1 status line where a preface was sent is something that client
  cannot parse. - `framework/docs/DEPLOYMENT.md:138`

- **Certificate renewal needs no restart.** `TlsAcceptor::replace_certificates(vec)` validates the
  whole new table before swapping one `Arc`; a rejected reload leaves the live certificate
  untouched. Get the acceptor with `AetherApp::tls_acceptor()` (the clone shares the certificate
  table). Fetch the new material with your ACME client of choice — Aether serves certificates, it
  does not order them. - `framework/docs/DEPLOYMENT.md:141`

- **SNI:** `TlsAcceptorBuilder::insert(TlsIdentity::for_name("api.example.com", set)?)` for extra
  hostnames; exactly one catch-all identity is required, and a hello with an unknown name gets the
  catch-all rather than a failed handshake. - `framework/docs/DEPLOYMENT.md:146`

- **Revocation is enforced from material you supply; nothing is fetched.** `TlsCertSet::with_crl`
  parses a PEM/DER CRL, verifies the signature with the chain's issuer, and refuses a set whose
  leaf serial it lists, a stale or not-yet-valid list, or a list signed outside the chain.
  `TlsCertSet::with_ocsp` staples a *basic* OCSP response only after checking that it answered
  `successful`, names this leaf (serial and both issuer hashes recomputed from the chain), reports
  `good` with `thisUpdate` not in the future and `nextUpdate` still ahead, and is signed by the
  chain's issuer or by an issuer-signed responder certificate carrying `id-kp-OCSPSigning`.
  Invalid material is refused at load or reload time and never sent. Refresh remains yours: hand a
  fresh list or staple to `replace_certificates`. A staple reaches a client only when that client
  sent `status_request`, so this protects what the server agrees to serve rather than every
  handshake. - `framework/docs/DEPLOYMENT.md:149`

- **Timeouts:** the first byte is bounded by `read_timeout` (5 s default) and the handshake by
  `ServerLimits::tls_handshake_timeout` (10 s default) — a client that completes the TCP handshake
  and then stalls costs a task and a socket buffer for that long, no longer. The HTTP/2 handshake
  that follows is bounded by `read_timeout` on both paths (ALPN-`h2` and h2c), so a connection that
  sends the preface and stops mid-settings is closed rather than held open. - `framework/docs/DEPLOYMENT.md:160`

- Behind a TLS-terminating proxy this is still the proxy you see in `peer_addr()`. A caller that
  needs the client's own address calls `AetherApp::enable_trusted_proxies` with the CIDR blocks of
  every proxy in front of it; the chain is then walked right to left and stops at the first hop
  that is not itself listed, `RequestContext::client_addr()` returns that address, and the rate
  limiter keys on it (`peer_addr()` keeps naming the socket). The headers are unsigned, so the
  list is what makes them believable: without one every forwarded claim is ignored, and a chain
  that crosses a proxy you did not list is not transparent. - `framework/docs/DEPLOYMENT.md:165`

Verified by 26 unit tests in `framework/aether/src/tls.rs` (15 of them revocation, and one pinning
that the derived `Debug` renders no private-key bytes) and 15 wire tests in
`framework/tests/tests/tls_e2e.rs`, which mint a throwaway CA and leaf per run with `rcgen`
(no committed key material, no expiring fixtures) and drive real handshakes against a live
`AetherServer`, including WSS, SNI selection by trust anchor, refused plaintext, and reload. - `framework/docs/DEPLOYMENT.md:173`

Checked against clients that are not rustls, because both ends of the suite use the same library:
Windows `curl` (Schannel) and a Python/OpenSSL client each negotiated **ALPN `http/1.1` over
TLS 1.3** against a live server and received `HTTP/1.1 200 OK` through the TLS record; without
trusting the minted CA, curl exits 60 (the correct refusal), and an h2c preface gets an immediate
EOF rather than an HTTP/1 answer. Node.js `http2` negotiated `h2` and completed the whole HTTP/2
exchange over TLS 1.3 and TLS 1.2; on the cleartext side, python-h2 plus a hand-framed HEADERS
probe (neither of them Rust clients) drove the same routes with `enable_h2c` on — see the
independent-run records in [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md). - `framework/docs/DEPLOYMENT.md:179`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Production Deployment Guide | 1 | 0 |
| 1. Compiler Optimizations (`Cargo.toml`) | 3 | 1 |
| 2. Linux Kernel Sysctl Tuning | 52 | 1 |
| 3. Container Dockerfile | 72 | 3 |
| 4. TLS on the same port | 93 | 86 |

per-file cap: 577 quoted decision lines

