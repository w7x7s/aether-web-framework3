//! Protocol-independent view of a parsed request head and HTTP version.
//!
//! Extracted from `serve/mod.rs` as part of ARCH-001 (split large files, no behavior change).

use std::net::SocketAddr;

use crate::app::RequestParts;

/// The protocol-independent view of a parsed request head.
pub(crate) struct Head {
    pub parts: RequestParts,
    /// `0` = HTTP/1.0, `1` = HTTP/1.1, `2` = HTTP/2. Only the frontends' close semantics
    /// read it; the core otherwise treats every version the same.
    pub version: Version,
    /// The transport peer, used for rate limiting and exposed to handlers.
    pub peer: SocketAddr,
    /// Whether the transport can hand a raw stream over to another protocol. HTTP/2 has no
    /// `Upgrade` mechanism (RFC 7540 §8.1 forbids forwarding connection-specific fields), so
    /// its frontend sets `false` and a registered WS route answers `400` rather than
    /// emitting a 101 that would mis-frame the stream.
    pub allows_upgrade: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Version {
    Http10,
    Http11,
    #[cfg(feature = "http2")]
    Http2,
}

impl Version {
    pub(crate) fn minor(self) -> u8 {
        match self {
            Version::Http10 => 0,
            Version::Http11 => 1,
            #[cfg(feature = "http2")]
            Version::Http2 => 2,
        }
    }
}
