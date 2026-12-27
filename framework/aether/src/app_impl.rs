//! The application builder and the router mount API: `impl AetherApp` and
//! `impl Router`.
//!
//! Split out of `app.rs` as part of ARCH-001. The types stay in `app`/`server`
//! and are re-imported here, so every public path is unchanged.

use crate::app::*;

use aether_core::diagnostic::{Diagnostic, ErrorCode};
use aether_core::error::AetherError;
use aether_http::limits::ServerLimits;
use aether_http::method::Method;
use aether_http::response::Response;
use aether_middleware::{
    CorsMiddleware, HostValidation, LoggerMiddleware, RateLimitConfig, RateLimiter,
    SecurityHeadersMiddleware, TrustedProxies,
};
use aether_router::trie::RadixRouter;
#[cfg(feature = "security")]
use aether_security::CsrfTokens;
#[cfg(feature = "websocket")]
use aether_websocket::WebSocket;
use bytes::Bytes;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use tokio::net::TcpListener;

use crate::config::AetherConfig;
use crate::handler::{Handler, HandlerEntry, SyncHandlerFn};
use crate::static_dir::{StaticDirOptions, StaticTree};

impl AetherApp {
    /// Create a new application instance with default configuration
    pub fn new() -> Self {
        Self::with_config(AetherConfig::default())
    }

    /// Create an application instance with custom configuration
    pub fn with_config(config: AetherConfig) -> Self {
        let limits = Self::limits_for(&config);

        Self {
            router: RadixRouter::new(),
            handlers: HashMap::new(),
            #[cfg(feature = "websocket")]
            ws_handlers: HashMap::new(),
            #[cfg(feature = "websocket")]
            ws_middleware: HashMap::new(),
            #[cfg(feature = "websocket")]
            ws_subprotocols: HashMap::new(),
            streaming_routes: std::collections::HashSet::new(),
            next_id: 1,
            limits,
            state: AppStateContainer::new(),
            cors: None,
            #[cfg(feature = "compression")]
            compression: None,
            security: None,
            host_validation: None,
            trusted_proxies: None,
            rate_limit: None,
            #[cfg(feature = "security")]
            csrf: None,
            logger: LoggerMiddleware::new(),
            user_middleware: Vec::new(),
            config,
            #[cfg(feature = "websocket")]
            websocket_limits: aether_websocket::WebSocketLimits::default(),
            scheduling: None,
            #[cfg(feature = "tls")]
            tls: None,
            #[cfg(feature = "http2")]
            h2c: false,
        }
    }

    /// Register user middleware that runs around every route registered **after** this call.
    ///
    /// Middleware runs inside the built-in response pipeline: the request reaches middleware
    /// after routing and before the handler, and the response passes through it before CORS,
    /// security headers, and compression are applied. Multiple middlewares run in
    /// registration order on the request path (first registered runs first).
    ///
    /// A middleware may modify the request before calling `next`, short-circuit by returning
    /// a response without calling `next`, or modify the response after `next` returns:
    ///
    /// ```rust,no_run
    /// # use aether::prelude::*;
    /// # fn example(app: AetherApp) -> AetherApp {
    /// app.use_middleware(|req: RequestContext, next: Next| async move {
    ///     let mut res = next(req).await;
    ///     res.headers.push(("X-Processed", "true".into()));
    ///     res
    /// })
    /// # }
    /// ```
    pub fn use_middleware<F, Fut, R>(mut self, middleware: F) -> Self
    where
        F: Fn(RequestContext, Next) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = R> + Send + 'static,
        R: IntoResponse + Send + 'static,
    {
        self.user_middleware.push(middleware_entry(middleware));
        self
    }

    /// Register managed application state
    pub fn manage<T: Send + Sync + 'static>(mut self, state: T) -> Self {
        self.state.insert(state);
        self
    }

    /// Enable CORS middleware
    pub fn enable_cors(mut self, cors: CorsMiddleware) -> Self {
        self.cors = Some(cors);
        self
    }

    /// Enable Security Headers middleware
    pub fn enable_security_headers(mut self) -> Self {
        self.security = Some(SecurityHeadersMiddleware::new());
        self
    }

    /// Enable security headers from a configuration the caller built.
    ///
    /// This is how a policy that needs a per-response nonce is installed: when
    /// `content_security_policy` names [`crate::CSP_NONCE_PLACEHOLDER`], the server draws one
    /// nonce per request, substitutes it into the header, and hands the same value to the handler
    /// as [`crate::CspNonce`] in the request extensions — so an inline `<script nonce="…">` and
    /// the header that authorises it can never disagree.
    ///
    /// ```rust,no_run
    /// # #[cfg(feature = "security")] {
    /// # use aether::prelude::*;
    /// # fn example(app: AetherApp) -> AetherApp {
    /// let app = app.enable_security_headers_with(SecurityHeadersMiddleware {
    ///     content_security_policy: Some("default-src 'self'; script-src 'self' 'nonce-{nonce}'"),
    ///     ..SecurityHeadersMiddleware::default()
    /// });
    /// app.get("/page", |req: RequestContext| {
    ///     let nonce = req.extension::<CspNonce>().map(CspNonce::as_str).unwrap_or("");
    ///     format!("<script nonce=\"{nonce}\">go()</script>")
    /// })
    /// # }
    /// # }
    /// ```
    pub fn enable_security_headers_with(mut self, middleware: SecurityHeadersMiddleware) -> Self {
        self.security = Some(middleware);
        self
    }

    #[cfg(feature = "compression")]
    pub fn enable_compression(mut self) -> Self {
        self.compression = Some(aether_middleware::CompressionMiddleware::default());
        self
    }

    /// Enable compression with a caller-supplied middleware configuration. The default
    /// configuration compresses with gzip only (`enable_brotli` is off because Brotli
    /// costs more CPU); pass `CompressionMiddleware::new` with a `CompressionConfig`
    /// whose `enable_brotli` is set to serve `br` bodies as well.
    #[cfg(feature = "compression")]
    pub fn enable_compression_with(
        mut self,
        middleware: aether_middleware::CompressionMiddleware,
    ) -> Self {
        self.compression = Some(middleware);
        self
    }

    /// Answer only requests whose `Host` matches one of `allowed`; anything else gets a 400
    /// with a fixed body, before routing, so a hostile host never reaches a handler, a static
    /// file, or the cache/redirect logic that trusts this header.
    ///
    /// Panics on an entry it cannot parse (a scheme, a path, an empty name, `*.`) rather than
    /// silently keeping a shorter list: a typo in a security allow-list must not degrade into
    /// "protects less than you meant". `*.example.com` matches a sub-domain at any depth and
    /// never the apex; ports and a trailing root dot are ignored. Behind a proxy the `Host`
    /// still comes from the client, so this works regardless of where TLS terminated.
    pub fn enable_host_validation<I, S>(mut self, allowed: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        match HostValidation::new(allowed) {
            Ok(h) => self.host_validation = Some(h),
            Err(e) => panic!("invalid Host allow-list: {e}"),
        }
        self
    }

    /// Enable the per-client token bucket. Keyed by the TCP peer address
    /// ([`RequestContext::peer_addr`]), so behind a proxy every request shares one bucket —
    /// that is a property of transport identity, not a bug to paper over.
    ///
    /// A client that exhausts its budget gets 429 with a non-zero `Retry-After` and the
    /// connection stays open; the limiter fails *open* (counted on the handle from
    /// [`Self::rate_limiter`]) when it hits its tracked-client ceiling, because rejecting
    /// everyone is worse than not mitigating.
    pub fn enable_rate_limit(mut self, config: RateLimitConfig) -> Self {
        self.rate_limit = Some(Arc::new(RateLimiter::new(config)));
        self
    }

    /// Protect every unsafe request with a signed double-submit token.
    ///
    /// The layer is app-wide rather than per-route: a state-changing route the operator forgot to
    /// guard is exactly the one an attacker uses, so the default has to be "protected" and the
    /// escape hatch has to be explicit (`CsrfConfig::exempt_prefixes`, for webhooks that
    /// authenticate by their own signature and not by an ambient cookie).
    ///
    /// On a safe request the token is issued in a cookie and handed to the handler as
    /// [`aether_security::CsrfToken`] in the request extensions — a form renders that value, and
    /// the browser echoes the cookie with it. An unsafe request must repeat it in the configured
    /// header; a missing, mismatched, duplicated or planted token is refused with `403` and an
    /// empty body before the handler runs.
    ///
    /// `GET`, `HEAD`, `OPTIONS` and `TRACE` are exempt because RFC 9110 §9.2.1 makes them safe.
    /// The token is signed with the secret passed to [`aether_security::CsrfTokens::new`], so a
    /// deployment with more than one node must pass the same secret to all of them.
    ///
    /// ```rust,no_run
    /// # use aether::prelude::*;
    /// # fn example(app: AetherApp) -> AetherApp {
    /// let app = app.enable_csrf(CsrfTokens::new(
    ///     std::env::var("CSRF_SECRET").expect("a shared secret"),
    ///     CsrfConfig::default(),
    /// ));
    /// app.get("/form", |req: RequestContext| {
    ///     let token = req.extension::<CsrfToken>().map(CsrfToken::as_str).unwrap_or("");
    ///     format!("<form method=\"post\"><input name=\"_csrf\" value=\"{token}\"></form>")
    /// })
    /// # }
    /// ```
    #[cfg(feature = "security")]
    pub fn enable_csrf(mut self, csrf: CsrfTokens) -> Self {
        self.csrf = Some(Arc::new(csrf));
        self
    }

    /// Believe forwarding headers (`Forwarded`, `X-Forwarded-For`) from these proxy networks.
    ///
    /// The transport peer is the last hop and is always true. A forwarding header is read only
    /// when that peer is in `proxies`, and the chain is then walked right to left: each entry is
    /// believed while the address to its right is a listed proxy, and the first address that is
    /// not one is the caller. A malformed entry stops the walk. Without a list the headers are
    /// ignored entirely, which is what stops a client naming its own rate-limit bucket.
    ///
    /// The rate limiter keys on the resolved address, and the same value reaches handlers as
    /// [`RequestContext::client_addr`]; [`RequestContext::peer_addr`] keeps reporting the socket.
    ///
    /// Panics on a malformed entry, an empty list, or a `/0` block: the last two describe "trust
    /// everyone", which makes a forwarded identity nothing but the client's own claim.
    pub fn enable_trusted_proxies<I, S>(mut self, proxies: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        match TrustedProxies::new(proxies) {
            Ok(proxies) => self.trusted_proxies = Some(Arc::new(proxies)),
            Err(error) => panic!("invalid trusted-proxy list: {error}"),
        }
        self
    }

    /// A handle to the shared limiter, or `None` when rate limiting is disabled.
    ///
    /// Take this *before* `serve` moves the app: `RateLimiter::counters()` then reports
    /// refusals and fail-opens for the life of the server, which is what a metrics route or an
    /// operator endpoint needs. Cloning the `Arc` is how the same bucket is read while the
    /// listener keeps writing to it.
    pub fn rate_limiter(&self) -> Option<Arc<RateLimiter>> {
        self.rate_limit.clone()
    }

    /// Enable per-request access logging to stdout (disabled by default so benchmarks
    /// and hot paths stay silent). `show_timing` appends the handler latency in µs.
    pub fn enable_request_logging(mut self, show_timing: bool) -> Self {
        self.logger = LoggerMiddleware {
            enabled: true,
            show_timing,
        };
        self
    }

    /// Register a synchronous or asynchronous GET route
    pub fn get<F, R>(self, path: &str, handler: F) -> Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        self.route_sync(Method::Get, path, handler)
    }

    /// Register an asynchronous GET route, optionally with typed extractors.
    ///
    /// The handler runs as an async closure of zero to four arguments. Every argument before
    /// the last must implement `FromRequestParts` (`Path`, `Query`, `State`); the last one
    /// implements `FromRequest` (`Json`, `Form`, `RequestContext`). A handler that takes the
    /// context directly must annotate it: `|req: RequestContext| async { .. }`.
    pub fn get_async<F, Args>(self, path: &str, handler: F) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.route_async(Method::Get, path, handler)
    }

    /// Register a synchronous POST route
    pub fn post<F, R>(self, path: &str, handler: F) -> Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        self.route_sync(Method::Post, path, handler)
    }

    /// Register an asynchronous POST route. See [`Self::get_async`] for extractor syntax.
    pub fn post_async<F, Args>(self, path: &str, handler: F) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.route_async(Method::Post, path, handler)
    }

    /// Register a synchronous PUT route
    pub fn put<F, R>(self, path: &str, handler: F) -> Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        self.route_sync(Method::Put, path, handler)
    }

    /// Register an asynchronous PUT route. See [`Self::get_async`] for extractor syntax.
    pub fn put_async<F, Args>(self, path: &str, handler: F) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.route_async(Method::Put, path, handler)
    }

    /// Register a synchronous DELETE route
    pub fn delete<F, R>(self, path: &str, handler: F) -> Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        self.route_sync(Method::Delete, path, handler)
    }

    /// Register an asynchronous DELETE route. See [`Self::get_async`] for extractor syntax.
    pub fn delete_async<F, Args>(self, path: &str, handler: F) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.route_async(Method::Delete, path, handler)
    }

    /// Register a synchronous PATCH route
    pub fn patch<F, R>(self, path: &str, handler: F) -> Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        self.route_sync(Method::Patch, path, handler)
    }

    /// Register an asynchronous PATCH route. See [`Self::get_async`] for extractor syntax.
    pub fn patch_async<F, Args>(self, path: &str, handler: F) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.route_async(Method::Patch, path, handler)
    }

    /// Register synchronous handler
    pub fn route_sync<F, R>(mut self, method: Method, path: &str, handler: F) -> Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        self.route_sync_scoped(method, path, handler, &[]);
        self
    }

    pub(crate) fn route_sync_scoped<F, R>(
        &mut self,
        method: Method,
        path: &str,
        handler: F,
        scoped: &[MiddlewareEntry],
    ) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let id = self.next_id;
        self.next_id += 1;
        self.router.add_route(method, path, id);
        let handler: SyncHandlerFn = Arc::new(move |ctx| handler(ctx).into_response());
        // A middleware-free sync route keeps this closure instead of erasing it into a future:
        // the erased shape captures the whole request context into a heap block, and the call
        // lands on the first poll either way, so the block buys nothing.
        let handler = HandlerEntry::Sync(handler);
        let mut chain = Vec::with_capacity(self.user_middleware.len() + scoped.len());
        chain.extend(self.user_middleware.iter().map(Arc::clone));
        chain.extend(scoped.iter().map(Arc::clone));
        self.handlers
            .insert(id, wrap_with_middleware(handler, &chain));
        self
    }

    /// Register an asynchronous handler with an explicit HTTP method.
    ///
    /// Accepts any handler supported by the [`Handler`] trait: `|req: RequestContext| async`,
    /// `|Path(id): Path<u32>| async`, `|Query(q): Query<T>, Json(b): Json<U>| async`, and so
    /// on. Extraction failures return the extractor's rejection response (400/415/500) and the
    /// handler does not run.
    pub fn route_async<F, Args>(mut self, method: Method, path: &str, handler: F) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.route_async_scoped(method, path, handler, &[], false);
        self
    }

    pub(crate) fn route_async_scoped<F, Args>(
        &mut self,
        method: Method,
        path: &str,
        handler: F,
        scoped: &[MiddlewareEntry],
        streamed: bool,
    ) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.register_async(method, path, handler, scoped, streamed);
        self
    }

    /// Register an asynchronous route that reads its request body **as it arrives**.
    ///
    /// The body is not buffered before the handler runs: the frontend dispatches as soon as the
    /// head is complete and the handler pulls chunks from
    /// [`RequestContext::body_stream`](RequestContext::body_stream) — or reads the whole thing with
    /// [`RequestContext::read_body`](RequestContext::read_body). This is what makes an upload that
    /// is larger than the server's held memory possible: the resident set is one read window, one
    /// chunk and the decoder's own window, whatever the body's length.
    ///
    /// What that buys, it also costs, and the costs are the contract:
    ///
    /// - [`RequestContext::body`](RequestContext::body) is **empty** on this route. So are the
    ///   `Json<T>` and `Form<T>` extractors, which read it. Read the body yourself.
    /// - The body must arrive inside `receive_timeout` (counted from the head) and must not
    ///   exceed `max_stream_body_bytes`, which is a transfer ceiling rather than a memory price;
    ///   `Content-Length` over it is refused `413` before the handler is dispatched.
    /// - A body the handler did not finish reading costs the rest of the exchange: on HTTP/1.1 the
    ///   connection closes after the response, because the bytes left cannot be framed as another
    ///   request and guessing is request smuggling. On HTTP/2 the stream carries its own framing,
    ///   so the abandoned tail costs that one stream — `h2` ignores DATA for a stream nobody reads
    ///   and hands its window back — and the connection serves the next stream normally.
    /// - Both frontends stream. The HTTP/2 pump credits the peer as the handler takes chunks
    ///   (`release_capacity`), so a body larger than the 65,535-byte default window arrives whole.
    ///
    /// An app that registers no streaming route keeps the buffered path byte for byte: the loop
    /// checks whether this set is empty before it looks at any head twice.
    pub fn route_stream<F, Args>(mut self, method: Method, path: &str, handler: F) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        self.route_async_scoped(method, path, handler, &[], true);
        self
    }

    /// Register a Tower [`Service`](tower_service::Service) as an Aether route.
    ///
    /// This is an interoperability seam, not a second middleware system: the service becomes
    /// one ordinary route body, so it keeps the dispatch, timeout, panic isolation and
    /// scheduling every route gets. Tower layers (`timeout`, `buffer`, `limit`,
    /// `map_request`, ...) can wrap it, and `on_error` turns the service's error into the
    /// response the client receives.
    ///
    /// The service is cloned per request (Tower's contract), so it must be cheap to clone.
    /// Tower's backpressure is not part of this seam: Aether's dispatch has no `poll_ready`
    /// phase, so the service is called directly; a service that needs capacity management
    /// should do it inside `call`.
    ///
    /// ```rust,no_run
    /// # use aether::prelude::*;
    /// # use tower_service::Service;
    /// # fn example<S>(app: AetherApp, service: S) -> AetherApp
    /// # where
    /// #     S: Service<RequestContext, Response = Response, Error = std::convert::Infallible>
    /// #         + Clone + Send + Sync + 'static,
    /// #     S::Future: Send + 'static,
    /// # {
    /// app.route_service(Method::Get, "/from-tower", service)
    /// # }
    /// ```
    pub fn route_service_with<S, F>(
        mut self,
        method: Method,
        path: &str,
        service: S,
        on_error: F,
    ) -> Self
    where
        S: tower_service::Service<RequestContext, Response = Response>
            + Clone
            + Send
            + Sync
            + 'static,
        S::Future: Send + 'static,
        F: Fn(S::Error) -> Response + Clone + Send + Sync + 'static,
    {
        let entry = HandlerEntry::Async(Arc::new(move |ctx| {
            let mut service = service.clone();
            let on_error = on_error.clone();
            Box::pin(async move {
                match service.call(ctx).await {
                    Ok(response) => response,
                    Err(err) => on_error(err),
                }
            })
        }));
        self.register_entry(method, path, entry, false);
        self
    }

    /// [`route_service_with`](Self::route_service_with) for an infallible service.
    pub fn route_service<S>(self, method: Method, path: &str, service: S) -> Self
    where
        S: tower_service::Service<
                RequestContext,
                Response = Response,
                Error = std::convert::Infallible,
            > + Clone
            + Send
            + Sync
            + 'static,
        S::Future: Send + 'static,
    {
        self.route_service_with(method, path, service, |never| match never {})
    }

    /// Store one already-built route body under a fresh handler id.
    fn register_entry(&mut self, method: Method, path: &str, entry: HandlerEntry, streamed: bool) {
        let id = self.next_id;
        self.next_id += 1;
        self.router.add_route(method, path, id);
        let chain: Vec<MiddlewareEntry> = self.user_middleware.iter().map(Arc::clone).collect();
        self.handlers
            .insert(id, wrap_with_middleware(entry, &chain));
        if streamed {
            self.streaming_routes.insert(id);
        }
    }

    fn register_async<F, Args>(
        &mut self,
        method: Method,
        path: &str,
        handler: F,
        scoped: &[MiddlewareEntry],
        streamed: bool,
    ) where
        F: Handler<Args>,
        Args: 'static,
    {
        let id = self.next_id;
        self.next_id += 1;
        self.router.add_route(method, path, id);
        let mut chain = Vec::with_capacity(self.user_middleware.len() + scoped.len());
        chain.extend(self.user_middleware.iter().map(Arc::clone));
        chain.extend(scoped.iter().map(Arc::clone));
        self.handlers.insert(
            id,
            wrap_with_middleware(HandlerEntry::Async(crate::handler::erase(handler)), &chain),
        );
        if streamed {
            self.streaming_routes.insert(id);
        }
    }

    /// Register a synchronous handler whose chain is the app-wide middleware followed by
    /// `middleware` for **this registration only**.
    ///
    /// A group is the right tool when several routes share a prefix and a guard; this is the
    /// tool for one route. What it does not do is scope by path: the chain is bound to the
    /// registration, so another method on the same path, and a second registration of this one,
    /// are unaffected. `middleware` runs after everything registered with
    /// [`use_middleware`](Self::use_middleware) before this call and obeys the same contract —
    /// calling `next` runs the handler, answering without calling it refuses the request. A
    /// middleware registered app-wide *after* this call does not reach it, exactly as for a
    /// plain route: chains are fixed at registration.
    ///
    /// ```rust,no_run
    /// # use aether::prelude::*;
    /// # fn example(app: AetherApp) -> AetherApp {
    /// app.route_sync_with(
    ///     Method::Get,
    ///     "/admin/stats",
    ///     |req: RequestContext, next: Next| async move {
    ///         if req.header("x-api-key") == Some("secret") {
    ///             next(req).await
    ///         } else {
    ///             Response::status(401, "Unauthorized")
    ///         }
    ///     },
    ///     |_| "stats",
    /// )
    /// # }
    /// ```
    pub fn route_sync_with<F, R, M, Fut, O>(
        mut self,
        method: Method,
        path: &str,
        middleware: M,
        handler: F,
    ) -> Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
        M: Fn(RequestContext, Next) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = O> + Send + 'static,
        O: IntoResponse + Send + 'static,
    {
        self.route_sync_scoped(method, path, handler, &[middleware_entry(middleware)]);
        self
    }

    /// Async counterpart of [`route_sync_with`](Self::route_sync_with): `handler` may be any
    /// [`Handler`], extractors included, and the per-route chain is composed the same way.
    pub fn route_async_with<F, Args, M, Fut, O>(
        mut self,
        method: Method,
        path: &str,
        middleware: M,
        handler: F,
    ) -> Self
    where
        F: Handler<Args>,
        Args: 'static,
        M: Fn(RequestContext, Next) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = O> + Send + 'static,
        O: IntoResponse + Send + 'static,
    {
        self.route_async_scoped(
            method,
            path,
            handler,
            &[middleware_entry(middleware)],
            false,
        );
        self
    }

    /// Register a WebSocket endpoint at `path` (RFC 6455).
    ///
    /// The handler runs after a successful upgrade and owns the connection until it returns;
    /// use [`WebSocket::recv`] and the send methods. Only `GET` requests are upgraded. The
    /// handshake is validated by the framework (method, `Upgrade`, `Connection`, version 13,
    /// and a canonical 16-byte key), and failures are answered with 400 or 426 before the
    /// handler is invoked.
    ///
    /// Middleware registered before this call runs around the upgrade request on the same
    /// execution path an HTTP route uses: it can stamp [`Extensions`](crate::Extensions) the
    /// handler then reads, and its panics and the configured request timeout are mapped to 500
    /// and 504 for the upgrade request too. The upgrade only proceeds when the chain hands the
    /// terminal's `101` back untouched; a middleware that answers with anything else — whether
    /// it refuses before calling `next` (401 for an auth chain) or replaces the answer after
    /// awaiting it — gets that answer sent and no socket is handed over.
    ///
    /// The chain's *shape* is constrained the same way as for an HTTP route, and nothing about a
    /// WebSocket handover loosens it: `next` consumes the [`RequestContext`], which is neither
    /// `Clone` nor constructible outside this crate, so a guard cannot run the terminal twice for
    /// one request. It can run the chain in another task or race it against its own future — in
    /// both cases the rule is unchanged, and the recorded handoff is only honoured if what the
    /// guard finally returns is the terminal's `101`
    /// (`a_middleware_that_forks_the_chain_still_answers_the_upgrade_request`,
    /// `a_middleware_that_abandons_the_chain_future_refuses_the_upgrade`).
    ///
    /// What differs from an HTTP route: the `101` itself is synthesized by the protocol
    /// frontend, so middleware cannot edit the handshake response, and it cannot revoke an
    /// upgrade by mutating headers either, because the validator reads the parsed header store
    /// rather than the public map ([`RequestContext::headers`]). A refusal has to be a returned
    /// response — and a `101` is not a claim a guard can make: a guard that returns
    /// `Response::status(101, ..)` without letting the terminal run is answered
    /// **`500 Internal Server Error`**. The handoff needs the request context the terminal
    /// records, so such a guard performed no protocol transition, and serving its `101` would put
    /// the client into WebSocket framing on a socket this server still parses as HTTP/1.1. The
    /// refusal is one fresh response line, so the headers and body the guard attached to the claim
    /// are dropped with it; it is scoped to this status, not to this path — the core's ordinary
    /// response exit applies the same refusal to any `101` it did not synthesize for a handoff, so a
    /// handler's claim takes the same answer. The refusal covers every informational status: the
    /// request loop writes `100 Continue` straight to the stream before a response exists, so no
    /// `1xx` reaching the exit came from a transition this server performed, and a `103` or an
    /// invented code is answered with `500` instead of framing the client did not ask for
    /// (`a_hand_built_101_from_a_middleware_is_refused_with_500`,
    /// `a_101_without_a_handoff_is_never_served`,
    /// `every_1xx_from_a_handler_is_refused_not_only_101`). `101` is what the framework
    /// synthesizes when it hands a socket over, not a value a middleware can claim. Once the socket
    /// is handed over, the session is not wrapped by anything.
    ///
    /// Two things have to be true before any of that is reached. The request must be **HTTP/1.1**:
    /// `Upgrade` is a 1.1 mechanism (RFC 9110 §6.7) and the `101` line the frontend writes names that
    /// version, so an `HTTP/1.0` upgrade request is refused with a `400` framed as `HTTP/1.0` and no
    /// session starts (`an_http10_upgrade_request_is_refused_instead_of_switching_protocols`). And
    /// under adaptive scheduling the session's reassembly buffers must fit the memory budget: they
    /// live for the whole negotiated connection, so the upgrade re-prices the socket before the
    /// handshake is written and, if the budget cannot cover them, answers `503` with `Retry-After`
    /// and `Connection: close` and closes the socket — refusing after the `101` is not possible
    /// (`websocket_buffers_are_charged_to_the_memory_budget`).
    ///
    /// Chain shapes are settled by the same rule, and the rule is only ever one thing: the client
    /// gets **the response the chain returns**. `next` cannot run twice — it takes the
    /// [`RequestContext`] by value, and that type is neither `Clone` nor constructible outside this
    /// crate, so a second call is a compile error rather than an untested case. `next` *can* be
    /// moved into `tokio::spawn` or raced with `select!`: if the forked chain completes with the
    /// terminal's `101` while the guard answers 202, the client gets 202 and no socket is handed
    /// over (`a_middleware_that_forks_the_chain_still_answers_the_upgrade_request`). A guard that
    /// drops the chain future also gets its own answer served
    /// (`a_middleware_that_abandons_the_chain_future_refuses_the_upgrade`).
    ///
    /// What a refusal does **not** do is cancel work the guard already started. Dropping the
    /// `JoinHandle` of a spawned chain does not abort that task, and a `select!` the guard wins
    /// leaves the chain running to completion: the client has been answered, the socket has not been
    /// handed over, and no session can start — but the forked middleware keeps executing, including
    /// whatever it does next (a query, a write, a log). Authorising the handoff is a decision about
    /// the *response*, not a kill switch for the *task*; a guard that needs the spawned work stopped
    /// has to abort it itself.
    ///
    /// Note for existing apps: WebSocket routes used to run no middleware at all, so an
    /// auth chain that guarded HTTP routes left every `app.ws` route open. Registering the
    /// guard now genuinely guards those routes as well.
    #[cfg(feature = "websocket")]
    pub fn ws<F, Fut>(mut self, path: &str, handler: F) -> Self
    where
        F: Fn(RequestContext, WebSocket<crate::transport::Stream>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.ws_scoped(path, handler, &[], &[]);
        self
    }

    /// [`ws`](Self::ws) that negotiates a subprotocol with the client.
    ///
    /// `protocols` is this route's declaration in **its** preference order (RFC 6455 §4.2.2
    /// leaves the choice to the server). If the client's `Sec-WebSocket-Protocol` offer names
    /// any of them, the first declared name that the client also offered is echoed in the
    /// `101`, whatever order the client listed them in. Only a declared name is ever echoed, so
    /// a client cannot put its own bytes on the response.
    ///
    /// A client that offers no subprotocol gets the plain upgrade. A client that offers some and
    /// matches none gets **`400 Bad Request`** and no session: a client that asked for a
    /// subprotocol is required to fail the connection when the `101` names none, so a `101`
    /// would only relocate that failure. Routes registered with [`ws`](Self::ws) declare
    /// nothing and ignore any offer, which is what every existing route does.
    ///
    /// The session is not told which subprotocol was selected: the handler already knows the
    /// route it serves, and the client's choice is in the request headers the guard chain sees
    /// ([`RequestContext::header`]) if it needs the raw offer.
    #[cfg(feature = "websocket")]
    pub fn ws_subprotocols<F, Fut>(mut self, path: &str, protocols: &[&str], handler: F) -> Self
    where
        F: Fn(RequestContext, WebSocket<crate::transport::Stream>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.ws_scoped(path, handler, &[], protocols);
        self
    }

    /// [`ws`](Self::ws) whose chain is the app-wide middleware followed by `middleware` for this
    /// registration only — the same per-route contract as
    /// [`route_sync_with`](Self::route_sync_with), applied to the upgrade request. A guard that
    /// answers instead of calling `next` gets that answer sent and no socket is handed over.
    #[cfg(feature = "websocket")]
    pub fn ws_with<F, Fut, M, MFut, O>(mut self, path: &str, middleware: M, handler: F) -> Self
    where
        F: Fn(RequestContext, WebSocket<crate::transport::Stream>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
        M: Fn(RequestContext, Next) -> MFut + Send + Sync + 'static,
        MFut: Future<Output = O> + Send + 'static,
        O: IntoResponse + Send + 'static,
    {
        self.ws_scoped(path, handler, &[middleware_entry(middleware)], &[]);
        self
    }

    /// `ws` with the extra middleware a [`RouteGroup`] contributes, in the same order as
    /// [`route_sync_scoped`](Self::route_sync_scoped) composes it: app middleware first, then
    /// group middleware. `protocols` is the route's subprotocol declaration in preference order;
    /// see [`ws_subprotocols`](Self::ws_subprotocols).
    #[cfg(feature = "websocket")]
    pub(crate) fn ws_scoped<F, Fut>(
        &mut self,
        path: &str,
        handler: F,
        scoped: &[MiddlewareEntry],
        protocols: &[&str],
    ) -> &mut Self
    where
        F: Fn(RequestContext, WebSocket<crate::transport::Stream>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let id = self.next_id;
        self.next_id += 1;
        self.router.add_route(Method::Get, path, id);
        let mut chain = Vec::with_capacity(self.user_middleware.len() + scoped.len());
        chain.extend(self.user_middleware.iter().map(Arc::clone));
        chain.extend(scoped.iter().map(Arc::clone));
        self.ws_middleware.insert(id, Arc::new(chain));
        if !protocols.is_empty() {
            self.ws_subprotocols.insert(
                id,
                Arc::new(protocols.iter().map(|name| name.to_string()).collect()),
            );
        }
        let handler = Arc::new(handler);
        self.ws_handlers.insert(
            id,
            Arc::new(move |ctx, socket| {
                let h = Arc::clone(&handler);
                Box::pin(async move { h(ctx, socket).await })
            }),
        );
        self
    }

    /// Route Grouping with common prefix
    pub fn group<F>(mut self, prefix: &str, configure: F) -> Self
    where
        F: FnOnce(&mut RouteGroup),
    {
        {
            let mut group = RouteGroup {
                app: &mut self,
                prefix: prefix.to_string(),
                middleware: Vec::new(),
                state: Arc::new(AppStateContainer::new()),
            };
            configure(&mut group);
        }
        self
    }

    /// Mount a [`Router`] — an independently built sub-application — at `prefix`.
    ///
    /// Its routes land under the prefix, its middleware runs after the app-wide stack, and its
    /// managed values answer for its own routes before the container registered with
    /// [`manage`](Self::manage). A router mounted at `""` or `"/"` is the whole application, which
    /// is how a sub-app written in another crate is served on its own.
    pub fn mount(mut self, prefix: &str, router: Router) -> Self {
        {
            let mut group = RouteGroup {
                app: &mut self,
                prefix: prefix.to_string(),
                middleware: Vec::new(),
                state: Arc::new(AppStateContainer::new()),
            };
            for action in router.actions {
                action(&mut group);
            }
        }
        self
    }

    /// Derive an OpenAPI 3.1 document from the routes registered so far.
    ///
    /// The document is built from the router's own listing, so it describes what the server
    /// actually answers rather than what a description file claims: routes added through a
    /// [`group`](Self::group) or a mounted [`Router`] are already in that table with their
    /// prefixes, a [`static_dir`](Self::static_dir) appears as the `{filepath}` catch-all it
    /// registered as, and a [`ws`](Self::ws) route carries the upgrade statuses instead of `200`.
    ///
    /// What it cannot know is anything the route table does not hold. No handler is consulted, so
    /// the document carries no request or response schema, no media type, and none of the statuses
    /// a guard, a middleware or the handler itself produces. `HEAD` and the generic `OPTIONS`
    /// answer are absent for the same reason: the server gives them without a registration.
    ///
    /// Call it after the routes are registered. The output depends on the table alone, so writing
    /// it to a file in a build step and diffing that file in review is what this is for.
    #[cfg(feature = "openapi")]
    pub fn openapi_spec(&self, title: &str, version: &str) -> aether_openapi::OpenApiSpec {
        let listing = self.router.route_listing();
        let routes: Vec<aether_openapi::RouteDeclaration<'_>> = listing
            .iter()
            .map(|route| aether_openapi::RouteDeclaration {
                method: route.method.as_str(),
                path: &route.path,
                // The upgrade is chosen by the handler behind the registration, not by the
                // method: a WebSocket route is registered as `GET` and answers the handshake.
                #[cfg(feature = "websocket")]
                websocket: self.ws_handlers.contains_key(&route.handler),
                #[cfg(not(feature = "websocket"))]
                websocket: false,
            })
            .collect();
        aether_openapi::OpenApiSpec::from_routes(title, version, &routes)
    }

    /// Register a static byte asset route directly (e.g. css, js, images, icons)
    pub fn static_asset(
        self,
        path: &str,
        content_type: &'static str,
        bytes: &'static [u8],
    ) -> Self {
        self.get(path, move |_| {
            Response::bytes(Bytes::from_static(bytes), content_type)
        })
    }

    /// Register a static file from disk to be served directly on a path.
    ///
    /// The file is read with `tokio::fs` on every request so disk latency never blocks a
    /// runtime worker. A missing or unreadable file returns 404.
    pub fn static_file(self, path: &str, file_path: &'static str) -> Self {
        self.get_async(path, move |req: RequestContext| async move {
            let _ = &req;
            let ext = std::path::Path::new(file_path)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            let mime = aether_http::static_files::mime_from_extension(ext);
            let Ok((body, len)) =
                crate::static_dir::open_file(std::path::Path::new(file_path)).await
            else {
                return Response::status(404, "File Not Found");
            };
            // Streamed, not read: the file's size is what a handler would buffer, and the
            // declared length keeps the connection persistent and lets the client show progress.
            Response::stream_with_length(body, mime, len)
        })
    }

    /// Serve a directory tree under `route_prefix` (e.g. `/assets` -> `./public`).
    ///
    /// Requests are resolved through `safe_resolve_path`, so `..`, encoded traversal,
    /// Windows device names, and alternate data streams cannot escape `root_dir`.
    /// Directory listings are disabled, pre-compressed variants are ignored, and unknown
    /// paths return 404; [`Self::static_dir_with_options`] turns either on.
    pub fn static_dir(self, route_prefix: &str, root_dir: impl Into<std::path::PathBuf>) -> Self {
        self.static_dir_with_cache(route_prefix, root_dir, 3600)
    }

    /// Same as [`Self::static_dir`] with an explicit `max-age` for `Cache-Control`.
    pub fn static_dir_with_cache(
        self,
        route_prefix: &str,
        root_dir: impl Into<std::path::PathBuf>,
        max_age_secs: u32,
    ) -> Self {
        self.static_dir_with_options(
            route_prefix,
            root_dir,
            StaticDirOptions::with_max_age(max_age_secs),
        )
    }

    /// Same as [`Self::static_dir`], with an explicit [`StaticDirOptions`].
    ///
    /// ```rust,no_run
    /// # use aether::prelude::*;
    /// # fn example(app: AetherApp) -> AetherApp {
    /// app.static_dir_with_options(
    ///     "/assets",
    ///     "./public",
    ///     StaticDirOptions { directory_listing: true, precompressed: true, ..Default::default() },
    /// )
    /// # }
    /// ```
    pub fn static_dir_with_options(
        mut self,
        route_prefix: &str,
        root_dir: impl Into<std::path::PathBuf>,
        options: StaticDirOptions,
    ) -> Self {
        self.static_dir_scoped(route_prefix, root_dir, options, &[]);
        self
    }

    /// `static_dir_with_options` with the chain a [`RouteGroup`] contributes, so a tree mounted
    /// inside a group or a mounted [`Router`] is guarded and scoped like the routes beside it.
    pub(crate) fn static_dir_scoped(
        &mut self,
        route_prefix: &str,
        root_dir: impl Into<std::path::PathBuf>,
        options: StaticDirOptions,
        scoped: &[MiddlewareEntry],
    ) -> &mut Self {
        let tree = Arc::new(StaticTree {
            root: Arc::new(root_dir.into()),
            prefix: Arc::from(route_prefix.trim_end_matches('/')),
            options,
        });

        let catch_all = Arc::clone(&tree);
        let route = format!("{}/*filepath", tree.prefix);
        self.route_async_scoped(
            Method::Get,
            &route,
            move |req: RequestContext| {
                let tree = Arc::clone(&catch_all);
                async move {
                    let relative = req.param("filepath").unwrap_or("").to_string();
                    tree.answer(req, relative).await
                }
            },
            scoped,
            false,
        );

        // A catch-all needs at least one character after the prefix, so the root of the tree is
        // the one directory the route above can never reach. It needs a route of its own
        // whenever the tree can answer there: a listing, or the page the operator ships as
        // `index.html`. The index is read once, here, because the route table is fixed from
        // this point on.
        let root_has_index = tree.root.join("index.html").is_file();
        if tree.options.directory_listing || root_has_index {
            // `find` trims trailing slashes, so this registration answers both `/assets` (with
            // a redirect when it lists) and `/assets/`.
            let root_route = if tree.prefix.is_empty() {
                "/".to_string()
            } else {
                tree.prefix.to_string()
            };
            let at_root = Arc::clone(&tree);
            self.route_async_scoped(
                Method::Get,
                &root_route,
                move |req: RequestContext| {
                    let tree = Arc::clone(&at_root);
                    async move { tree.answer(req, String::new()).await }
                },
                scoped,
                false,
            );
        }
        self
    }

    /// Set resource limits for every accepted WebSocket session, including both inactivity
    /// policies: `WebSocketLimits::read_timeout` (120s) and `WebSocketLimits::write_timeout` (10s).
    #[cfg(feature = "websocket")]
    #[must_use]
    pub fn with_websocket_limits(mut self, limits: aether_websocket::WebSocketLimits) -> Self {
        self.websocket_limits = limits;
        self
    }

    /// Serve TLS on the same port as plaintext HTTP/1.1, using an acceptor the application
    /// built (SNI sets, ALPN, reload policy).
    ///
    /// The port is not switched to "https only": a connection whose first bytes are a TLS
    /// record is handed to rustls and every other connection keeps being served as HTTP/1.1,
    /// which is what lets one listener serve `https://` and `http://`. Inside TLS, ALPN decides:
    /// a client that negotiates `h2` is served by the HTTP/2 frontend, one that negotiates
    /// `http/1.1` by this loop. Plaintext HTTP/2 needs [`AetherApp::enable_h2c`] — see
    /// [`crate::transport`]. Call [`AetherApp::require_tls`] to refuse plaintext instead.
    #[cfg(feature = "tls")]
    #[must_use]
    pub fn tls(mut self, acceptor: crate::tls::TlsAcceptor) -> Self {
        self.tls = Some(acceptor);
        self
    }

    /// Serve TLS from a certificate bundle and key on disk (PEM, leaf first).
    ///
    /// Every builder step consumes the app and hands it back, so registration and startup are one
    /// expression — the shape a caller reaches for when the app exists only to be served.
    ///
    /// ```rust,no_run
    /// # use aether::prelude::*;
    /// # fn example() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    /// AetherApp::new()
    ///     .get("/", |_| "hello")
    ///     .enable_security_headers()
    ///     .tls_from_files("cert.pem", "key.pem")?
    ///     .run("0.0.0.0:443")
    /// # }
    /// ```
    #[cfg(feature = "tls")]
    pub fn tls_from_files(
        mut self,
        cert_path: &str,
        key_path: &str,
    ) -> Result<Self, crate::tls::TlsError> {
        let set = crate::tls::TlsCertSet::from_files(cert_path, key_path)?;
        self.tls = Some(crate::tls::TlsAcceptor::new(set)?);
        Ok(self)
    }

    /// Serve TLS from PEM bytes in memory.
    #[cfg(feature = "tls")]
    pub fn tls_from_pem(
        mut self,
        cert_pem: &[u8],
        key_pem: &[u8],
    ) -> Result<Self, crate::tls::TlsError> {
        let set = crate::tls::TlsCertSet::from_pem(cert_pem, key_pem)?;
        self.tls = Some(crate::tls::TlsAcceptor::new(set)?);
        Ok(self)
    }

    /// Refuse connections that arrive as plaintext once TLS is configured. Without an
    /// acceptor this changes nothing: there is no TLS to require.
    #[cfg(feature = "tls")]
    #[must_use]
    pub fn require_tls(mut self, require: bool) -> Self {
        if let Some(acceptor) = &mut self.tls {
            acceptor.set_require_tls(require);
        }
        self
    }

    /// The live TLS acceptor, for reloading certificates while the server runs.
    ///
    /// Cloning is cheap and correct here: the acceptor shares the certificate table through an
    /// `Arc`, so [`crate::tls::TlsAcceptor::replace_certificates`] on this handle changes what
    /// the listening server serves.
    #[cfg(feature = "tls")]
    pub fn tls_acceptor(&self) -> Option<crate::tls::TlsAcceptor> {
        self.tls.clone()
    }

    /// Serve HTTP/2 on a plaintext connection that opens with the `PRI * HTTP/2.0` preface.
    ///
    /// The `h2c` in this name is cleartext HTTP/2 as RFC 9113 §3.3 defines it — *prior
    /// knowledge*, the client arriving with the preface and nothing else. It is not the §3.1
    /// `Upgrade: h2c` token, and this method cannot make that route exist: no request on this
    /// server is ever switched onto HTTP/2 by a header.
    ///
    /// Off by default, and HTTP/2 over TLS does not need it: inside TLS, ALPN chooses. Cleartext
    /// HTTP/2 has no negotiation at all — RFC 9113 §3.3 calls this *prior knowledge*, so the
    /// client is trusted to have learned elsewhere that this port speaks h2. That asymmetry is
    /// why it is an opt-in rather than a sniff-and-serve rule: a connection that starts with the
    /// preface has no HTTP/1 framing left to fall back to if the server reads it the other way.
    ///
    /// A connection served this way goes through the same core as every other one — routing,
    /// guards, compression, CORS, rate limiting, the body and header budgets, the scheduler's
    /// per-stream memory accounting. What it cannot get is a WebSocket upgrade: HTTP/2 has no
    /// Upgrade mechanism (RFC 9113 §8.1), so a WebSocket route answers `400` and the upgrade has
    /// to come over a separate HTTP/1.1 connection, which this port still serves.
    ///
    /// `Upgrade: h2c` is deliberately **not** implemented: RFC 9113 §3.1 deprecates the `h2c`
    /// upgrade token and `HTTP2-Settings` outright, and RFC 7540 §3.2 requires the request that
    /// asked for the upgrade to be answered as an implicitly half-closed stream 1 — a state the
    /// `h2` server does not synthesize.
    ///
    /// What it opens is cleartext HTTP/2, never cleartext in general: on an acceptor that
    /// [`AetherApp::require_tls`] made strict, every plaintext connection is refused whichever
    /// framing it started with, preface included.
    #[cfg(feature = "http2")]
    #[must_use]
    pub fn enable_h2c(mut self) -> Self {
        self.h2c = true;
        self
    }

    /// Start the server, listening on `addr` (for example `127.0.0.1:3000` or `[::1]:3000`).
    pub async fn listen(
        mut self,
        addr: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        apply_listen_addr(&mut self.config, addr)?;
        let config = self.config.clone();
        let server = self.bind_with_config(config).await?;
        server.serve().await
    }

    /// Start the server with a full [`AetherConfig`].
    pub async fn listen_with_config(
        self,
        config: AetherConfig,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let server = self.bind_with_config(config).await?;
        server.serve().await
    }

    /// Build the Tokio runtime this app is configured for (`AetherConfig::workers`, set from
    /// `AETHER_WORKERS` by `AetherConfig::from_env`).
    ///
    /// `listen`, `listen_with_config`, `bind` and `serve` all run on the caller's runtime and
    /// cannot change its worker count; this is the runtime those entry points belong on when the
    /// process owns it. `AETHER_WORKERS=0` parses, so the count is clamped to one rather than
    /// handed to a builder that would reject it.
    pub fn build_runtime(&self) -> std::io::Result<tokio::runtime::Runtime> {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(self.config.workers.max(1))
            .enable_all()
            .build()
    }

    /// Serve on a runtime built from this app's configuration, blocking the current thread.
    ///
    /// This is the only entry point that applies the configured worker count. Calling it from
    /// inside an existing runtime returns an error instead of panicking: a runtime cannot be
    /// nested, and that caller should use [`listen`](Self::listen) instead.
    pub fn run(self, addr: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if tokio::runtime::Handle::try_current().is_ok() {
            return Err(
                "AetherApp::run builds its own runtime; async code should call listen()".into(),
            );
        }
        let runtime = self.build_runtime()?;
        runtime.block_on(self.listen(addr))
    }

    /// Bind the listening socket without accepting connections yet.
    ///
    /// This is the entry point for tests and for applications that need the real bound port
    /// before serving (bind `127.0.0.1:0` and read [`AetherServer::local_addr`]).
    pub async fn bind(
        mut self,
        addr: &str,
    ) -> Result<AetherServer, Box<dyn std::error::Error + Send + Sync>> {
        apply_listen_addr(&mut self.config, addr)?;
        let config = self.config.clone();
        self.bind_with_config(config).await
    }

    /// Bind the listening socket with an explicit configuration.
    pub async fn bind_with_config(
        mut self,
        config: AetherConfig,
    ) -> Result<AetherServer, Box<dyn std::error::Error + Send + Sync>> {
        self.apply_config(config);
        let addr = self.config.listen_addr();

        let listener = match TcpListener::bind(&addr).await {
            Ok(l) => l,
            Err(e) => {
                let mut diag = Diagnostic::new(ErrorCode::E1001ServerStartupFailed, format!("TCP Bind failed: {}", e))
                    .with_context("Address", &addr)
                    .with_hint("Port is already occupied by another running application or requires elevated privileges.")
                    .with_suggestion(port_change_advice(self.config.port));
                for advice in port_holder_advice(self.config.port) {
                    diag = diag.with_suggestion(advice);
                }
                eprintln!("{}", diag.format_terminal(true));
                return Err(Box::new(AetherError::Io(e)));
            }
        };

        let local_addr = listener.local_addr()?;
        Ok(AetherServer {
            app: self,
            listener,
            local_addr,
        })
    }

    /// Apply a configuration object, keeping the derived parser limits in sync.
    ///
    /// `listen_with_config` previously took a config but kept the limits derived from the
    /// config supplied to `with_config`, so body/header limits could silently disagree with
    /// the advertised configuration.
    pub(crate) fn apply_config(&mut self, config: AetherConfig) {
        self.limits = Self::limits_for(&config);
        self.config = config;
    }

    /// Derive the parser/serve limits from a configuration object.
    ///
    /// One place rather than the two it used to have: `with_config` and `apply_config` each
    /// copied a subset of the fields by hand, so a field added to `AetherConfig` could be
    /// silently dropped by one of them and the configured bound would not be the enforced one.
    pub(crate) fn limits_for(config: &AetherConfig) -> ServerLimits {
        ServerLimits {
            max_body_bytes: config.max_body_bytes,
            max_stream_body_bytes: config.max_stream_body_bytes,
            max_header_bytes: config.max_header_bytes,
            max_headers_count: config.max_headers_count,
            max_concurrent_streams: config.max_concurrent_streams,
            request_timeout: config.max_request_time,
            receive_timeout: config.max_receive_time,
            write_timeout: config.max_response_time,
            keep_alive_timeout: config.keep_alive_timeout,
            ..ServerLimits::default()
        }
    }

    /// Enable adaptive tree scheduling: bounded connection admission (503 on
    /// overflow instead of an unbounded blocking wait), per-handler execution
    /// budgets, and the divisible-work driver.
    ///
    /// Opt-in: without this call the serve path is byte-for-byte the default
    /// engine behavior. The connection ceiling is kept in sync with
    /// `ServerLimits::max_connections` regardless of what the resource config says.
    #[cfg(feature = "scheduler")]
    pub fn with_scheduling(self, cfg: aether_scheduler::SchedulingConfig) -> Self {
        self.with_scheduling_resources(cfg, aether_scheduler::ResourceConfig::default())
    }

    /// Enable adaptive scheduling with explicit resource ceilings. See
    /// [`Self::with_scheduling`].
    #[cfg(feature = "scheduler")]
    pub fn with_scheduling_resources(
        mut self,
        cfg: aether_scheduler::SchedulingConfig,
        rcfg: aether_scheduler::ResourceConfig,
    ) -> Self {
        let rcfg = aether_scheduler::ResourceConfig {
            max_connections: self.limits.max_connections,
            ..rcfg
        };
        self.scheduling = Some(crate::scheduling::SchedulingLayer::new(cfg, rcfg));
        self
    }

    /// The scheduling layer, if [`Self::with_scheduling`] was called. Clone it to
    /// drive divisible work from handlers or tests.
    #[must_use]
    #[cfg(feature = "scheduler")]
    pub fn scheduling(&self) -> Option<Arc<crate::scheduling::SchedulingLayer>> {
        self.scheduling.clone()
    }
}

impl Router {
    /// An empty sub-application, ready to be filled and mounted.
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
        }
    }

    /// Run `action` against the mount scope when this router is mounted — the escape hatch for a
    /// registration this type does not name. Everything here is one of these, so anything a
    /// [`RouteGroup`] can do, a router can do.
    pub fn add<F>(&mut self, action: F) -> &mut Self
    where
        F: FnOnce(&mut RouteGroup<'_>) + Send + 'static,
    {
        self.actions.push(Box::new(action));
        self
    }

    /// State for every route this router contributes; see [`RouteGroup::manage`].
    pub fn manage<T: Send + Sync + 'static>(&mut self, state: T) -> &mut Self {
        self.actions.push(Box::new(move |group| {
            group.manage(state);
        }));
        self
    }

    /// A guard around every route registered in this router after this call; see
    /// [`RouteGroup::use_middleware`].
    pub fn use_middleware<F, Fut, R>(&mut self, middleware: F) -> &mut Self
    where
        F: Fn(RequestContext, Next) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = R> + Send + 'static,
        R: IntoResponse + Send + 'static,
    {
        self.actions.push(Box::new(move |group| {
            group.use_middleware(middleware);
        }));
        self
    }

    /// Register a synchronous route under the mount point. See [`RouteGroup::get`].
    pub fn get<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.get(&path, handler);
        }));
        self
    }

    /// Register an asynchronous route under the mount point. See [`RouteGroup::get_async`].
    pub fn get_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.get_async(&path, handler);
        }));
        self
    }

    pub fn post<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.post(&path, handler);
        }));
        self
    }

    pub fn post_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.post_async(&path, handler);
        }));
        self
    }

    pub fn put<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.put(&path, handler);
        }));
        self
    }

    pub fn put_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.put_async(&path, handler);
        }));
        self
    }

    pub fn delete<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.delete(&path, handler);
        }));
        self
    }

    pub fn delete_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.delete_async(&path, handler);
        }));
        self
    }

    pub fn patch<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.patch(&path, handler);
        }));
        self
    }

    pub fn patch_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.patch_async(&path, handler);
        }));
        self
    }

    /// Register a route with an explicit method under the mount point. See
    /// [`RouteGroup::route_sync`].
    pub fn route_sync<F, R>(&mut self, method: Method, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.route_sync(method, &path, handler);
        }));
        self
    }

    /// Register an asynchronous route with an explicit method. See [`RouteGroup::route_async`].
    pub fn route_async<F, Args>(&mut self, method: Method, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.route_async(method, &path, handler);
        }));
        self
    }

    /// A route that reads its request body as it arrives. See [`RouteGroup::route_stream`] and
    /// [`AetherApp::route_stream`] for what streaming costs and buys.
    pub fn route_stream<F, Args>(&mut self, method: Method, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.route_stream(method, &path, handler);
        }));
        self
    }

    /// A WebSocket endpoint under the mount point. See [`RouteGroup::ws`].
    #[cfg(feature = "websocket")]
    pub fn ws<F, Fut>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext, WebSocket<crate::transport::Stream>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let path = path.to_string();
        self.actions.push(Box::new(move |group| {
            group.ws(&path, handler);
        }));
        self
    }

    /// A WebSocket endpoint that negotiates a subprotocol. See [`RouteGroup::ws_subprotocols`].
    #[cfg(feature = "websocket")]
    pub fn ws_subprotocols<F, Fut>(
        &mut self,
        path: &str,
        protocols: &[&str],
        handler: F,
    ) -> &mut Self
    where
        F: Fn(RequestContext, WebSocket<crate::transport::Stream>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let path = path.to_string();
        let protocols: Vec<String> = protocols.iter().map(|name| name.to_string()).collect();
        self.actions.push(Box::new(move |group| {
            let names: Vec<&str> = protocols.iter().map(String::as_str).collect();
            group.ws_subprotocols(&path, &names, handler);
        }));
        self
    }

    /// Serve a directory tree under a path relative to the mount point. See
    /// [`RouteGroup::static_dir`].
    pub fn static_dir(
        &mut self,
        route_prefix: &str,
        root_dir: impl Into<std::path::PathBuf> + Send + 'static,
    ) -> &mut Self {
        let route_prefix = route_prefix.to_string();
        let root_dir = root_dir.into();
        self.actions.push(Box::new(move |group| {
            group.static_dir(&route_prefix, root_dir);
        }));
        self
    }

    /// A nested group inside this router, at a path relative to the mount point. See
    /// [`RouteGroup::group`].
    pub fn group<F>(&mut self, prefix: &str, configure: F) -> &mut Self
    where
        F: FnOnce(&mut RouteGroup<'_>) + Send + 'static,
    {
        let prefix = prefix.to_string();
        self.actions.push(Box::new(move |group| {
            group.group(&prefix, configure);
        }));
        self
    }

    /// Mount another router inside this one, at a path relative to where this router is mounted.
    /// Its routes, guards and state nest inside this router's, exactly as a group nests inside a
    /// group. See [`RouteGroup::mount`].
    pub fn mount(&mut self, prefix: &str, router: Router) -> &mut Self {
        let prefix = prefix.to_string();
        self.actions.push(Box::new(move |group| {
            group.mount(&prefix, router);
        }));
        self
    }
}
