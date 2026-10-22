//! The protocol-independent request-serving core.
//!
//! HTTP/1.x and HTTP/2 both stop here: routing, security rejections, CORS preflight,
//! handler dispatch under the scheduling layer, and the response post-processing that
//! decides `X-Request-ID`, CORS, security headers, compression and the close decision.
//! Keeping it in one place is what makes the two protocol frontends answer the same
//! request identically.
//!
//! What deliberately stays outside: framing, socket writes, keep-alive draining and the
//! WebSocket raw-stream handoff, all of which are protocol-specific.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Instant;

use aether_http::limits::ServerLimits;
use aether_http::method::Method;
use aether_http::response::Response;
use aether_http::url::percent_decode;
use aether_middleware::{
    CompressionMiddleware, CorsMiddleware, HostValidation, LoggerMiddleware, RateLimitDecision,
    RateLimiter, SecurityHeadersMiddleware,
};
use aether_router::trie::{MatchResult, RadixRouter};
use aether_websocket::{HandshakeError, WebSocketLimits};

use crate::app::{
    connection_has_token, header_first, header_value_multi, wrap_with_middleware,
    AppStateContainer, AsyncHandlerFn, HandlerGuard, MiddlewareEntry, RequestParts,
    RequestContext, WsHandlerFn,
};

/// Everything a protocol frontend needs to serve a request, shared across connections.
pub(crate) struct ServiceCore {
    pub router: RadixRouter,
    pub handlers: HashMap<u32, AsyncHandlerFn>,
    pub ws_handlers: HashMap<u32, WsHandlerFn>,
    /// The middleware each registered WebSocket route carries, in app-then-group order.
    pub ws_middleware: HashMap<u32, Arc<Vec<MiddlewareEntry>>>,
    pub state: Arc<AppStateContainer>,
    pub limits: Arc<ServerLimits>,
    pub cors: Option<Arc<CorsMiddleware>>,
    pub compression: Option<Arc<CompressionMiddleware>>,
    pub security: Option<Arc<SecurityHeadersMiddleware>>,
    pub host_validation: Option<Arc<HostValidation>>,
    pub rate_limit: Option<Arc<RateLimiter>>,
    pub logger: Arc<LoggerMiddleware>,
    pub scheduling: Option<Arc<crate::scheduling::SchedulingLayer>>,
    pub websocket_limits: WebSocketLimits,
}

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
    Http2,
}

impl Version {
    pub(crate) fn minor(self) -> u8 {
        match self {
            Version::Http10 => 0,
            Version::Http11 => 1,
            Version::Http2 => 2,
        }
    }
}

/// What the caller must do next with what the core produced.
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
    WebSocketUpgrade {
        accept: String,
        ctx: RequestContext,
        handler: WsHandlerFn,
        ws_memory: u64,
    },
}

impl ServiceCore {
    /// Route, guard, dispatch and post-process one request head.
    pub(crate) async fn serve(&self, head: Head) -> ServeOutcome {
        let Head {
            parts,
            version,
            peer,
            allows_upgrade,
        } = head;

        let path_str = parts.path.clone();
        let method_enum = parts.method;
        let req_id_str = parts.request_id.clone();
        // Taken by value so the single store the helpers below read is the same one that
        // ends up inside the `RequestContext` — a handler and a security decision can never
        // see different header sets for one request.
        let header_multi = parts.header_multi.clone();

        let start_time = self.logger.start();
        let accept_encoding = header_value_multi(&header_multi, "accept-encoding");
        let origin = header_first(&header_multi, "origin");

        // Connection-close semantics are an HTTP/1.x concept only. In HTTP/2 a `Connection`
        // field is invalid (RFC 7540 §8.1), and honouring `close` there would let any client
        // drop a multiplexed connection that carries other live streams — so on h2 the
        // frontend owns the close decision and the core never sets it.
        let mut close_after_response = match version {
            Version::Http2 => false,
            Version::Http10 | Version::Http11 => {
                let close_requested = connection_has_token(&header_multi, "close");
                // RFC 9112 §6.1 / RFC 9110 §9.6: HTTP/1.0 connections are closed after one
                // response unless the client explicitly asked for keep-alive; HTTP/1.1
                // persists unless the client asks to close.
                let keepalive_requested =
                    version == Version::Http10 && connection_has_token(&header_multi, "keep-alive");
                close_requested || (version == Version::Http10 && !keepalive_requested)
            }
        };

        // 2. Route match against the radix trie.
        let mut match_result = self.router.find(method_enum, &path_str);

        // RFC 9110 §9.3.2 requires every general-purpose server to support HEAD. When no
        // HEAD route is registered, serve the GET handler and let the frontend drop the
        // payload, preserving its headers.
        if method_enum == Method::Head && !matches!(match_result, MatchResult::Found { .. }) {
            let get_result = self.router.find(Method::Get, &path_str);
            if matches!(get_result, MatchResult::Found { .. }) {
                match_result = get_result;
            }
        }

        // 3. Security rejections. Both run before the handler, so a request they refuse
        // never reaches a handler, a static file, or the WebSocket upgrade path, and never
        // pays for router work either. Host first: it is a pure header comparison, while
        // the limiter takes a lock, and the cheapest refusal should be the one an off-list
        // host gets.
        let host_header = header_first(&header_multi, "host");
        let rejection: Option<Response> = match &self.host_validation {
            Some(hv) if !hv.accepts(host_header.as_deref()) => hv.reject(host_header.as_deref()),
            _ => None,
        }
        .or_else(|| match &self.rate_limit {
            Some(rl) => match rl.check(peer.ip(), Instant::now()) {
                RateLimitDecision::Allowed => None,
                RateLimitDecision::Limited { retry_after } => {
                    // Never a zero: a client told to wait gets a real interval, so round
                    // up rather than truncate.
                    let secs = retry_after
                        .as_secs()
                        .saturating_add(u64::from(retry_after.subsec_nanos() != 0))
                        .max(1);
                    let mut res = Response::status(429, "Too Many Requests");
                    res.add_header("Retry-After", secs.to_string());
                    Some(res)
                }
            },
            None => None,
        });

        // 4. CORS preflight. Only when the application has not registered its own OPTIONS
        // route for this path — the previous blanket 204 made user-registered OPTIONS
        // handlers unreachable.
        let mut preflight: Option<Response> = None;
        if method_enum == Method::Options && !matches!(match_result, MatchResult::Found { .. }) {
            if let Some(ref cors_mw) = self.cors {
                let requested_method =
                    header_first(&header_multi, "access-control-request-method");
                let requested_headers =
                    header_first(&header_multi, "access-control-request-headers");

                if origin.is_some() && requested_method.is_some() {
                    // A preflight only succeeds if the actual request would have been
                    // routable.
                    let routable = requested_method
                        .as_deref()
                        .and_then(|m| Method::from_bytes(m.as_bytes()))
                        .map(|m| {
                            matches!(self.router.find(m, &path_str), MatchResult::Found { .. })
                        })
                        .unwrap_or(false);

                    let mut r = if routable {
                        Response::status(204, "No Content")
                    } else {
                        Response::status(403, "Forbidden")
                    };
                    let allowed = routable
                        && cors_mw.apply_preflight(
                            &mut r,
                            origin.as_deref(),
                            requested_method.as_deref(),
                            requested_headers.as_deref(),
                        );
                    preflight = Some(if allowed { r } else { Response::status(403, "Forbidden") });
                }
            }
        }

        let is_preflight = preflight.is_some();
        let mut response = if let Some(r) = rejection.or(preflight) {
            r
        } else {
            match match_result {
                MatchResult::Found { handler_id, params } => {
                    let mut param_map = HashMap::with_capacity(params.len());
                    for p in params {
                        // Routing stays on the raw path so `%2F` cannot change segment
                        // boundaries; only the captured value is decoded.
                        param_map.insert(p.key.to_string(), percent_decode(p.value));
                    }
                    if let Some(ws_handler_ref) = self.ws_handlers.get(&handler_id) {
                        // Two layers with two responsibilities, deliberately not merged:
                        // the *router* decides which methods a registered route accepts, and
                        // `app.ws` registers `GET` only, so a non-`GET` is answered `405` +
                        // `Allow` before this branch ever runs. This guard is the *serving
                        // core's* own promise that nothing which slipped past an earlier check
                        // reaches the upgrade path. It is not decorative: with the route also
                        // registered for `POST`, removing it handed the `POST` a `101`.
                        if method_enum != Method::Get {
                            let mut res = Response::status(405, "Method Not Allowed");
                            res.add_header("Allow", "GET");
                            res
                        } else if !allows_upgrade {
                            Response::status(400, "Bad Request")
                        } else {
                            let ws = self.websocket_limits;
                            // An upgrade request is still a request, so the route's middleware
                            // has to run for it: otherwise an auth chain that guards every HTTP
                            // route leaves every `app.ws` route wide open.
                            let handed_off = Arc::new(Mutex::new(None::<RequestContext>));
                            // The terminal cannot answer — the `101` is synthesized by the
                            // frontend — so it takes the request out of the response path and
                            // returns the one status that means "the chain let me through".
                            let terminal: AsyncHandlerFn = {
                                let handed_off = Arc::clone(&handed_off);
                                Arc::new(move |ctx| {
                                    *handed_off.lock().unwrap() = Some(ctx);
                                    Box::pin(async { Response::status(101, "Switching Protocols") })
                                })
                            };
                            let middleware =
                                self.ws_middleware.get(&handler_id).cloned().unwrap_or_default();
                            let guard = if middleware.is_empty() {
                                terminal
                            } else {
                                wrap_with_middleware(terminal, middleware.as_slice())
                            };
                            let chain_response = self
                                .dispatch(&guard, parts.with_params(param_map), &self.state)
                                .await;
                            // Identity is the sentinel's status, not a flag set inside the
                            // terminal: a guard that calls `next` and then replaces its answer
                            // (a post-check refusal, a panic after `next`, a timeout after
                            // `next`) produces something other than `101`, and that answer is
                            // the response. A bare flag would have upgraded the socket anyway
                            // and thrown the guard's answer away.
                            let handoff = handed_off
                                .lock()
                                .unwrap()
                                .take()
                                .filter(|_| chain_response.status == 101);
                            match handoff {
                                // A `101` with no recorded handoff was not produced by the
                                // terminal, so no protocol transition happened: the guard built
                                // it. Serving it would tell the client to start WebSocket framing
                                // on a socket this server still parses as HTTP/1, so the claim is
                                // replaced by an honest 5xx. Scoped to this arm on purpose: a
                                // non-handoff response of any other status — and a `101` from
                                // anywhere outside a WS route — still goes down the ordinary path.
                                None if chain_response.status == 101 => {
                                    Response::status(500, "Internal Server Error")
                                }
                                None => chain_response,
                                Some(ctx) => {
                                    let upgrade = ctx.header_values("upgrade").join(", ");
                                    let connection = ctx.header_values("connection").join(", ");
                                    let sec_version =
                                        ctx.header("sec-websocket-version").map(str::to_string);
                                    let key = ctx.header("sec-websocket-key").map(str::to_string);

                                    match aether_websocket::validate_handshake(
                                        "GET",
                                        if upgrade.is_empty() { None } else { Some(&upgrade) },
                                        if connection.is_empty() { None } else { Some(&connection) },
                                        sec_version.as_deref(),
                                        key.as_deref(),
                                    ) {
                                        Ok(accept) => {
                                            // A WS session keeps its reassembly buffers for the
                                            // whole negotiated life (default 16 MiB message + 16
                                            // MiB frame), an order of magnitude above the HTTP
                                            // charge. This is the session's own headroom on top
                                            // of what the connection already holds; the frontend
                                            // adds it to its re-pricing.
                                            let ws_memory = ws.max_message_bytes as u64
                                                + ws.max_frame_bytes as u64
                                                + 16 * 1024;
                                            return ServeOutcome::WebSocketUpgrade {
                                                accept,
                                                ctx,
                                                // `WsHandlerFn` already *is* an `Arc<dyn Fn..>` and
                                                // the map holds one per route, so the entry is
                                                // `&Arc<WsHandlerFn>` and cloning it is the cheap
                                                // refcount bump the frontend needs.
                                                handler: ws_handler_ref.clone(),
                                                ws_memory,
                                            };
                                        }
                                        Err(HandshakeError::UnsupportedVersion) => {
                                            let mut res = Response::status(426, "Upgrade Required");
                                            res.add_header("Sec-WebSocket-Version", "13");
                                            res
                                        }
                                        Err(_) => Response::status(400, "Bad Request"),
                                    }
                                }
                            }
                        }
                    } else if let Some(handler_ref) = self.handlers.get(&handler_id) {
                        self.dispatch(handler_ref, parts.with_params(param_map), &self.state)
                            .await
                    } else {
                        Response::status(500, "Internal Server Error")
                    }
                }
                MatchResult::MethodNotAllowed { allowed_bitmask } => {
                    let allow_header =
                        aether_router::trie::RadixRouter::bitmask_to_allow_header(allowed_bitmask);
                    let mut res = Response::status(405, "Method Not Allowed");
                    res.add_header("Allow", allow_header);
                    res
                }
                MatchResult::NotFound => Response::status(404, "Not Found"),
            }
        };

        self.post_process(
            &mut response,
            &mut close_after_response,
            PostFix {
                req_id: &req_id_str,
                origin: origin.as_deref(),
                accept_encoding: accept_encoding.as_deref(),
                is_preflight,
                method: method_enum,
                path: &path_str,
                logger_start: start_time,
                response_can_close: version != Version::Http2,
            },
        );

        ServeOutcome::Response {
            response,
            close_after_response,
        }
    }

    /// Run a handler with the same admission, timeout and panic mapping on every protocol.
    async fn dispatch(
        &self,
        handler: &AsyncHandlerFn,
        parts: RequestParts,
        state: &Arc<AppStateContainer>,
    ) -> Response {
        let ctx = RequestContext::from_parts(parts, state);
        let handler = Arc::clone(handler);
        // Handler execution admission (opt-in scheduling): bounded concurrent handlers,
        // 503 on overflow. Handlers are indivisible — never preempted.
        let body_mem = ctx.body.len() as u64 + 16_384;
        let guard: HandlerGuard = match &self.scheduling {
            Some(l) => match l.admit(aether_scheduler::NewJob::handler(body_mem)).await {
                Ok(g) => Some(g),
                Err(_) => {
                    let mut r = Response::status(503, "Service Unavailable");
                    r.headers.push(("Retry-After", "1".to_string()));
                    return r;
                }
            },
            None => None,
        };

        let task_handle = tokio::spawn(async move {
            // Success must count as completed so handler runs feed the adaptive baselines;
            // on panic or abort the guard still releases via Drop.
            let result = handler(ctx).await;
            if let Some(g) = guard {
                g.complete();
            }
            result
        });
        let abort_handle = task_handle.abort_handle();
        match tokio::time::timeout(self.limits.request_timeout, task_handle).await {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => Response::status(500, "Internal Server Error"),
            Err(_) => {
                abort_handle.abort();
                let mut r = Response::status(504, "Gateway Timeout");
                r.headers.push(("Connection", "close".to_string()));
                r
            }
        }
    }

    /// The response post-processing every protocol applies, plus the close decision it can
    /// derive from the response itself. Emitting the HTTP/1 `Connection` header stays in
    /// that frontend.
    fn post_process(
        &self,
        response: &mut Response,
        close_after_response: &mut bool,
        fix: PostFix<'_>,
    ) {
        response
            .headers
            .push(("X-Request-ID", fix.req_id.to_string()));

        if !fix.is_preflight {
            if let Some(ref c) = self.cors {
                c.apply_for_origin(response, fix.origin);
            }
        }
        if let Some(ref s) = self.security {
            s.apply(response);
        }
        if let Some(ref comp) = self.compression {
            comp.apply(response, fix.accept_encoding);
        }
        // A handler or framework error can advertise `Connection: close` itself (e.g. the
        // 504 that aborts a timed-out handler). The close decision above was computed from
        // the *request* alone, so without this the server would emit `Connection: close`
        // and then keep reading on a socket it just told the client to abandon — a framing
        // split. On HTTP/2 the field carries no meaning, so the response cannot close it.
        if !*close_after_response && fix.response_can_close {
            if response.headers.iter().any(|(k, v)| {
                k.eq_ignore_ascii_case("connection")
                    && v
                        .split(',')
                        .map(|t| t.trim_matches(|c| c == ' ' || c == '\t'))
                        .any(|t| t.eq_ignore_ascii_case("close"))
            }) {
                *close_after_response = true;
            }
        }

        if self.logger.enabled {
            self.logger.log(
                &format!("{:?}", fix.method),
                fix.path,
                response.status,
                fix.logger_start,
            );
        }
    }
}

/// Inputs to [`ServiceCore::post_process`].
struct PostFix<'a> {
    req_id: &'a str,
    origin: Option<&'a str>,
    accept_encoding: Option<&'a str>,
    is_preflight: bool,
    method: Method,
    path: &'a str,
    logger_start: Instant,
    /// `false` on HTTP/2, where a `Connection` field in a response is invalid and a
    /// response can never decide to close a multiplexed connection.
    response_can_close: bool,
}
