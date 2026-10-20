# Aether Production Deployment Guide

## 1. Compiler Optimizations (`Cargo.toml`)
For maximum throughput and minimal tail latency:

```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
overflow-checks = false
```

Build command:
```bash
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

## 2. Linux Kernel Sysctl Tuning
Apply the following kernel parameters for high concurrency:

```sysctl
# Increase socket backlog & max open files
net.core.somaxconn = 65535
fs.file-max = 2097152

# Epoll / Socket buffer tuning
net.ipv4.tcp_max_syn_backlog = 65535
net.ipv4.tcp_fin_timeout = 15
net.ipv4.tcp_tw_reuse = 1
net.ipv4.ip_local_port_range = 1024 65535

# Fast TCP Keep-Alive
net.ipv4.tcp_keepalive_time = 300
net.ipv4.tcp_keepalive_intvl = 15
net.ipv4.tcp_keepalive_probes = 5
```

## 3. Container Dockerfile
```dockerfile
# Multi-stage build with native binary output
# rust:1.80 cannot build this workspace (edition 2024, and the framework is tested on 1.98.1).
FROM rust:1.98-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --release -p aether-examples

FROM alpine:3.20
RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/basic_api /usr/local/bin/aether-server
EXPOSE 3000
ENTRYPOINT ["/usr/local/bin/aether-server"]
```

> This Dockerfile was not executed in the environment that produced the readiness report — every
> verification there ran on Windows (MSVC) and Linux parity is tracked separately. Treat it as a
> shape, not as a tested image.

## 4. TLS on the same port

TLS is terminated in-process by `aether::tls` (rustls, `ring` provider — aws-lc-rs is avoided
because it compiles C through cmake and would make the Windows build depend on an external
toolchain). One listener serves `http://` and `https://`: the framing is decided from each
connection's first bytes, not from the port.

```rust
let mut app = AetherApp::new();
app.get("/", |_| async { "hello" });
// chain first, then the leaf's key; an encrypted key or a key that does not match the
// chain is refused here, at build time, not on the first client hello
let app = app
    .tls_from_files("/etc/letsencrypt/live/example.com/fullchain.pem",
                    "/etc/letsencrypt/live/example.com/privkey.pem")?
    // opt-in: refuse plaintext instead of answering it on the same port
    .require_tls(true);
```

(Route registration is `&mut self` — `app.get(..)` above — while the TLS builders consume and
return `Self`, so the two cannot be chained into one expression. That asymmetry predates TLS.)

Notes that matter in production:

- **ALPN advertises `http/1.1` only.** This build cannot serve HTTP/2, and advertising `h2` would
  make a browser switch to framing the server cannot answer — a silent corruption rather than an
  error. The flag exists (`TlsAcceptorBuilder::advertise_h2`) and stays off until the HTTP/2
  frontend lands.
- **A h2c preface is closed, not answered.** A client that opens the port with `PRI * HTTP/2.0`
  gets a graceful FIN, because an HTTP/1 status line there would be something the client cannot
  parse.
- **Certificate renewal needs no restart.** `TlsAcceptor::replace_certificates(vec)` validates the
  whole new table before swapping one `Arc`; a rejected reload leaves the live certificate
  untouched. Get the acceptor with `AetherApp::tls_acceptor()` (the clone shares the certificate
  table). Fetch the new material with your ACME client of choice — Aether serves certificates, it
  does not order them.
- **SNI:** `TlsAcceptorBuilder::insert(TlsIdentity::for_name("api.example.com", set)?)` for extra
  hostnames; exactly one catch-all identity is required, and a hello with an unknown name gets the
  catch-all rather than a failed handshake.
- **Revocation is not enforced.** No CRL/OCSP source is wired; `TlsCertSet::with_ocsp` attaches a
  response you obtained elsewhere, and nothing verifies it.
- **Timeouts:** the first byte is bounded by `read_timeout` (5 s default) and the handshake by
  `ServerLimits::tls_handshake_timeout` (10 s default) — a client that completes the TCP handshake
  and then stalls costs a task and a socket buffer for that long, no longer.
- Behind a TLS-terminating proxy this is still the proxy you see in `peer_addr()`; rate limiting
  keyed on it therefore has one bucket per proxy until signed forwarded-client identity exists.

Verified by 9 unit tests in `framework/aether/src/tls.rs` and 9 wire tests in
`framework/tests/tests/tls_e2e.rs`, which mint a throwaway CA and leaf per run with `rcgen`
(no committed key material, no expiring fixtures) and drive real handshakes against a live
`AetherServer`, including WSS, SNI selection by trust anchor, refused plaintext, and reload.

Checked against clients that are not rustls, because both ends of the suite use the same library:
Windows `curl` (Schannel) and a Python/OpenSSL client each negotiated **ALPN `http/1.1` over
TLS 1.3** against a live server and received `HTTP/1.1 200 OK` through the TLS record; without
trusting the minted CA, curl exits 60 (the correct refusal), and an h2c preface gets an immediate
EOF rather than an HTTP/1 answer.
