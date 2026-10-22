//! # HTTP Security Limits (RFC9112 & DoS Protection)

use std::time::Duration;

#[derive(Clone, Debug)]
pub struct ServerLimits {
    pub max_header_bytes: usize,
    pub max_body_bytes: usize,
    pub max_headers_count: usize,
    /// How many streams one HTTP/2 connection may have open at once, sent as
    /// `SETTINGS_MAX_CONCURRENT_STREAMS`. A bound the peer can violate cheaply is worth naming:
    /// `h2` resets the overflow with `REFUSED_STREAM` before a task, a body buffer or a handler
    /// permit exists, so the memory re-pricing per stream is the second line of defence rather
    /// than the first.
    pub max_concurrent_streams: u32,
    pub max_connections: usize,
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub keep_alive_timeout: Duration,
    pub request_timeout: Duration,
    /// How long a TLS client may take to finish the handshake before the connection is
    /// dropped. A handshake is the same slowloris class as a header: the task and its
    /// buffers exist long before any request does, so it needs its own bound.
    pub tls_handshake_timeout: Duration,
}

impl Default for ServerLimits {
    fn default() -> Self {
        Self {
            max_header_bytes: 8 * 1024,          // 8 KB max header budget
            max_body_bytes: 2 * 1024 * 1024,     // 2 MB max body
            // 100 field lines, the same ceiling hyper's `httparse` configuration uses. The
            // real bound on a header section is `max_header_bytes` above; this one exists to
            // stop a per-line work amplification attack, and 64 rejected legitimate clients
            // (gRPC, large cookies, signed JWT headers) without making that cheaper.
            max_headers_count: 100,
            // A deliberate choice, not a protocol default: RFC 9113 leaves this unbounded, and
            // an unbounded setting turns one socket into as many concurrent handlers as the
            // client likes. 100 keeps a single connection's demand inside the scheduler's memory
            // budget while leaving room for the gRPC and browser clients that pipeline
            // aggressively.
            max_concurrent_streams: 100,
            max_connections: 10_000,             // 10k concurrent connections limit
            read_timeout: Duration::from_secs(5), // Slowloris mitigation
            write_timeout: Duration::from_secs(10),
            keep_alive_timeout: Duration::from_secs(60),
            request_timeout: Duration::from_secs(30),
            tls_handshake_timeout: Duration::from_secs(10),
        }
    }
}
