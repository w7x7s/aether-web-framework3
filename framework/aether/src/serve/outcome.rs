//! Connection-wake reasons and serve outcomes.
//!
//! Extracted from `serve/mod.rs` as part of ARCH-001 (split large files, no behavior change).

use aether_http::response::Response;

#[cfg(feature = "websocket")]
use crate::app::{RequestContext, WsHandlerFn};

/// Which connection-side event ended a poll of [`crate::serve::watch::PeerWatch`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConnectionWake {
    /// The peer left: the handler was aborted and there is nobody to answer.
    Gone,
    /// A streamed body reached its terminal state; the handler still owes an answer.
    BodyHandedOver,
}

/// What the caller must do next with what the core produced.
#[cfg_attr(
    feature = "websocket",
    expect(
        clippy::large_enum_variant,
        reason = "boxing the upgrade context costs an allocation per upgrade to shrink a per-call stack value"
    )
)]
pub(crate) enum ServeOutcome {
    /// Serve `response`, then apply the frontend's own `Connection`/keep-alive rules using
    /// `close_after_response`.
    Response {
        response: Response,
        close_after_response: bool,
    },
    /// The request is a valid WebSocket upgrade the transport can take over.
    ///
    /// `ws_memory` is the *total* the connection should be charged once the session starts
    /// (base + buffers + reassembly). The caller must re-price its registration to cover it
    /// *before* writing the `101`: once the protocol has switched there is no HTTP status
    /// left to refuse with, so a socket the budget cannot cover must not be upgraded.
    #[cfg(feature = "websocket")]
    WebSocketUpgrade {
        accept: String,
        ctx: RequestContext,
        handler: WsHandlerFn,
        ws_memory: u64,
        /// The subprotocol the route agreed with this client, if the route declares any and the
        /// client offered one. The frontend echoes it in the `101`.
        protocol: Option<String>,
        /// The `Sec-WebSocket-Extensions` value the `101` must carry, when
        /// permessage-deflate was negotiated. The frontend writes it.
        #[cfg(feature = "compression")]
        extension: Option<String>,
        /// The negotiated parameters, handed to the connection driver.
        #[cfg(feature = "compression")]
        deflate: Option<aether_websocket::PerMessageDeflate>,
    },
    /// The peer left while the handler was running: the handler was aborted, no response was
    /// produced, and there is nobody left to write one to. The frontend closes what remains of
    /// the connection without writing a byte.
    ClientGone,
}
