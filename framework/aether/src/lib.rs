//! # Aether Web Framework
//!
//! High-performance Rust web framework with a Tokio multi-threaded runtime, zero-copy
//! request parsing, chunked and Content-Length body framing, and rich developer diagnostics.
//!
//! HTTP/1.1 and HTTP/2 on one listener, over plaintext and over TLS.
//! [`transport::establish`] decides a connection's framing from its first bytes: a TLS record is
//! terminated with rustls ([`tls`]) and ALPN then chooses HTTP/2 (`h2`) or
//! HTTP/1.1; on plaintext a connection is served as HTTP/1.1 unless it opens with the HTTP/2
//! preface and [`AetherApp::enable_h2c`] opted that listener in, which is RFC 9113 §3.3
//! *prior knowledge* — the deprecated `Upgrade: h2c` exchange is deliberately not served. A
//! WebSocket upgrade is an HTTP/1.1 mechanism, so it works over plaintext and TLS but a WebSocket
//! route reached over HTTP/2 answers `400` (RFC 9113 §8.1). HTTP/3 (QUIC) is not implemented.
//! Call [`AetherApp::require_tls`] to refuse plaintext instead of serving it.
//!
//! Request bodies are copied into owned buffers before handlers run (the parser itself borrows
//! from the connection buffer). `aether_core::RequestArena` is available for request-scoped
//! allocation but is not used by the default server path.
//!
//! `Response` is the shared error channel for extractors and handlers. Boxing it would add an
//! allocation to every rejection and change the public trait signatures, so the large-`Err`
//! lint is allowed here deliberately rather than worked around with a box.
#![allow(clippy::result_large_err)]

pub mod app;
mod app_impl;
#[doc(hidden)]
pub mod conn;
mod header_store;
mod middleware_chain;
mod request;
mod responder;
mod server;
mod state;
// The derive macros name the facade as `::aether::...`, which also has to resolve when the
// macro is used inside this crate's own tests and doctests. This alias is that name.
extern crate self as aether;
#[cfg(feature = "security")]
pub mod auth;
mod body_pump;
pub mod config;
#[cfg(feature = "security")]
mod cookie;
pub mod diagnostics;
pub mod extensions;
pub mod extract;
pub use aether_core::fn_profile;
pub mod handler;
#[cfg(feature = "http2")]
pub(crate) mod http2;
pub mod request_body;
#[doc(hidden)]
pub use conn::parts_from_view;

#[cfg(feature = "scheduler")]
pub mod scheduling;
#[cfg(not(feature = "scheduler"))]
pub mod scheduling_stub;
#[cfg(not(feature = "scheduler"))]
pub use scheduling_stub as scheduling;
pub(crate) mod serve;
mod static_dir;
pub mod test_client;
#[cfg(feature = "tls")]
pub mod tls;
pub mod transport;

pub use aether_core::diagnostic::{Diagnostic, ErrorCode, ServerBanner};
pub use aether_core::error::AetherError;
pub use aether_http::header;
pub use aether_http::method::Method;
pub use aether_http::multipart::{MultipartError, MultipartForm, Part};
pub use aether_http::response::{BodyFraming, BodySource, BodyStream, Chunk, Response};
pub use aether_http::static_files::{generate_etag, mime_from_extension, serve_static};
pub use aether_middleware::{
    CSP_NONCE_PLACEHOLDER, ClientAddr, CorsConfig, CorsMiddleware, LoggerMiddleware,
    SecurityHeadersMiddleware, TrustedProxies,
};
#[cfg(feature = "compression")]
pub use aether_middleware::{CompressionConfig, CompressionMiddleware};
#[cfg(feature = "openapi")]
pub use aether_openapi as openapi;
#[cfg(feature = "scheduler")]
pub use aether_scheduler::{
    NewJob, PolicyKind, ResourceConfig as SchedulingResourceConfig,
    SchedulerMetrics as SchedulingMetrics, SchedulingConfig, Work as SchedWork,
};
#[cfg(feature = "security")]
pub use aether_security as security;
#[cfg(feature = "security")]
pub use aether_security::{
    BearerAuth, BearerError, CookieNameError, CookieSigner, CspNonce, CsrfConfig, CsrfError,
    CsrfSameSite, CsrfToken, CsrfTokens, InvalidNonce, JwtValidationOptions, JwtValidator,
    Principal, SignedCookie, VerifiedJwt, audit_request_desync, constant_time_eq, csp_hash_sha256,
};
#[cfg(feature = "websocket")]
pub use aether_websocket as websocket;
#[cfg(feature = "websocket")]
pub use aether_websocket::{
    Message as WsMessage, PreparedMessage, WebSocket, WebSocketLimits, WsError,
};
#[cfg(feature = "websocket")]
pub use app::WsHandlerFn;
pub use app::{
    AetherApp, AetherServer, AppStateContainer, IntoResponse, IntoResponseError, MiddlewareEntry,
    Next, RequestContext, RouteGroup, Router,
};
#[cfg(feature = "security")]
pub use auth::require_bearer;
pub use config::AetherConfig;
pub use diagnostics::{ErrorReport, ReporterAlreadySet, set_error_reporter};
pub use extensions::Extensions;
pub use extract::{
    Extension, Form, FromRequest, FromRequestParts, Json, Params, Path, Query, State,
};
pub use handler::Handler;
pub use request_body::BodyError;
#[cfg(feature = "scheduler")]
pub use scheduling::SliceProgress;
pub use scheduling::{AdmissionGuard, AdmitFailure, QueueDiag, SchedulingLayer};
pub use static_dir::StaticDirOptions;
pub use test_client::{TestClient, TestRequest, TestResponse};
#[cfg(feature = "tls")]
pub use tls::{TlsAcceptor, TlsAcceptorBuilder, TlsCertSet, TlsError, TlsIdentity};
pub use transport::Stream;

pub mod prelude {
    #[cfg(feature = "websocket")]
    pub use crate::app::WsHandlerFn;
    pub use crate::app::{
        AetherApp, AetherServer, AppStateContainer, IntoResponse, IntoResponseError,
        MiddlewareEntry, Next, RequestContext, RouteGroup, Router,
    };
    #[cfg(feature = "security")]
    pub use crate::auth::require_bearer;
    pub use crate::config::AetherConfig;
    pub use crate::extensions::Extensions;
    pub use crate::extract::{
        Extension, Form, FromRequest, FromRequestParts, Json, Params, Path, Query, State,
    };
    pub use crate::handler::Handler;
    pub use crate::request_body::BodyError;
    pub use crate::static_dir::StaticDirOptions;
    pub use crate::test_client::{TestClient, TestRequest, TestResponse};
    #[cfg(feature = "tls")]
    pub use crate::tls::{TlsAcceptor, TlsAcceptorBuilder, TlsCertSet, TlsError, TlsIdentity};
    pub use crate::transport::Stream;
    pub use aether_core::diagnostic::{Diagnostic, ErrorCode, ServerBanner};
    pub use aether_core::error::AetherError;
    pub use aether_http::method::Method;
    pub use aether_http::multipart::{MultipartError, MultipartForm, Part};
    pub use aether_http::response::{BodyFraming, BodySource, BodyStream, Chunk, Response};
    pub use aether_http::static_files::{generate_etag, mime_from_extension, serve_static};
    pub use aether_middleware::{
        CSP_NONCE_PLACEHOLDER, ClientAddr, CorsConfig, CorsMiddleware, HostValidation,
        LoggerMiddleware, RateLimitConfig, RateLimitCounters, RateLimitDecision, RateLimiter,
        SecurityHeadersMiddleware, TrustedProxies,
    };
    #[cfg(feature = "compression")]
    pub use aether_middleware::{CompressionConfig, CompressionMiddleware};
    #[cfg(feature = "security")]
    pub use aether_security::{
        BearerAuth, BearerError, CookieNameError, CookieSigner, CspNonce, CsrfConfig, CsrfError,
        CsrfSameSite, CsrfToken, CsrfTokens, JwtValidationOptions, JwtValidator, Principal,
        SignedCookie, csp_hash_sha256,
    };
    #[cfg(feature = "websocket")]
    pub use aether_websocket::{
        Message as WsMessage, PreparedMessage, WebSocket, WebSocketLimits, WsError,
    };
}
