//! # HTTP Security Limits (RFC9112 & DoS Protection)

use std::time::Duration;

#[derive(Clone, Debug)]
pub struct ServerLimits {
    pub max_header_bytes: usize,
    pub max_body_bytes: usize,
    pub max_headers_count: usize,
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
            max_connections: 10_000,             // 10k concurrent connections limit
            read_timeout: Duration::from_secs(5), // Slowloris mitigation
            write_timeout: Duration::from_secs(10),
            keep_alive_timeout: Duration::from_secs(60),
            request_timeout: Duration::from_secs(30),
            tls_handshake_timeout: Duration::from_secs(10),
        }
    }
}
