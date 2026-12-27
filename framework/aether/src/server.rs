//! HTTP server: accept loop, per-connection lifecycle, and graceful shutdown.
//!
//! Split out of `app.rs` as part of ARCH-001; `app` re-exports `AetherServer`, so the
//! public path is unchanged.

use aether_core::diagnostic::ServerBanner;
use aether_core::error::AetherError;
use aether_http::method::Method;
use aether_http::response::Response;
use aether_router::trie::RadixRouter;
#[cfg(feature = "websocket")]
use aether_websocket::WebSocket;
use bytes::{Bytes, BytesMut};
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[cfg(feature = "websocket")]
use crate::app::WS_SHUTDOWN_GRACE;
use crate::app::{
    AetherApp, Answered, AppStateContainer, IntoResponse, MiddlewareEntry, Next, Reprice,
    RequestContext, RequestParts, SHED_CLASSIFY_GRACE, answer_receive_timeout, attach_state_entry,
    conn_buffered_charge, discard_after_close, header_store, middleware_entry, parts_from_view,
    refuse_over_budget, reprice_conn_memory, wait_for_shutdown_signal, write_http1_response,
};

use crate::handler::Handler;
use crate::scheduling::{CONN_BASE_MEMORY, CONN_BUF_INITIAL_CAPACITY, WRITE_BUF_INITIAL_CAPACITY};
use crate::static_dir::StaticDirOptions;

/// A bound Aether server that has not started accepting connections yet.
pub struct AetherServer {
    pub(crate) app: AetherApp,
    pub(crate) listener: TcpListener,
    pub(crate) local_addr: SocketAddr,
}

impl AetherServer {
    /// The address the kernel actually assigned (useful with port `0` in tests).
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Serve until `Ctrl+C` (all platforms) or `SIGTERM` (Unix), then drain in-flight requests.
    pub async fn serve(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.serve_with_shutdown(wait_for_shutdown_signal()).await
    }

    /// Serve until `shutdown` resolves, then drain in-flight requests and release the socket.
    ///
    /// The shutdown future is polled on its own task, so it may be a signal listener, a
    /// channel receiver, or any other `Send` future. Once it resolves, the listener is
    /// dropped immediately (new connections are refused) and existing connections are given
    /// up to `min(keep_alive_timeout, 30s)` to finish.
    pub async fn serve_with_shutdown<F>(
        self,
        shutdown: F,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        crate::fn_profile::start_periodic_dumper();
        let AetherServer {
            app,
            listener,
            local_addr,
        } = self;
        #[cfg(feature = "websocket")]
        let routes_count = app.handlers.len() + app.ws_handlers.len();
        #[cfg(not(feature = "websocket"))]
        let routes_count = app.handlers.len();
        // What the runtime actually has, not what was asked for: the worker count can only be
        // applied by an entry point that builds the runtime itself (`AetherApp::run`). An app
        // served on the caller's runtime has whatever count that runtime was built with.
        let workers_active = tokio::runtime::Handle::try_current()
            .map_or(0, |handle| handle.metrics().num_workers());
        // A wildcard bind (`0.0.0.0`/`::`) is what the socket needs, not what a person can
        // open: print the loopback address for the same port instead. The bind itself is
        // unchanged, so a deployment still listens on every interface.
        let shown_addr = if local_addr.ip().is_unspecified() {
            let host = if local_addr.is_ipv6() {
                "[::1]"
            } else {
                "127.0.0.1"
            };
            format!("{host}:{}", local_addr.port())
        } else {
            local_addr.to_string()
        };
        let banner = ServerBanner {
            env: if app.config.is_production() {
                "production"
            } else {
                "development"
            },
            // The scheme the port actually answers, not the one the operator wishes it had: with
            // TLS configured the same listener also still serves plaintext, which the
            // `+ plaintext` below makes visible rather than hidden - unless `require_tls` is set,
            // in which case every cleartext connection is refused and the banner must not imply
            // otherwise.
            #[cfg(feature = "tls")]
            address: match app.tls {
                Some(ref acceptor) if acceptor.requires_tls() => {
                    format!("https://{shown_addr} (tls required)")
                }
                Some(_) => format!("https://{shown_addr} (+ plaintext http)"),
                None => format!("http://{shown_addr}"),
            },
            #[cfg(not(feature = "tls"))]
            address: format!("http://{shown_addr}"),
            routes_count,
            workers: workers_active,
        };
        println!("{}", banner.render());
        if workers_active != app.config.workers {
            println!(
                "note: {workers_active} Tokio workers active, but workers={} is configured — \
                 the worker count is applied by AetherApp::run, not on a runtime built by the caller",
                app.config.workers
            );
        }

        let limits = Arc::new(app.limits);
        #[cfg(feature = "websocket")]
        let ws_limits = app.websocket_limits;
        let logger = Arc::new(app.logger);
        let layer = app.scheduling.clone();
        // TLS is per-connection state, not per-listener: the same port answers plaintext
        // HTTP/1.1, TLS/HTTP-1.1 and TLS/HTTP-2, so the acceptor travels into each connection
        // task and decides nothing until the first bytes arrive.
        #[cfg(feature = "tls")]
        let tls = app.tls.clone();
        // Cleartext HTTP/2 is a per-connection decision too: the same port keeps serving HTTP/1.1
        // to every connection that does not open with the preface, so this is only a yes/no on
        // what a `PRI * HTTP/2.0` greeting earns.
        #[cfg(feature = "http2")]
        let h2c = app.h2c;
        // `OPTIONS *` asks about the server rather than a path, so its `Allow` value is the
        // union of every route's methods. HEAD is listed only when a non-WebSocket GET route
        // exists: the serving core answers HEAD from the GET handler, while a WebSocket route
        // refuses every non-GET with 405 before the handler can run.
        let mut server_methods = 0u64;
        let mut head_served = false;
        #[cfg(feature = "websocket")]
        let is_ws_route = |id: &u32| app.ws_handlers.contains_key(id);
        #[cfg(not(feature = "websocket"))]
        let is_ws_route = |_id: &u32| false;
        app.router.for_each_route(|method, handler_id| {
            server_methods |= method.bitmask();
            if method == Method::Get && !is_ws_route(&handler_id) {
                head_served = true;
            }
        });
        let server_allow = RadixRouter::allow_header_for_target(server_methods, head_served);
        // The protocol-independent serving state. HTTP/1.1 and HTTP/2 both call
        // into this, so a request gets the same routing, guards and post-processing
        // whichever protocol carried it.
        let core = Arc::new(crate::serve::ServiceCore {
            router: app.router,
            handlers: app.handlers,
            streaming_routes: app.streaming_routes,
            #[cfg(feature = "websocket")]
            ws_handlers: app.ws_handlers,
            #[cfg(feature = "websocket")]
            ws_middleware: app.ws_middleware,
            #[cfg(feature = "websocket")]
            ws_subprotocols: app.ws_subprotocols,
            state: Arc::new(app.state),
            limits: Arc::clone(&limits),
            cors: app.cors.map(Arc::new),
            #[cfg(feature = "compression")]
            compression: app.compression.map(Arc::new),
            security: app.security.map(Arc::new),
            host_validation: app.host_validation.map(Arc::new),
            trusted_proxies: app.trusted_proxies.clone(),
            rate_limit: app.rate_limit.clone(),
            #[cfg(feature = "security")]
            csrf: app.csrf.clone(),
            logger: Arc::clone(&logger),
            request_id: app.config.x_request_id,
            server_allow,
            scheduling: app.scheduling.clone(),
            #[cfg(feature = "websocket")]
            websocket_limits: ws_limits,
        });
        // With the scheduling layer active, connection admission is its job
        // (bounded queue + 503 overflow); the semaphore stays as the plain
        // blocking limiter only on the default path.
        let conn_semaphore = Arc::new(tokio::sync::Semaphore::new(if layer.is_some() {
            1 << 30
        } else {
            limits.max_connections
        }));
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);

        tokio::spawn(async move {
            shutdown.await;
            let _ = shutdown_tx.send(true);
        });

        // Track connection tasks so shutdown can actually wait for them. The previous code
        // dropped the semaphore and printed "Graceful shutdown complete" while every spawned
        // request was still running.
        let mut connections: tokio::task::JoinSet<()> = tokio::task::JoinSet::new();

        // حلقة استقبال اتصالات الـ TCP مع تقييد عدد الاتصالات المتزامنة (Semaphore Connection Limit)
        loop {
            // Reap finished connection tasks so the JoinSet does not grow without bound.
            while connections.try_join_next().is_some() {}

            if *shutdown_rx.borrow() {
                eprintln!("⚡ Shutdown requested, no longer accepting connections.");
                break;
            }

            let permit = tokio::select! {
                biased;
                _ = shutdown_rx.changed() => break,
                p = conn_semaphore.clone().acquire_owned() => match p {
                    Ok(p) => p,
                    Err(_) => break,
                },
            };

            let (tcp, peer) = tokio::select! {
                biased;
                _ = shutdown_rx.changed() => break,
                r = listener.accept() => match r {
                    Ok(pair) => pair,
                    Err(e) => {
                        eprintln!("Accept error: {}", e);
                        // Resource-exhaustion accept errors (descriptor limits, the
                        // Windows connection-aborted queue) would otherwise turn the
                        // accept loop into a busy spin that steals CPU from every
                        // in-flight handler. A short pause bounds the retry rate;
                        // one-off transient errors still recover on the next pass.
                        tokio::time::sleep(Duration::from_millis(10)).await;
                        continue;
                    }
                },
            };
            // Small responses are latency-bound, not bandwidth-bound: without TCP_NODELAY
            // Nagle can hold a short head/body write for an ACK. Every studied server arm
            // does the same on its accepted sockets; failure is not fatal (the socket works,
            // just with the kernel default).
            let _ = tcp.set_nodelay(true);
            let limits_clone = Arc::clone(&limits);
            #[cfg(feature = "websocket")]
            let logger_clone = Arc::clone(&logger);
            // One clone per connection of the whole shared serving state: the HTTP/1.1 loop
            // and the HTTP/2 frontend call the same `ServiceCore`, so routing, security and
            // dispatch cannot diverge between protocols.
            let core = Arc::clone(&core);
            let mut conn_shutdown = shutdown_rx.clone();
            let sched_conn = layer.clone();
            #[cfg(feature = "tls")]
            let tls_conn = tls.clone();

            // معالجة كل مقبس (Socket Connection) بشكل غير متزامن داخل Tokio Task مستقلة
            connections.spawn(async move {
                let _permit = permit; // تصريح الـ RAII يتحرر تلقائياً عند إغلاق الاتصال
                // Adaptive scheduling: connection admission with a bounded queue.
                // Overflow/timeout gets a protocol-valid 503 before any state exists.
                // Admission comes *before* the transport is established on purpose: the
                // connection's `CONN_BASE_MEMORY` registration is what bounds how many sockets
                // may exist, so a socket that has not spoken yet still has to be counted.
                let mut conn_guard = if let Some(l) = &sched_conn {
                    // Charge the socket's overhead, not the largest body it could ever
                    // buffer; the bytes actually read are charged as they arrive.
                    match l.admit(crate::scheduling::NewJob::connection(CONN_BASE_MEMORY)).await {
                        Ok(g) => Some(g),
                        Err(_) => {
                            // What this connection *is* is decided by its first bytes, not by
                            // the port. Shedding has to know that too: a `503` in plaintext
                            // would be garbage to a client mid-ClientHello. So classify (a peek
                            // costs nothing) and answer only a connection already known to be
                            // HTTP/1.x; every other one is closed, because completing a TLS
                            // handshake in order to refuse a client is exactly the work that
                            // overload shedding exists to avoid. The wait is the shed grace,
                            // not the session deadline: these tasks are uncapped.
                            #[cfg(feature = "tls")]
                            let plaintext_allowed = !tls_conn
                                .as_ref()
                                .is_some_and(|acceptor| acceptor.requires_tls());
                            #[cfg(not(feature = "tls"))]
                            let plaintext_allowed = true;
                            let plaintext = matches!(
                                tokio::time::timeout(
                                    limits_clone.read_timeout.min(SHED_CLASSIFY_GRACE),
                                    crate::transport::classify(&tcp),
                                )
                                .await,
                                Ok(Ok(crate::transport::Greeting::Http1))
                            ) && plaintext_allowed;
                            if plaintext {
                                let mut stream = tcp;
                                let mut r = Response::status(503, "Service Unavailable");
                                r.headers.push(("Retry-After", "1".into()));
                                r.headers.push(("Connection", "close".into()));
                                let mut rej_buf = BytesMut::new();
                                r.write_http1_to(&mut rej_buf);
                                // Bound the rejection write: a client that opens the socket but
                                // never reads would otherwise pin this task and its concurrency
                                // permit forever, exhausting the connection budget.
                                let _ = tokio::time::timeout(
                                    limits_clone.write_timeout,
                                    stream.write_all(&rej_buf),
                                )
                                .await;
                                // The client's request bytes are still unread in the receive
                                // buffer here. Closing without a graceful FIN makes Windows
                                // send an RST, which discards the just-written 503 — shutdown
                                // flushes the response and closes cleanly instead, and the
                                // leftovers are then discarded because a byte that lands after
                                // the FIN draws the same RST (measured 2026-11-13, os error
                                // 10053). The discard is bounded by the shed grace, not the
                                // session deadline: this class of task is uncapped by the
                                // scheduler and has to stay cheap. The FIN itself needs no
                                // deadline: this socket is still a raw `TcpStream`, whose
                                // shutdown is one syscall that queues the FIN and returns,
                                // unlike the TLS transports the other close paths carry.
                                let _ = stream.shutdown().await;
                                let mut discard_buf = [0u8; 8192];
                                discard_after_close(
                                    &mut stream,
                                    &mut discard_buf,
                                    limits_clone.read_timeout.min(SHED_CLASSIFY_GRACE),
                                )
                                .await;
                            }
                            // TLS, h2c, silent, or plaintext-on-a-tls-only-port: dropping the
                            // socket closes it. `establish` would have shut down gracefully, and
                            // a shed connection has no response the client is still reading.
                            return;
                        }
                    }
                } else {
                    None
                };
                // The same port answers plaintext HTTP/1.1, TLS, and — with `enable_h2c` — a
                // plaintext HTTP/2 preface; the first bytes pick which.
                #[cfg(not(feature = "http2"))]
                let h2c = false;
                let established = {
                    let _scope =
                        crate::fn_profile::enter(crate::fn_profile::Site::Transport);
                    crate::transport::establish(
                        tcp,
                        #[cfg(feature = "tls")]
                        tls_conn.as_ref(),
                        limits_clone.read_timeout,
                        limits_clone.tls_handshake_timeout,
                        h2c,
                    )
                    .await
                };
                let (mut stream, frontend) = match established {
                    Ok(ok) => ok,
                    Err(_) => {
                        // A connection that went away before it could be served is finished,
                        // not leaked: say so, or the scheduler keeps charging a socket that is
                        // already closed.
                        if let Some(g) = conn_guard.take() {
                            g.complete();
                        }
                        return;
                    }
                };
                // The transport decided the framing once, from the bytes that actually arrived:
                // ALPN inside TLS, the preface plus the operator's h2c opt-in on a plaintext
                // socket. Asking the stream afterwards is not a fallback but a wrong answer — a
                // plaintext connection has no ALPN to report, so HTTP/2 over cleartext could only
                // ever read as HTTP/1. Handing an `h2` session to the HTTP/1 framing loop would
                // answer a valid multiplexed connection with bytes neither side can parse, so the
                // frontend is picked before any byte of the first request is read.
                #[cfg(not(feature = "http2"))]
                let _ = frontend;
                #[cfg(feature = "http2")]
                if frontend == crate::transport::Frontend::Http2 {
                    let conn_job = conn_guard.as_ref().map(|g| g.id());
                    crate::http2::serve(stream, core, peer, conn_job, conn_shutdown.clone()).await;
                    // The connection finished: served, timed out, or closed by the peer. Same
                    // accounting rule as the HTTP/1 loop's exit — a job that ended on its own
                    // terms completes rather than cancels.
                    if let Some(g) = conn_guard.take() {
                        g.complete();
                    }
                    return;
                }
                let mut conn_buf = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
                // Carries the in-flight `Transfer-Encoding: chunked` body between reads so a
                // body arriving in pieces is decoded once instead of re-decoded from the
                // start after every read.
                let mut chunked_body = aether_http::parser::ChunkedBodyDecoder::new();
                let mut temp_buf = [0u8; 8192];
                let mut write_buf = BytesMut::with_capacity(WRITE_BUF_INITIAL_CAPACITY);
                // Wall-clock start of the request currently being received. The per-read
                // timeout alone lets a client trickle one byte per interval forever; this
                // bounds the whole receive phase with the configured receive timeout.
                let mut recv_started: Option<Instant> = None;
                let mut served_any = false;
                // Whether the `HTTP/1.1 100 Continue` interim response has been emitted for
                // the buffered path's request currently being received: that head loop reads
                // the same head again after every socket read, so it needs a latch.
                // Reset with every completed request, so a pipelined `Expect` still earns its
                // own interim response.
                // so a pipelined `Expect` still earns its own interim response.
                let mut continue_sent = false;
                // The connection's memory registration, tracked beside `conn_buf` and kept
                // equal to `CONN_BASE_MEMORY` + buffered bytes. See `reprice_conn_memory`.
                let mut conn_charged = CONN_BASE_MEMORY;

                loop {
                    // 1. محاولة تحليل أي بيانات مكتملة متبقية في البافر التراكمي (دعم Pipelining و Keep-Alive الفوري)
                    loop {
                        if conn_buf.is_empty() {
                            break;
                        }

                        // A route registered with `route_stream` is served from its head: the body
                        // arrives while the handler runs, so the buffered parser is never asked
                        // for the whole thing. An app with no streaming route pays one empty-set
                        // check; one that has any pays one extra head parse per request, which is
                        // why the gate is the set and not the parse.
                        let streamed = if core.has_streaming_routes() {
                            crate::fn_profile::timed(crate::fn_profile::Site::ParseHead, || {
                                aether_http::parser::parse_request_head(&conn_buf, &limits_clone)
                            })
                                .ok()
                                .flatten()
                                .filter(|head| core.streams_route(head.view.method, head.view.path))
                                .map(|head| {
                                    let (request_body, writer) = crate::request_body::lane();
                                    let (parts, _) = crate::fn_profile::timed(
                                        crate::fn_profile::Site::BuildParts,
                                        || parts_from_view(
                                        &head.view,
                                        Bytes::new(),
                                        Some(request_body),
                                        peer,
                                        ),
                                    );
                                    let version = if head.view.version_minor == 0 {
                                        crate::serve::Version::Http10
                                    } else {
                                        crate::serve::Version::Http11
                                    };
                                    (
                                        parts,
                                        head.framing,
                                        head.header_len,
                                        writer,
                                        head.view.method,
                                        version,
                                    )
                                })
                        } else {
                            None
                        };
                        if let Some((parts, framing, header_len, writer, method, version)) = streamed
                        {
                            // A declared length over the streaming ceiling is refused before
                            // dispatch. The handler exists for bodies that large, so telling it
                            // afterwards would only mean the refuse path had already paid for a
                            // body it never allows.
                            if let aether_http::parser::BodyFraming::ContentLength(len) = framing
                                && len > limits_clone.max_stream_body_bytes
                            {
                                let mut refusal = Response::status(
                                    413,
                                    aether_http::response::canonical_reason(413),
                                );
                                refusal.headers.push(("Connection", "close".into()));
                                write_buf.clear();
                                refusal.write_http1_to(&mut write_buf);
                                let _ = tokio::time::timeout(
                                    limits_clone.write_timeout,
                                    stream.write_all(&write_buf),
                                )
                                .await;
                                let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                discard_after_close(
                                    &mut stream,
                                    &mut temp_buf,
                                    limits_clone.read_timeout,
                                )
                                .await;
                                if let Some(g) = conn_guard.take() {
                                    g.complete();
                                }
                                return;
                            }
                            // RFC 9112 §9.3.3: answer the expectation before the handler runs,
                            // for the same reason the buffered path does — the client is paused
                            // and the handler is about to become the one waiting on it. The
                            // pending check is the buffered path's `Ok(None)`: a head plus a body
                            // that already arrived in full owes no interim answer on either path.
                            // No latch is needed here, unlike the buffered path: this branch
                            // splits the head off before the pump below, so one head is
                            // examined exactly once and the interim decision cannot repeat.
                            if aether_http::parser::awaits_100_continue(&conn_buf, &limits_clone)
                                && aether_http::parser::body_is_pending(
                                    &conn_buf,
                                    header_len,
                                    framing,
                                )
                                && tokio::time::timeout(
                                    limits_clone.write_timeout,
                                    stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n"),
                                )
                                .await
                                .map_or(true, |r| r.is_err())
                            {
                                return;
                            }
                            // Everything left in `conn_buf` is body, and how much of it is framed
                            // is the pump's decision, not this loop's.
                            let _ = conn_buf.split_to(header_len);
                            let deadline = Instant::now() + limits_clone.receive_timeout;
                            let mut pump = crate::body_pump::Http1Body::new(
                                &mut stream,
                                &mut conn_buf,
                                writer,
                                framing,
                                &limits_clone,
                                deadline,
                                &conn_guard,
                                &mut conn_charged,
                            );
                            let outcome = core
                                .serve(
                                    crate::serve::Head {
                                        parts,
                                        version,
                                        peer,
                                        // A streaming route is an HTTP handler, not a
                                        // WebSocket one: an upgrade from here has no route to
                                        // belong to.
                                        allows_upgrade: false,
                                    },
                                    &mut pump,
                                )
                                .await;
                            // The handler answered before it read the whole body. What the peer
                            // already sent can still be settled without touching the socket;
                            // what cannot is a body this connection may not carry past the
                            // response, because the leftovers cannot be framed as another
                            // request (RFC 9112 §6.3).
                            let reusable = pump.settle();
                            drop(pump);
                            match outcome {
                                crate::serve::ServeOutcome::ClientGone => {
                                    let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                    return;
                                }
                                crate::serve::ServeOutcome::Response {
                                    response,
                                    close_after_response,
                                } => {
                                    let close = close_after_response || !reusable;
                                    match write_http1_response(
                                        &mut stream,
                                        &conn_buf,
                                        &mut write_buf,
                                        &conn_guard,
                                        &mut conn_charged,
                                        &limits_clone,
                                        version,
                                        method,
                                        response,
                                        close,
                                    )
                                    .await
                                    {
                                        None => return,
                                        Some(Answered::Close) => {
                                            if let Some(g) = conn_guard.take() {
                                                g.complete();
                                            }
                                            // Response, then FIN, then a bounded discard: closing
                                            // over bytes this side never read makes Windows reset
                                            // the connection and destroy the answer the client is
                                            // still reading (see `refuse_over_budget`).
                                            let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                            discard_after_close(
                                                &mut stream,
                                                &mut temp_buf,
                                                limits_clone.read_timeout,
                                            )
                                            .await;
                                            return;
                                        }
                                        Some(Answered::KeepAlive) => {}
                                    }
                                }
                                #[cfg(feature = "websocket")]
                                crate::serve::ServeOutcome::WebSocketUpgrade { .. } => {
                                    // Unreachable by construction: `streams_route` matched a
                                    // route in `streaming_routes`, and a WebSocket registration
                                    // never enters that set. Answering a 101 here would hand a
                                    // raw stream to a handler registered for HTTP.
                                    let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                    return;
                                }
                            }
                            // The pump's decoder belongs to the body it just read; the buffered
                            // parser must not resume from a state it never drove.
                            chunked_body = aether_http::parser::ChunkedBodyDecoder::new();
                            if conn_buf.is_empty()
                                && conn_buf.capacity() > 2 * CONN_BUF_INITIAL_CAPACITY
                            {
                                conn_buf = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
                            }
                            if let Reprice::Updated(value) = reprice_conn_memory(
                                &conn_guard,
                                conn_charged,
                                conn_buffered_charge(&conn_buf, &write_buf),
                                0,
                            ) {
                                conn_charged = value;
                            }
                            served_any = true;
                            continue_sent = false;
                            recv_started = if conn_buf.is_empty() {
                                None
                            } else {
                                Some(Instant::now())
                            };
                            continue;
                        }

                        let parse_result = match crate::fn_profile::timed(
                            crate::fn_profile::Site::ParseHead,
                            || {
                                aether_http::parser::parse_request_incremental(
                                    &conn_buf,
                                    &limits_clone,
                                    &mut chunked_body,
                                )
                            },
                        ) {
                            Ok(Some((req, owned_body, consumed))) => {
                                let raw_uri = req.raw_uri.to_string();
                                let path = req.path.to_string();
                                let query_str = req.query_str.map(|s| s.to_string());
                                let method = req.method;
                                let version_minor = req.version_minor;
                                let header_multi = header_store(&req.headers);
                                // The framed body is a slice of the request block, so only
                                // its offset is recorded here: the borrow of the connection
                                // buffer ends with this arm, and the caller splits the block
                                // once and shares the bytes instead of copying them. A
                                // chunked body is already an owned decoded buffer.
                                let framed_range = (owned_body.is_none() && !req.body.is_empty())
                                    .then(|| {
                                        let offset =
                                            req.body.as_ptr() as usize - conn_buf.as_ptr() as usize;
                                        offset..offset + req.body.len()
                                    });
                                Ok(Some((
                                    raw_uri,
                                    path,
                                    query_str,
                                    method,
                                    version_minor,
                                    header_multi,
                                    owned_body,
                                    framed_range,
                                    consumed,
                                )))
                            }
                            Ok(None) => Ok(None),
                            Err(err) => Err(err),
                        };

                        match parse_result {
                            Ok(Some((
                                raw_uri,
                                path_str,
                                query_str,
                                method_enum,
                                version_minor,
                                header_multi,
                                owned_body,
                                framed_range,
                                consumed,
                            ))) => {
                                // Split the request off the connection buffer once, here,
                                // rather than after the response. The framed body is then a
                                // shared slice of that block: it keeps the block alive for
                                // exactly as long as the handler keeps the body, the same
                                // window the copied `Bytes` lived, with no copy.
                                let request_block = conn_buf.split_to(consumed);
                                let body_bytes = match owned_body {
                                    Some(decoded) => Bytes::from(decoded),
                                    None => match framed_range {
                                        Some(range) => request_block.freeze().slice(range),
                                        None => Bytes::new(),
                                    },
                                };
                                let (request_serial, req_id_str) = crate::app::next_request_id(core.request_id);
                                // The path moves into the parts the router and the handler read.
                                // The WebSocket upgrade's access-log line is the one reader after
                                // that move, so its copy is taken only when logging is on; a
                                // logged server pays the same one copy it always did.
                                #[cfg(feature = "websocket")]
                                let log_path =
                                    crate::serve::log_path_copy(logger_clone.enabled, &path_str);
                                let parts = RequestParts {
                                    raw_uri: raw_uri.into(),
                                    path: path_str.into(),
                                    query_str,
                                    method: method_enum,
                                    param_map: Vec::new(),
                                    header_multi,
                                    body: body_bytes,
                                    body_stream: None,
                                    request_id: req_id_str.into(),
                                    request_serial,
                                    peer_addr: Some(peer),
                                    extensions: crate::extensions::Extensions::new(),
                                };
                                let version = match version_minor {
                                    0 => crate::serve::Version::Http10,
                                    _ => crate::serve::Version::Http11,
                                };
                                // A request with the client's own bytes already behind it was
                                // not the last thing to arrive: those bytes are the answer, so
                                // the peer is alive and reading ahead would only re-buffer what
                                // is already buffered.
                                // The request block is already split off, so anything left
                                // in the buffer is pipelined data: the peer has proven it is
                                // alive and reading ahead would only re-buffer what is
                                // already buffered.
                                let mut watch = if conn_buf.is_empty() {
                                    crate::serve::ReadAheadWatch::on(&mut stream, &mut conn_buf)
                                } else {
                                    crate::serve::ReadAheadWatch::disarmed()
                                };
                                let outcome = core
                                    .serve(
                                        crate::serve::Head {
                                            parts,
                                            version,
                                            peer,
                                            // `Upgrade` is an HTTP/1.1 mechanism (RFC 9110 §6.7): a
                                            // 1.0 request carries no version this server is willing
                                            // to switch to, and the handshake the upgrade path writes
                                            // is a hardcoded `HTTP/1.1 101` status line. Accepting
                                            // here would hand a 1.0 client a response naming a version
                                            // it never sent, on a connection it expects to close.
                                            allows_upgrade: version == crate::serve::Version::Http11,
                                        },
                                        &mut watch,
                                    )
                                    .await;
                                match outcome {
                                    crate::serve::ServeOutcome::ClientGone => {
                                        // The handler was cancelled because the peer closed or
                                        // reset its side. No answer can be read and no further
                                        // request can arrive; the connection job is left for
                                        // `Drop`, exactly like the failed-write exits below.
                                        let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                        return;
                                    }
                                    crate::serve::ServeOutcome::Response {
                                        response,
                                        close_after_response,
                                    } => {
                                        match write_http1_response(
                                            &mut stream,
                                            &conn_buf,
                                            &mut write_buf,
                                            &conn_guard,
                                            &mut conn_charged,
                                            &limits_clone,
                                            version,
                                            method_enum,
                                            response,
                                            close_after_response,
                                        )
                                        .await
                                        {
                                            // The socket failed mid-write: a keep-alive loop on it
                                            // would silently swallow the next response.
                                            None => return,
                                            Some(Answered::Close) => {
                                                // The connection finished its negotiated life;
                                                // count it complete before leaving the task.
                                                if let Some(g) = conn_guard.take() {
                                                    g.complete();
                                                }
                                                // Graceful FIN: pipelined bytes may still sit unread
                                                // in the receive buffer, and a bare close would make
                                                // Windows RST and discard the response just written.
                                                // The FIN alone does not cover a tail still on the
                                                // wire: a byte that lands after it draws the same
                                                // RST, measured 2026-11-12 as the client losing the
                                                // response with os error 10053, so the leftovers are
                                                // discarded the same way the refusal paths do it.
                                                let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                                discard_after_close(
                                                    &mut stream,
                                                    &mut temp_buf,
                                                    limits_clone.read_timeout,
                                                )
                                                .await;
                                                return;
                                            }
                                            Some(Answered::KeepAlive) => {}
                                        }
                                    }
                                    #[cfg(feature = "websocket")]
                                    crate::serve::ServeOutcome::WebSocketUpgrade {
                                        accept,
                                        ctx,
                                        handler,
                                        ws_memory,
                                        protocol,
                                        #[cfg(feature = "compression")]
                                        extension,
                                        #[cfg(feature = "compression")]
                                        deflate,
                                    } => {
                                        // A WS session keeps its reassembly buffers for the
                                        // whole negotiated life, an order of magnitude above
                                        // the HTTP charge. Re-pricing before the 101 is what
                                        // keeps the budget enforceable: once the protocol has
                                        // switched there is no HTTP status left to refuse
                                        // with, so a socket that cannot be covered must not
                                        // be upgraded at all.
                                        if let Reprice::OverBudget = reprice_conn_memory(
                                            &conn_guard,
                                            conn_charged,
                                            conn_buffered_charge(&conn_buf, &write_buf),
                                            ws_memory,
                                        ) {
                                            let mut r = Response::status(503, "Service Unavailable");
                                            r.headers.push(("Retry-After", "1".into()));
                                            // The refusal is the last word on this socket: no
                                            // upgrade happened, so there is no framing to keep,
                                            // and a client that reused the connection would parse
                                            // its next request as WebSocket frames.
                                            r.headers.push(("Connection", "close".into()));
                                            let mut rej_buf = BytesMut::new();
                                            r.write_http1_to_for_request_version(
                                                &mut rej_buf,
                                                version.minor(),
                                                true,
                                            );
                                            let _ = tokio::time::timeout(
                                                limits_clone.write_timeout,
                                                stream.write_all(&rej_buf),
                                            )
                                            .await;
                                            let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                            // A 503 we wrote and closed on is a completed
                                            // connection, exactly like the 400/413/431 rejections
                                            // below: leaving the guard here tallied the same
                                            // refusal under two different counters.
                                            if let Some(g) = conn_guard.take() {
                                                g.complete();
                                            }
                                            // The upgrade head that drew this refusal is still
                                            // unread; closing over it resets the connection and the
                                            // client loses the 503 (measured 2026-11-13, os error
                                            // 10053). Response, FIN, then a bounded discard.
                                            discard_after_close(
                                                &mut stream,
                                                &mut temp_buf,
                                                limits_clone.read_timeout,
                                            )
                                            .await;
                                            return;
                                        }
                                        // RFC 6455 §4.2.2 only allows the response to name a
                                        // subprotocol the client offered, and the core already
                                        // picked one from the route's own declaration — so this
                                        // line never carries client bytes.
                                        let protocol_line = match &protocol {
                                            Some(name) => {
                                                format!("Sec-WebSocket-Protocol: {name}\r\n")
                                            }
                                            None => String::new(),
                                        };
                                        // Only a value the negotiator produced, never client
                                        // bytes: the offer was parsed and the parameters are
                                        // ones the implementation honors.
                                        #[cfg(feature = "compression")]
                                        let extension_line = match &extension {
                                            Some(value) => format!(
                                                "Sec-WebSocket-Extensions: {value}\r\n"
                                            ),
                                            None => String::new(),
                                        };
                                        #[cfg(not(feature = "compression"))]
                                        let extension_line = String::new();
                                        let handshake = format!(
                                            "HTTP/1.1 101 Switching Protocols\r\n\
                                             Upgrade: websocket\r\n\
                                             Connection: Upgrade\r\n\
                                             Sec-WebSocket-Accept: {accept}\r\n\
                                             {protocol_line}\
                                             {extension_line}\r\n"
                                        );
                                        let handshake_write = async {
                                            stream.write_all(handshake.as_bytes()).await?;
                                            stream.flush().await
                                        };
                                        if tokio::time::timeout(
                                            limits_clone.write_timeout,
                                            handshake_write,
                                        )
                                        .await
                                        .map_or(true, |result| result.is_err())
                                        {
                                            let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                            return;
                                        }

                                        // Anything after the request head is already
                                        // WebSocket framing (or garbage) and must not be
                                        // parsed as HTTP. The request block was split off
                                        // before dispatch, so the buffer is that tail.
                                        let initial = conn_buf.to_vec();
                                        let socket = WebSocket::from_parts_with_shutdown(
                                            stream,
                                            initial,
                                            core.websocket_limits,
                                            conn_shutdown.clone(),
                                        );
                                        #[cfg(feature = "compression")]
                                        let socket = match deflate {
                                            Some(params) => socket.with_compression(params),
                                            None => socket,
                                        };
                                        if let Some(path) = &log_path {
                                            logger_clone.log("GET", path, 101, Instant::now());
                                        }

                                        let mut session = tokio::spawn(handler(ctx, socket));
                                        tokio::select! {
                                            biased;
                                            outcome = &mut session => {
                                                // The WebSocket handler returned on its own
                                                // terms: the connection finished its
                                                // negotiated life, so report completion.
                                                // Without this the guard releases via Drop and
                                                // the job is tallied as a cancellation,
                                                // skewing the adaptive baselines.
                                                // A panicking session is NOT a clean
                                                // completion (the HTTP request path reaches
                                                // the same decision by catching its panic
                                                // inline): the guard is left so Drop records
                                                // the cancellation instead of feeding a
                                                // crashed handler to the baseline.
                                                if outcome.is_ok() && let Some(g) = conn_guard.take() {
                                                    g.complete();
                                                }
                                            }
                                            _ = conn_shutdown.changed() => {
                                                // Shutdown is a request, not a departure: the
                                                // socket holds a clone of this watch, so a handler
                                                // in `recv` writes a 1001 close frame and ends its
                                                // loop on its own terms. Give it the grace to do
                                                // that; a handler that never returns to `recv` is
                                                // still aborted, which is what keeps shutdown
                                                // bounded. A session that returns is a completion,
                                                // like the HTTP request that finishes during a
                                                // drain; only the abort is a cancellation.
                                                match tokio::time::timeout(WS_SHUTDOWN_GRACE, &mut session).await {
                                                    Ok(outcome) => {
                                                        if outcome.is_ok() && let Some(g) = conn_guard.take() {
                                                            g.complete();
                                                        }
                                                    }
                                                    Err(_) => session.abort(),
                                                }
                                            }
                                        }
                                        return;
                                    }
                                }

                                // The buffer was advanced by the consumed bytes before
                                // dispatch; only the pipelined remainder is left here.
                                // A block that doubled for one large body stays doubled for the
                                // life of the socket: `split_to` reclaims the front, it does not
                                // shrink the allocation. Once the buffer holds nothing, hand the
                                // block back — otherwise pricing the reservation honestly would
                                // tax an idle keep-alive connection for memory it only needed for
                                // one request. A `Bytes` still frozen out of the old block keeps
                                // it alive and uncharged; that window ends when the request's
                                // copies drop.
                                if conn_buf.is_empty()
                                    && conn_buf.capacity() > 2 * CONN_BUF_INITIAL_CAPACITY
                                {
                                    conn_buf = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
                                }
                                // Report the read and write blocks together: a request
                                // that peaked at a 2 MiB upload answered by a 2 MiB body
                                // held both copies at once. The write block is normally
                                // back to its initial size here — the response path hands
                                // it over as soon as the bytes are on the wire — so this
                                // costs nothing above the read charge it already carried.
                                if let Reprice::Updated(value) = reprice_conn_memory(
                                    &conn_guard,
                                    conn_charged,
                                    conn_buffered_charge(&conn_buf, &write_buf),
                                    0,
                                ) {
                                    conn_charged = value;
                                }
                                served_any = true;
                                // The next request — pipelined bytes already in the buffer or
                                // a later keep-alive one — gets its own Expect handling.
                                continue_sent = false;
                                // A pipelined head already sitting in the buffer starts its
                                // own deadline now; otherwise the next request starts on read.
                                recv_started = if conn_buf.is_empty() {
                                    None
                                } else {
                                    Some(Instant::now())
                                };
                            }
                            Ok(None) => {
                                // Need more data from the network
                                if recv_started.is_some_and(|t| t.elapsed() > limits_clone.receive_timeout) {
                                    answer_receive_timeout(
                                        &mut stream,
                                        &mut write_buf,
                                        &mut temp_buf,
                                        &limits_clone,
                                    )
                                    .await;
                                    // We answered the request (408) and closed on our own
                                    // terms, so tally it like every other server-initiated
                                    // exit; only aborts and panics are cancellations.
                                    if let Some(g) = conn_guard.take() {
                                        g.complete();
                                    }
                                    return;
                                }
                                // RFC 9112 §9.3.3: a client that sends `Expect:
                                // 100-continue` pauses after the head and waits before
                                // sending the body. The head is complete here (the parser
                                // only returns `None` for an incomplete body when the head
                                // framed it), so answer it now instead of leaving the client
                                // blocked on a deadline it cannot extend.
                                if !continue_sent
                                    && aether_http::parser::awaits_100_continue(
                                        &conn_buf,
                                        &limits_clone,
                                    )
                                {
                                    continue_sent = true;
                                    if tokio::time::timeout(
                                        limits_clone.write_timeout,
                                        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n"),
                                    )
                                    .await
                                    .map_or(true, |r| r.is_err())
                                    {
                                        // The socket is gone; a keep-alive loop on a dead
                                        // stream would only swallow the next request.
                                        return;
                                    }
                                }
                                break;
                            }
                            Err(err) => {
                                let mut err_res = match err {
                                    AetherError::HeaderTooLarge => Response::status(431, "Request Header Fields Too Large"),
                                    AetherError::BodyLimitExceeded => Response::status(413, aether_http::response::canonical_reason(413)),
                                    // The parser refuses an unmet expectation as soon as the head
                                    // is complete, so this is the branch a paused client is
                                    // waiting on: it arrives before any body byte is read.
                                    AetherError::UnsupportedExpectation => Response::status(417, aether_http::response::canonical_reason(417)),
                                    _ => Response::status(400, "Bad Request"),
                                };
                                err_res.headers.push(("Connection", "close".into()));
                                write_buf.clear();
                                err_res.write_http1_to(&mut write_buf);
                                // Bound the error write (a stalled client must not pin
                                // the task/permit) and close with FIN so Windows does
                                // not RST away the response over unread request bytes.
                                let _ = tokio::time::timeout(
                                    limits_clone.write_timeout,
                                    stream.write_all(&write_buf),
                                )
                                .await;
                                let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                                // A 400/413/431 we wrote and closed on is a completed
                                // connection, exactly like the buffer-limit 413 path that
                                // falls through to the loop tail; leaving the guard here
                                // tallied identical rejections under different counters.
                                if let Some(g) = conn_guard.take() {
                                    g.complete();
                                }
                                // The request that drew the refusal is still unread - a 431 is
                                // written precisely because a head is too long to parse, so the
                                // client is usually mid-send. Closing over it resets the
                                // connection and the client reads nothing at all (measured
                                // 2026-11-13, os error 10053). Response, FIN, then discard.
                                discard_after_close(
                                    &mut stream,
                                    &mut temp_buf,
                                    limits_clone.read_timeout,
                                )
                                .await;
                                return;
                            }
                        }
                    }

                    // A keep-alive socket must not pin the drain: once shutdown is requested,
                    // the loop exits after the response currently in flight is written.
                    if *conn_shutdown.borrow() {
                        break;
                    }

                    // Read next TCP chunk. While a request is half-received (or before the
                    // first response is served) the strict read timeout bounds slowloris
                    // trickling; once the socket is simply idle between keep-alive requests
                    // the configured keep_alive_timeout applies instead. A request that has
                    // started arriving also waits no longer than what is left of its receive
                    // budget: without that cap a read begun just inside the budget could
                    // outlast it by a whole idle timeout, and the expiry would arrive late
                    // enough to look like the wrong clock.
                    let half_received = recv_started.is_some();
                    let read_limit = if half_received || !served_any {
                        let idle = limits_clone.read_timeout;
                        match recv_started {
                            Some(started) => idle.min(
                                limits_clone
                                    .receive_timeout
                                    .saturating_sub(started.elapsed()),
                            ),
                            None => idle,
                        }
                    } else {
                        limits_clone.keep_alive_timeout
                    };
                    let read_result = tokio::select! {
                        biased;
                        _ = conn_shutdown.changed() => break,
                        r = tokio::time::timeout(
                            read_limit,
                            timed_read(&mut stream, &mut temp_buf),
                        ) => r,
                    };

                    match read_result {
                        // The peer closed or its socket failed: there is nobody left to answer.
                        Ok(Ok(0)) | Ok(Err(_)) => break,
                        // A read that times out with a request half-received is a receive
                        // timeout, whichever of the two clocks expired, and RFC 9110 §15.5.9
                        // gives it an answer. Before the first response the socket has no
                        // request to answer — and neither has an idle keep-alive connection —
                        // so those still close silently.
                        Err(_) if half_received => {
                            answer_receive_timeout(
                                &mut stream,
                                &mut write_buf,
                                &mut temp_buf,
                                &limits_clone,
                            )
                            .await;
                            if let Some(g) = conn_guard.take() {
                                g.complete();
                            }
                            return;
                        }
                        Err(_) => break, // Read timed out with no request in flight (Slowloris protection)
                        Ok(Ok(n)) => {
                            // Refuse the request once its *wire* bytes pass the connection's budget.
                            // This is the memory bound — every byte here is resident beside the
                            // decoder's copy until the request completes — and it counts framing, so
                            // a chunked body meets it before the parser's decoded `max_body_bytes`
                            // does. Both quantities are named on the doc comment of
                            // aether_http::limits::ServerLimits::max_body_bytes.
                            if conn_buf.len() + n > limits_clone.max_header_bytes + limits_clone.max_body_bytes {
                                refuse_over_budget(
                                    &mut stream,
                                    &mut conn_buf,
                                    &mut chunked_body,
                                    &mut write_buf,
                                    &mut temp_buf,
                                    &limits_clone,
                                )
                                .await;
                                break;
                            }
                            if recv_started.is_none() {
                                recv_started = Some(Instant::now());
                            }
                            conn_buf.extend_from_slice(&temp_buf[..n]);
                            // Charge what the socket now reserves — plus the decoded prefix a
                            // chunked body is holding, because the wire copy and the decoder's
                            // copy are both live until the request is served. Both are priced by
                            // capacity: `len` hides the byte a doubling allocator already paid
                            // for. If the budget cannot cover it, this connection sheds the bytes
                            // the same way the static buffer limit does — `refuse_over_budget`:
                            // a 413 the client actually reads, then a close, never a hang.
                            match reprice_conn_memory(
                                &conn_guard,
                                conn_charged,
                                conn_buffered_charge(&conn_buf, &write_buf),
                                chunked_body.body_capacity_bytes() as u64,
                            ) {
                                Reprice::Updated(value) => conn_charged = value,
                                Reprice::OverBudget => {
                                    refuse_over_budget(
                                        &mut stream,
                                        &mut conn_buf,
                                        &mut chunked_body,
                                        &mut write_buf,
                                        &mut temp_buf,
                                        &limits_clone,
                                    )
                                    .await;
                                    break;
                                }
                                Reprice::Unchanged => {}
                            }
                        }
                    }
                }

                let _ = stream.shutdown_within(limits_clone.write_timeout).await;
                // The connection ended on its own terms (EOF, idle timeout, or clean
                // break): report completion so the job is not tallied as a cancellation.
                // Aborts and panics never reach this line and still release via Drop.
                if let Some(g) = conn_guard {
                    g.complete();
                }
            });
        }

        // Graceful shutdown: stop accepting, finish in-flight requests, then abort stragglers.
        if connections.is_empty() {
            eprintln!("⚡ No active connections; graceful shutdown complete.");
        } else {
            eprintln!("⚡ Draining {} active connection(s)...", connections.len());
            let drain_timeout = limits.keep_alive_timeout.min(Duration::from_secs(30));
            let drained = tokio::time::timeout(drain_timeout, async {
                while connections.join_next().await.is_some() {}
            })
            .await;
            if drained.is_err() {
                eprintln!(
                    "⚡ Graceful shutdown timed out after {:?}; aborting remaining connections.",
                    drain_timeout
                );
                connections.shutdown().await;
            }
            eprintln!("⚡ Graceful shutdown complete.");
        }

        Ok(())
    }
}

/// Helper struct for Route Grouping
pub struct RouteGroup<'a> {
    pub(crate) app: &'a mut AetherApp,
    pub(crate) prefix: String,
    pub(crate) middleware: Vec<MiddlewareEntry>,
    /// The state this group registered, shared with the group it was created from until this
    /// group's first [`manage`](Self::manage) copies it out. Routes registered here see these
    /// values ahead of the app-wide container; see [`RequestContext::state`].
    pub(crate) state: Arc<AppStateContainer>,
}

impl<'a> RouteGroup<'a> {
    /// Register middleware that runs around every route registered **inside this group after
    /// this call**, in addition to the app-wide middleware stack. A WebSocket route registered
    /// here gets the same treatment: app middleware first, then this group's, around its
    /// upgrade request. See [`AetherApp::ws`] for what a `101` does and does not expose.
    pub fn use_middleware<F, Fut, R>(&mut self, middleware: F) -> &mut Self
    where
        F: Fn(RequestContext, Next) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = R> + Send + 'static,
        R: IntoResponse + Send + 'static,
    {
        self.middleware.push(middleware_entry(middleware));
        self
    }

    /// Register a value in **this group's** state container, visible to the routes and the
    /// middleware registered in this group after this call.
    ///
    /// A route registered here resolves [`State<T>`](crate::extract::State) and
    /// [`RequestContext::state`] against this container first and the app-wide one after, so a
    /// group can carry its own database handle, tenant, or configuration while every type it does
    /// not mention keeps coming from `AetherApp::manage`. A nested group's value shadows the
    /// group it was created from, and both shadow the app.
    ///
    /// Order is the contract, exactly as for [`use_middleware`](Self::use_middleware): a value
    /// reaches the routes registered **after** this call. A route registered before it resolves
    /// the app-wide container as it always did, so an app that manages a type and then opens a
    /// group that manages the same type is not at risk of a half-applied overlay — the overlay
    /// belongs to the routes under it.
    pub fn manage<T: Send + Sync + 'static>(&mut self, state: T) -> &mut Self {
        Arc::make_mut(&mut self.state).insert(state);
        self
    }

    /// Open a group **inside** this one: `prefix` extends this group's, this group's middleware
    /// and state carry in, and what this call registers carries only its own routes.
    ///
    /// A guard registered on the outer group runs before the inner one's, and an inner value
    /// shadows an outer one of the same type while the outer's other types stay visible.
    pub fn group<F>(&mut self, prefix: &str, configure: F) -> &mut Self
    where
        F: FnOnce(&mut RouteGroup<'_>),
    {
        let mut inner = RouteGroup {
            app: &mut *self.app,
            prefix: format!("{}{}", self.prefix, prefix),
            middleware: self.middleware.clone(),
            state: Arc::clone(&self.state),
        };
        configure(&mut inner);
        self
    }

    /// Mount a [`Router`] inside this group: its routes are registered under `prefix`, its guards
    /// run after this group's, and its managed values shadow this group's.
    pub fn mount(&mut self, prefix: &str, router: Router) -> &mut Self {
        let mut inner = RouteGroup {
            app: &mut *self.app,
            prefix: format!("{}{}", self.prefix, prefix),
            middleware: self.middleware.clone(),
            state: Arc::clone(&self.state),
        };
        for action in router.actions {
            action(&mut inner);
        }
        self
    }

    /// The chain this group contributes to one registration: this group's state (when it has
    /// any), then its middleware. App-wide middleware still runs before it, which is what makes
    /// an app-level guard see the request the app defined and only the scoped layers see the
    /// scoped values.
    pub(crate) fn scope(&self) -> Vec<MiddlewareEntry> {
        let overlay = if self.state.is_empty() {
            None
        } else {
            Some(Arc::clone(&self.state))
        };
        let mut chain = Vec::with_capacity(self.middleware.len() + usize::from(overlay.is_some()));
        if let Some(overlay) = overlay {
            chain.push(attach_state_entry(overlay));
        }
        chain.extend(self.middleware.iter().map(Arc::clone));
        chain
    }

    pub fn get<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_sync_scoped(Method::Get, &full_path, handler, &scope);
        self
    }

    pub fn get_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_async_scoped(Method::Get, &full_path, handler, &scope, false);
        self
    }

    pub fn post<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_sync_scoped(Method::Post, &full_path, handler, &scope);
        self
    }

    pub fn post_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_async_scoped(Method::Post, &full_path, handler, &scope, false);
        self
    }

    pub fn put<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_sync_scoped(Method::Put, &full_path, handler, &scope);
        self
    }

    pub fn put_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_async_scoped(Method::Put, &full_path, handler, &scope, false);
        self
    }

    pub fn delete<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_sync_scoped(Method::Delete, &full_path, handler, &scope);
        self
    }

    pub fn delete_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_async_scoped(Method::Delete, &full_path, handler, &scope, false);
        self
    }

    pub fn patch<F, R>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_sync_scoped(Method::Patch, &full_path, handler, &scope);
        self
    }

    pub fn patch_async<F, Args>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_async_scoped(Method::Patch, &full_path, handler, &scope, false);
        self
    }

    /// Register a synchronous handler with an explicit method, under the group prefix and with
    /// the group's middleware and state. See [`AetherApp::route_sync`].
    pub fn route_sync<F, R>(&mut self, method: Method, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext) -> R + Send + Sync + 'static,
        R: IntoResponse + 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_sync_scoped(method, &full_path, handler, &scope);
        self
    }

    /// Register an asynchronous handler with an explicit method, under the group prefix. See
    /// [`AetherApp::route_async`].
    pub fn route_async<F, Args>(&mut self, method: Method, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_async_scoped(method, &full_path, handler, &scope, false);
        self
    }

    /// Serve a directory tree under a path relative to the group prefix, with the group's
    /// middleware and state in front of it. See [`AetherApp::static_dir`].
    pub fn static_dir(
        &mut self,
        route_prefix: &str,
        root_dir: impl Into<std::path::PathBuf>,
    ) -> &mut Self {
        let full_prefix = format!("{}{}", self.prefix, route_prefix);
        let scope = self.scope();
        self.app
            .static_dir_scoped(&full_prefix, root_dir, StaticDirOptions::default(), &scope);
        self
    }

    /// Register a streaming route under the group prefix, with the group's middleware.
    /// See [`AetherApp::route_stream`].
    pub fn route_stream<F, Args>(&mut self, method: Method, path: &str, handler: F) -> &mut Self
    where
        F: Handler<Args>,
        Args: 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app
            .route_async_scoped(method, &full_path, handler, &scope, true);
        self
    }

    /// Register a WebSocket endpoint under the group prefix. See [`AetherApp::ws`].
    #[cfg(feature = "websocket")]
    pub fn ws<F, Fut>(&mut self, path: &str, handler: F) -> &mut Self
    where
        F: Fn(RequestContext, WebSocket<crate::transport::Stream>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app.ws_scoped(&full_path, handler, &scope, &[]);
        self
    }

    /// Register a WebSocket endpoint that negotiates a subprotocol, under the group prefix and
    /// with the group's middleware. See [`AetherApp::ws_subprotocols`].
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
        let full_path = format!("{}{}", self.prefix, path);
        let scope = self.scope();
        self.app.ws_scoped(&full_path, handler, &scope, protocols);
        self
    }
}

/// One registration step a [`Router`] will perform when it is mounted.
type MountAction = Box<dyn FnOnce(&mut RouteGroup<'_>) + Send>;

/// A **sub-application**: routes, middleware and state collected independently of any server,
/// then mounted at a prefix by [`AetherApp::mount`] or by another [`Router::mount`].
///
/// A `Router` is the unit of delivery for a feature: it holds everything an app holds per scope
/// — a prefix-relative set of routes, its own guards, its own managed values — and knows nothing
/// about the port, the TLS configuration or the limits it eventually runs under. Mounting replays
/// its registrations into a [`RouteGroup`] scoped to the mount point, so a mounted sub-app behaves
/// exactly like a group written inline at the same prefix.
///
/// ```rust
/// # use aether::prelude::*;
/// # struct Db(usize);
/// # fn example(app: AetherApp) -> AetherApp {
/// let mut api = Router::new();
/// api.manage(Db(7));
/// api.use_middleware(|ctx, next| async move { next(ctx).await });
/// api.get_async("/health", |ctx: RequestContext| async move {
///     format!("pool={}", ctx.state::<Db>().map(|d| d.0).unwrap_or(0))
/// });
/// app.mount("/api", api)
/// # }
/// ```
///
/// What a mount point contributes:
///
/// - **Paths.** A route registered at `/health` under a router mounted at `/api` is served at
///   `/api/health`. The concatenation is the same rule [`AetherApp::group`] uses, so a prefix
///   written with or without its trailing slash reaches the same route.
/// - **Middleware.** The app-wide stack, then the enclosing group's, then this router's, then the
///   handler — the order a group already produces, and a router mounted inside a group inherits
///   that group's guards.
/// - **State.** [`Router::manage`] values answer for this router's routes before the app-wide
///   container, and an inner mount shadows an outer one of the same type. Types nobody in the
///   chain registers keep resolving app-wide, so mounting never hides the app's own services.
///
/// Order inside a router is the same contract as inside a group: `manage` and `use_middleware`
/// reach the registrations that follow them, not the ones already collected. Mounting consumes the
/// router — `Router` is not `Clone` — so a feature that has to answer at two prefixes builds two
/// routers, or nests one inside the other with [`Router::mount`].
#[derive(Default)]
pub struct Router {
    pub(crate) actions: Vec<MountAction>,
}

/// One socket read, timed for the function profile.
async fn timed_read(
    stream: &mut crate::transport::Stream,
    buf: &mut [u8],
) -> std::io::Result<usize> {
    let _scope = crate::fn_profile::enter(crate::fn_profile::Site::SocketRead);
    stream.read(buf).await
}
