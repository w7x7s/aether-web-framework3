//! Shared serving core: all per-application state used by every protocol frontend.
//!
//! Extracted from `serve/mod.rs` as part of ARCH-001 (split large files, no behavior change).

use std::collections::HashMap;
use std::sync::Arc;

use aether_http::limits::ServerLimits;
#[cfg(feature = "compression")]
use aether_middleware::CompressionMiddleware;
use aether_middleware::{
    CorsMiddleware, HostValidation, LoggerMiddleware, RateLimiter, SecurityHeadersMiddleware,
    TrustedProxies,
};
use aether_router::trie::RadixRouter;
#[cfg(feature = "security")]
use aether_security::CsrfTokens;
#[cfg(feature = "websocket")]
use aether_websocket::WebSocketLimits;

use crate::app::AppStateContainer;
#[cfg(feature = "websocket")]
use crate::app::{MiddlewareEntry, WsHandlerFn};
use crate::handler::HandlerEntry;
use crate::scheduling::SchedulingLayer;

/// Everything a protocol frontend needs to serve a request, shared across connections.
pub(crate) struct ServiceCore {
    pub router: RadixRouter,
    pub handlers: HashMap<u32, HandlerEntry>,
    /// The routes registered to consume their request body as it arrives. Empty for an app that
    /// never calls `route_stream`, and the HTTP/1 loop reads that emptiness first: a route that is
    /// not streaming keeps the buffered path byte for byte, including its cost.
    pub streaming_routes: std::collections::HashSet<u32>,
    #[cfg(feature = "websocket")]
    pub ws_handlers: HashMap<u32, WsHandlerFn>,
    /// The middleware each registered WebSocket route carries, in app-then-group order.
    #[cfg(feature = "websocket")]
    pub ws_middleware: HashMap<u32, Arc<Vec<MiddlewareEntry>>>,
    /// The subprotocols each registered WebSocket route accepts, in preference order. A route
    /// absent here declared none, so any client offer is ignored rather than refused.
    #[cfg(feature = "websocket")]
    pub ws_subprotocols: HashMap<u32, Arc<Vec<String>>>,
    pub state: Arc<AppStateContainer>,
    pub limits: Arc<ServerLimits>,
    pub cors: Option<Arc<CorsMiddleware>>,
    #[cfg(feature = "compression")]
    pub compression: Option<Arc<CompressionMiddleware>>,
    pub security: Option<Arc<SecurityHeadersMiddleware>>,
    pub host_validation: Option<Arc<HostValidation>>,
    pub trusted_proxies: Option<Arc<TrustedProxies>>,
    pub rate_limit: Option<Arc<RateLimiter>>,
    /// The signed double-submit layer, app-wide: the gate below refuses an unsafe request that
    /// cannot echo a token this secret signed, and a safe response hands the page one.
    #[cfg(feature = "security")]
    pub csrf: Option<Arc<CsrfTokens>>,
    pub logger: Arc<LoggerMiddleware>,
    /// Whether the response carries the framework's `X-Request-ID` (the config's
    /// `x_request_id`).
    pub request_id: bool,
    /// The `Allow` value for `OPTIONS *`: the union of every registered route's methods, with
    /// `HEAD` only when a non-WebSocket `GET` route serves it. Computed once when the server is
    /// built, because the answer cannot change while it runs.
    pub server_allow: String,
    #[allow(dead_code)]
    pub scheduling: Option<Arc<SchedulingLayer>>,
    #[cfg(feature = "websocket")]
    pub websocket_limits: WebSocketLimits,
}
