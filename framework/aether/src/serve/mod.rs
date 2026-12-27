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

use std::sync::Arc;
#[cfg(feature = "websocket")]
use std::sync::Mutex;
use std::time::Instant;

use aether_http::method::Method;
use aether_http::response::Response;
use aether_middleware::{ClientAddr, RateLimitDecision};
use aether_router::trie::MatchResult;
#[cfg(feature = "security")]
use aether_security::{CspNonce, CsrfToken};
#[cfg(feature = "websocket")]
use aether_websocket::HandshakeError;

#[cfg(feature = "compression")]
use crate::app::header_value_multi;
#[cfg(feature = "websocket")]
use crate::app::wrap_with_middleware;
use crate::app::{
    AppStateContainer, RequestContext, RequestParts, connection_has_token, header_first,
    header_joined,
};
use crate::handler::HandlerEntry;

pub(crate) mod core;
pub(crate) mod head;
pub(crate) mod outcome;
pub(crate) mod watch;

pub(crate) use core::ServiceCore;
pub(crate) use head::{Head, Version};
pub(crate) use outcome::ServeOutcome;
pub(crate) use watch::{PeerWatch, ReadAheadWatch};

/// What the caller must do next with what the core produced.
fn has_header(res: &Response, name: &str) -> bool {
    res.headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case(name))
}

fn set_header_if_absent(res: &mut Response, name: &'static str, value: impl Into<String>) {
    if !has_header(res, name) {
        res.add_header(name, value);
    }
}

mod dispatch;
mod post_process;
mod route;

use self::route::{OwnedRoute, poll_catching_unwind};

impl ServiceCore {
    /// True when some route on this app reads its body as it arrives. An app that registers none
    /// pays one empty-set check per request, and the frontend never looks at a head twice.
    pub(crate) fn has_streaming_routes(&self) -> bool {
        !self.streaming_routes.is_empty()
    }

    /// Whether the route a parsed head resolves to is a streaming one.
    ///
    /// The frontend asks *before* the body arrives, which is the whole point: it must decide
    /// whether to hand the handler a lane instead of a buffer. The same lookup runs again inside
    /// [`Self::serve`], which is what makes the two answers impossible to disagree — routing is
    /// deterministic for a method and path.
    pub(crate) fn streams_route(&self, method: Method, path: &str) -> bool {
        match self.router.find(method, path) {
            MatchResult::Found { handler_id, .. } => self.streaming_routes.contains(&handler_id),
            _ => false,
        }
    }

    /// Route, guard, dispatch and post-process one request head.
    pub(crate) async fn serve(&self, head: Head, watch: &mut dyn PeerWatch) -> ServeOutcome {
        let _serve_scope = crate::fn_profile::enter(crate::fn_profile::Site::Serve);
        let Head {
            mut parts,
            version,
            peer,
            allows_upgrade,
        } = head;

        // `request_id` is `Arc<str>`: cloning is an atomic refcount bump, not a heap
        // allocation. Always clone so every request carries the same canonical id into
        // `PostFix` and the response header; no per-request `Arc::from("")` allocation
        // when `x_request_id` is off.
        let req_id_str = parts.request_id.clone();
        let method_enum = parts.method;
        let log_path = log_path_copy(self.logger.enabled, &parts.path);
        // Read from the store `parts` owns instead of a deep clone: every use below happens
        // before `parts` moves into the dispatch, and the values that have to outlive that
        // move are already owned Strings. Cloning the header map costs the table plus one
        // allocation per stored field, on every request of every protocol.
        //
        // The single store the helpers below read is still the one that ends up inside the
        // `RequestContext`, so a handler and a security decision can never see different
        // header sets for one request.
        let header_multi = &parts.header_multi;

        let start_time = self.logger.start();
        // Only read what a configured feature will look at: with no compression and no CORS
        // layer these strings are produced for every request and then dropped unread, and
        // each one is a heap allocation on a hot path.
        #[cfg(feature = "compression")]
        let accept_encoding = if self.compression.is_some() {
            // Owned, not borrowed: the choice has to outlive the move of `parts` into the
            // dispatch. Only a compression-enabled app pays for it.
            header_value_multi(header_multi, "accept-encoding").map(std::borrow::Cow::into_owned)
        } else {
            None
        };

        let origin = if self.cors.is_some() {
            header_first(header_multi, "origin")
        } else {
            None
        };

        // Connection-close semantics are an HTTP/1.x concept only. In HTTP/2 a `Connection`
        // field is invalid (RFC 7540 §8.1), and honouring `close` there would let any client
        // drop a multiplexed connection that carries other live streams — so on h2 the
        // frontend owns the close decision and the core never sets it.
        #[cfg(not(feature = "websocket"))]
        let _ = allows_upgrade;
        let mut close_after_response = match version {
            #[cfg(feature = "http2")]
            Version::Http2 => false,
            Version::Http10 | Version::Http11 => {
                let close_requested = connection_has_token(header_multi, "close");
                // RFC 9112 §6.1 / RFC 9110 §9.6: HTTP/1.0 connections are closed after one
                // response unless the client explicitly asked for keep-alive; HTTP/1.1
                // persists unless the client asks to close.
                let keepalive_requested =
                    version == Version::Http10 && connection_has_token(header_multi, "keep-alive");
                close_requested || (version == Version::Http10 && !keepalive_requested)
            }
        };

        // 2. Route match against the radix trie.
        let mut match_result =
            crate::fn_profile::timed(crate::fn_profile::Site::RouteMatch, || {
                self.router.find(method_enum, &parts.path)
            });

        // RFC 9110 §9.3.2 requires every general-purpose server to support HEAD. When no
        // HEAD route is registered, serve the GET handler and let the frontend drop the
        // payload, preserving its headers.
        if method_enum == Method::Head && !matches!(match_result, MatchResult::Found { .. }) {
            let get_result = crate::fn_profile::timed(crate::fn_profile::Site::RouteMatch, || {
                self.router.find(Method::Get, &parts.path)
            });
            if matches!(get_result, MatchResult::Found { .. }) {
                match_result = get_result;
            }
        }

        // The caller's address, resolved once: the limiter keys on it, and a configured proxy
        // list makes it visible to handlers through the extension that backs `client_addr()`.
        // With no list, the peer is the only address the server can vouch for and nothing is
        // attached, so a request pays nothing for a feature it does not use.
        let client_ip = match &self.trusted_proxies {
            Some(trusted) => {
                let forwarded = header_joined(header_multi, "forwarded");
                let x_forwarded_for = header_joined(header_multi, "x-forwarded-for");
                let client =
                    trusted.client_ip(peer.ip(), forwarded.as_deref(), x_forwarded_for.as_deref());
                parts.extensions.insert(ClientAddr(client));
                client
            }
            None => peer.ip(),
        };

        // 3. Security rejections: host allow-list, rate limit, CSRF. All run before the handler,
        // so a request they refuse never reaches a handler, a static file, or the WebSocket
        // upgrade path. The route match above is the one routing work a refusal still pays for:
        // it is a deterministic, side-effect-free lookup whose result the CORS, OPTIONS and
        // dispatch branches below all reuse. No CSP nonce is drawn for a refusal: no dispatched
        // markup can name one, so the policy goes out with its nonce expression removed. Among the
        // checks the order is
        // by cost: the host allow-list is a header comparison, the limiter takes a lock, and CSRF
        // is the only one that does cryptographic work — verifying the cookie's HMAC and, on a
        // safe request without one, minting a token from OS entropy. A request the two cheaper
        // checks refuse never reaches it, leaving a flood to the limiter rather than to HMAC work.

        // The host value is only needed by the validator, so it is read inside its arm:
        // an app with no host allow-list should not pay a String per request for a check
        // it never runs.
        let rejection: Option<Response> =
            crate::fn_profile::timed(crate::fn_profile::Site::HostValidate, || {
                match &self.host_validation {
                    Some(hv) => {
                        let host_header = header_first(header_multi, "host");
                        if hv.accepts(host_header.as_deref()) {
                            None
                        } else {
                            hv.reject(host_header.as_deref())
                        }
                    }
                    None => None,
                }
            })
            .or_else(|| {
                crate::fn_profile::timed(crate::fn_profile::Site::RateLimit, || {
                    match &self.rate_limit {
                        Some(rl) => match rl.check(client_ip, Instant::now()) {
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
                    }
                })
            });

        // CSRF is decided here in one place: an unsafe request is checked against the token the
        // browser echoes, and a safe one is handed the token its page must render. Computing
        // both from the same cookie means a request can never be checked against a token it was
        // not itself issued. It runs only when the two cheaper checks have not already refused:
        // a refused request has no page to protect and no cookie to refresh.
        #[cfg(feature = "security")]
        let (csrf_refused, csrf_token, csrf_minted) =
            crate::fn_profile::timed(crate::fn_profile::Site::Csrf, || match &self.csrf {
                Some(csrf) if rejection.is_none() && !csrf.is_exempt(&parts.path) => {
                    // The CSRF checks take owned lines: the store borrows its values from its own
                    // buffer, and this is the only reader that wants them as `String`s. It runs once
                    // per safe request, on a feature that is off unless an app turns it on.
                    let cookies: Vec<String> = header_multi
                        .get("cookie")
                        .map(|lines| lines.iter().map(str::to_string).collect())
                        .unwrap_or_default();
                    if is_safe_method(method_enum) {
                        match csrf.valid_cookie(&cookies) {
                            // Reuse the token already in the browser: two tabs opened before either
                            // response keep one cookie, and a form already on the user's screen
                            // keeps working. Rotating here would invalidate every open form.
                            Some(token) => (false, Some(token.to_owned()), false),
                            // No token, or one this server did not sign (a planted cookie): issue a
                            // fresh one. The `Set-Cookie` replaces the planted value.
                            None => match csrf.issue() {
                                Ok(token) => (false, Some(token), true),
                                // No OS entropy is no token, not a failed response: a safe response
                                // without one is still correct, and the next unsafe request is the
                                // one that reports the absence.
                                Err(_) => (false, None, false),
                            },
                        }
                    } else {
                        let headers: Vec<String> = header_multi
                            .get(csrf.header_name())
                            .map(|lines| lines.iter().map(str::to_string).collect())
                            .unwrap_or_default();
                        if csrf.checks(&cookies, &headers) {
                            (false, None, false)
                        } else {
                            // Empty body, no reason, no token echoed, no cookie refreshed: nothing a
                            // page can distinguish, so nothing an attacker can iterate on.
                            (true, None, false)
                        }
                    }
                }
                _ => (false, None, false),
            });
        // The token to hand the browser, only for the request that had none of its own.
        #[cfg(feature = "security")]
        let csrf_cookie = csrf_minted.then(|| csrf_token.clone()).flatten();
        #[cfg(feature = "security")]
        if let Some(token) = csrf_token {
            // Priced at dispatch: the map is built before the handler job is admitted, and the
            // attach is when every pre-admission entry is registered against that job.
            let heap = token.len();
            parts.extensions.insert_sized(CsrfToken::new(token), heap);
        }
        #[cfg(not(feature = "security"))]
        let csrf_refused = false;

        let rejection =
            rejection.or_else(|| csrf_refused.then(|| Response::status(403, "Forbidden")));

        // 3b. Server-wide OPTIONS (RFC 9112 §3.2.4, RFC 9110 §9.3.7 — and RFC 9113 §8.3.1 gives
        // HTTP/2 the same target, as a `:path` of just `*`). It names no resource, so the router
        // has nothing to match and the generic per-path responder below would answer 404. Its
        // capabilities are the union of what any route dispatches to, computed when the server was
        // built: the same 204 + `Allow` a routable path gets, widened to the whole server.
        let asterisk_options = match (method_enum, &*parts.path) {
            (Method::Options, "*") => {
                let mut res = Response::status(204, "No Content");
                set_header_if_absent(&mut res, "Allow", self.server_allow.clone());
                Some(res)
            }
            _ => None,
        };

        // 3c. CONNECT. HTTP/1 accepts only an authority-form target for it (§3.2.3); HTTP/2 carries
        // the same host:port in `:authority` and no `:path` (RFC 9113 §8.5). This framework has no
        // tunnel, so RFC 9110 §9.3.6 decides: such a server says 405 or 501, and 501 is the honest
        // one — a 404 would blame the named host and port for a capability this server lacks.
        let connect_refusal =
            (method_enum == Method::Connect).then(|| Response::status(501, "Not Implemented"));

        // 4. CORS preflight. Only when the application has not registered its own OPTIONS
        // route for this path — the previous blanket 204 made user-registered OPTIONS
        // handlers unreachable.
        let mut preflight: Option<Response> = None;
        // Kept nested rather than collapsed into a three-condition chain: the body is a
        // 30-line block with its own comments, and re-indenting it to satisfy a style lint
        // would make the CORS preflight decision harder to read in review.
        #[expect(clippy::collapsible_if, reason = "nesting kept for a commented block")]
        if method_enum == Method::Options
            && parts.path.as_ref() != "*"
            && !matches!(match_result, MatchResult::Found { .. })
        {
            if let Some(ref cors_mw) = self.cors {
                let requested_method = header_first(header_multi, "access-control-request-method");
                let requested_headers =
                    header_first(header_multi, "access-control-request-headers");

                if origin.is_some() && requested_method.is_some() {
                    // A preflight only succeeds if the actual request would have been
                    // routable.
                    let routable = requested_method
                        .as_deref()
                        .and_then(|m| Method::from_bytes(m.as_bytes()))
                        .map(|m| {
                            matches!(self.router.find(m, &parts.path), MatchResult::Found { .. })
                        })
                        .unwrap_or(false);

                    let mut r = Response::status(204, "No Content");
                    // Run the middleware even when the requested method is not routable:
                    // the refusal is decided by the same request fields as an approval, and
                    // only the middleware knows which fields those are.
                    let allowed = cors_mw.apply_preflight(
                        &mut r,
                        origin.as_deref(),
                        requested_method.as_deref(),
                        requested_headers.as_deref(),
                    ) && routable;
                    preflight = Some(if allowed {
                        r
                    } else {
                        let mut refused = Response::status(403, "Forbidden");
                        // `Vary` is the one field that survives a refusal: without it a shared
                        // cache can store this 403 and replay it for a request that would have
                        // been approved (RFC 9111 §4.1).
                        for (name, value) in &r.headers {
                            if name.eq_ignore_ascii_case("vary") {
                                refused.headers.push((*name, value.clone()));
                            }
                        }
                        refused
                    });
                }
            }
        }

        // 5. Generic OPTIONS. RFC 9110 §9.3.7 makes OPTIONS a question about the target's
        // capabilities, so a routable path must answer it even when no OPTIONS handler was
        // registered — the alternatives are a `405` for a method the server actually supports,
        // or a `404` for a path that exists. A registered OPTIONS route is `Found` and never
        // reaches here, and the CORS preflight above already answered its own case; this only
        // runs when the router reports the path exists but the method is not registered.
        let options_fallback = match (method_enum, &match_result) {
            (Method::Options, MatchResult::MethodNotAllowed { allowed_bitmask }) => {
                let mut res = Response::status(204, "No Content");
                set_header_if_absent(
                    &mut res,
                    "Allow",
                    self.allow_header(&parts.path, *allowed_bitmask),
                );
                Some(res)
            }
            _ => None,
        };

        // A policy that names `{nonce}` gets a fresh value only where a handler is about to run,
        // because only dispatched markup can render it. Every answer the framework writes on its
        // own — a security refusal, a routing 404 or 405, a preflight, the generic OPTIONS, an
        // upgrade the frontend forbids — skips the OS-entropy draw and goes out with the nonce
        // expression removed (the middleware's documented fail-closed rendering). An app whose
        // policy names no placeholder pays nothing either way.
        #[cfg(feature = "security")]
        let mut csp_nonce: Option<CspNonce> = None;

        let is_preflight = preflight.is_some();
        let mut response = if let Some(r) = rejection
            .or(asterisk_options)
            .or(connect_refusal)
            .or(preflight)
            .or(options_fallback)
        {
            r
        } else {
            // The router's captures borrow the request path. Taking them over into an owned
            // map here ends that borrow, which is what lets `parts` - the path included - move
            // into the dispatch below. The map was always built on this arm, so this is the
            // same allocation moved to where the borrow ends, not an added one.
            match OwnedRoute::from_match(match_result) {
                OwnedRoute::Found { handler_id, params } => {
                    // Only two answers this branch writes are not dispatched: a WebSocket route's
                    // 405, and an upgrade the frontend forbids (the h2 400). Neither has a chain
                    // or a handler that could render a nonce. On HTTP/1.1 a GET without upgrade
                    // fields does reach the chain, so its 400 is a dispatched answer.
                    #[cfg(feature = "security")]
                    let reaches_dispatch = {
                        #[cfg(feature = "websocket")]
                        {
                            !self.ws_handlers.contains_key(&handler_id)
                                || (method_enum == Method::Get && allows_upgrade)
                        }
                        #[cfg(not(feature = "websocket"))]
                        {
                            true
                        }
                    };
                    #[cfg(feature = "security")]
                    if reaches_dispatch
                        && let Some(security) = &self.security
                        && security.needs_nonce()
                    {
                        csp_nonce = match CspNonce::generate() {
                            Ok(nonce) => Some(nonce),
                            // No OS entropy means no unpredictable token, and a guessable nonce is
                            // worse than an error page: it makes the policy look enforced while
                            // allowing injected markup. Refuse the request instead of serving a
                            // page that claims protection.
                            Err(_) => {
                                return ServeOutcome::Response {
                                    response: Response::status(500, "Internal Server Error"),
                                    close_after_response,
                                };
                            }
                        };
                    }
                    #[cfg(feature = "websocket")]
                    let mut ws_refusal: Option<Response> = None;
                    #[cfg(not(feature = "websocket"))]
                    let ws_refusal: Option<Response> = None;
                    #[cfg(feature = "websocket")]
                    {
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
                            // `HEAD` is *not* in this list, unlike an HTTP route's: this
                            // branch is what refuses a non-`GET`, and the `HEAD`-serves-`GET`
                            // rule below never reaches a WebSocket route. `OPTIONS` is, because
                            // the generic responder answers it before this branch can.
                            set_header_if_absent(&mut res, "Allow", "GET, OPTIONS");
                            ws_refusal = Some(res);
                        } else if !allows_upgrade {
                            ws_refusal = Some(Response::status(400, "Bad Request"));
                        } else {
                            let ws = self.websocket_limits;
                            // An upgrade request is still a request, so the route's middleware
                            // has to run for it: otherwise an auth chain that guards every HTTP
                            // route leaves every `app.ws` route wide open.
                            let handed_off = Arc::new(Mutex::new(None::<RequestContext>));
                            // The terminal cannot answer — the `101` is synthesized by the
                            // frontend — so it takes the request out of the response path and
                            // returns the one status that means "the chain let me through".
                            let terminal: HandlerEntry = {
                                let handed_off = Arc::clone(&handed_off);
                                HandlerEntry::Async(Arc::new(move |ctx| {
                                    *handed_off.lock().unwrap() = Some(ctx);
                                    Box::pin(async { Response::status(101, "Switching Protocols") })
                                }))
                            };
                            let middleware = self
                                .ws_middleware
                                .get(&handler_id)
                                .cloned()
                                .unwrap_or_default();
                            let guard = if middleware.is_empty() {
                                terminal
                            } else {
                                wrap_with_middleware(terminal, middleware.as_slice())
                            };
                            let Some(chain_response) = self
                                .dispatch(
                                    &guard,
                                    parts.with_params(params),
                                    &self.state,
                                    watch,
                                    #[cfg(feature = "security")]
                                    csp_nonce.as_ref(),
                                )
                                .await
                            else {
                                return ServeOutcome::ClientGone;
                            };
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
                            let ws_response = match handoff {
                                // A `101` with no recorded handoff was not produced by the
                                // terminal, so no protocol transition happened: the guard built
                                // it. Serving it would tell the client to start WebSocket framing
                                // on a socket this server still parses as HTTP/1, so the claim is
                                // replaced by an honest 5xx. Every other status the chain returns
                                // is served as written; a `101` from outside this branch meets the
                                // same refusal at the core's single response exit.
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
                                        if upgrade.is_empty() {
                                            None
                                        } else {
                                            Some(&upgrade)
                                        },
                                        if connection.is_empty() {
                                            None
                                        } else {
                                            Some(&connection)
                                        },
                                        sec_version.as_deref(),
                                        key.as_deref(),
                                    ) {
                                        Ok(accept) => {
                                            // RFC 6455 §4.2.2: the server picks at most one of
                                            // the client's offered subprotocols and echoes it.
                                            // A route that declares none ignores the offer, which
                                            // is the pre-negotiation behaviour every existing
                                            // route keeps. A route that declares some must refuse
                                            // an offer it cannot meet: a client that asked for a
                                            // subprotocol is required to fail the connection when
                                            // the `101` names none, so answering `101` would only
                                            // move that failure somewhere the client cannot
                                            // explain. Only a route-declared name is ever echoed.
                                            let mut unmatched = false;
                                            let protocol = match self
                                                .ws_subprotocols
                                                .get(&handler_id)
                                            {
                                                None => None,
                                                Some(supported) => {
                                                    let declared: Vec<&str> = supported
                                                        .iter()
                                                        .map(String::as_str)
                                                        .collect();
                                                    let offered_values =
                                                        ctx.header_values("sec-websocket-protocol");
                                                    let offered = if offered_values.is_empty() {
                                                        None
                                                    } else {
                                                        Some(offered_values.join(", "))
                                                    };
                                                    match aether_websocket::select_subprotocol(
                                                        offered.as_deref(),
                                                        &declared,
                                                    ) {
                                                        aether_websocket::ProtocolSelection::Agreed(
                                                            name,
                                                        ) => Some(name.to_string()),
                                                        aether_websocket::ProtocolSelection::NoMatch => {
                                                            unmatched = true;
                                                            None
                                                        }
                                                        aether_websocket::ProtocolSelection::NotOffered => {
                                                            None
                                                        }
                                                    }
                                                }
                                            };
                                            if unmatched {
                                                Response::status(400, "Bad Request")
                                            } else {
                                                // A WS session keeps its reassembly buffers for
                                                // the whole negotiated life (default 16 MiB
                                                // message + 16 MiB frame), an order of magnitude
                                                // above the HTTP charge. This is the session's own
                                                // headroom on top of what the connection already
                                                // holds; the frontend adds it to its re-pricing.
                                                // RFC 7692: the extension is accepted only when
                                                // the client offered it and the parameters are
                                                // ones this implementation can honor. The
                                                // response header and the connection state are
                                                // derived from the same decision.
                                                #[cfg(feature = "compression")]
                                                let (extension, deflate) = {
                                                    let offered_values = ctx
                                                        .header_values("sec-websocket-extensions");
                                                    let offered = if offered_values.is_empty() {
                                                        None
                                                    } else {
                                                        Some(offered_values.join(", "))
                                                    };
                                                    match aether_websocket::negotiate_permessage_deflate(
                                                        offered.as_deref(),
                                                    ) {
                                                        Some(params) => {
                                                            (Some(params.response()), Some(params))
                                                        }
                                                        None => (None, None),
                                                    }
                                                };
                                                // Two DEFLATE windows plus their working
                                                // buffers, charged only when negotiated.
                                                #[cfg(feature = "compression")]
                                                let deflate_memory =
                                                    if deflate.is_some() { 80 * 1024 } else { 0 };
                                                #[cfg(not(feature = "compression"))]
                                                let deflate_memory = 0u64;
                                                let ws_memory = ws.max_message_bytes as u64
                                                    + ws.max_frame_bytes as u64
                                                    + 16 * 1024
                                                    + deflate_memory;
                                                return ServeOutcome::WebSocketUpgrade {
                                                    accept,
                                                    ctx,
                                                    // `WsHandlerFn` already *is* an
                                                    // `Arc<dyn Fn..>` and the map holds one per
                                                    // route, so the entry is `&Arc<WsHandlerFn>`
                                                    // and cloning it is the cheap refcount bump
                                                    // the frontend needs.
                                                    handler: ws_handler_ref.clone(),
                                                    ws_memory,
                                                    protocol,
                                                    #[cfg(feature = "compression")]
                                                    extension,
                                                    #[cfg(feature = "compression")]
                                                    deflate,
                                                };
                                            }
                                        }
                                        Err(HandshakeError::UnsupportedVersion) => {
                                            let mut res = Response::status(426, "Upgrade Required");
                                            res.add_header("Sec-WebSocket-Version", "13");
                                            res
                                        }
                                        Err(_) => Response::status(400, "Bad Request"),
                                    }
                                }
                            };
                            // An informational status (1xx) from a WebSocket route with no
                            // genuine protocol transition must be refused as 5xx, not served as-is.
                            // This mirrors the post-processing check applied to HTTP routes.
                            let mut final_response = ws_response;
                            if (100..200).contains(&final_response.status) {
                                final_response =
                                    Response::status(500, "Internal Server Error");
                            }
                            return ServeOutcome::Response {
                                response: final_response,
                                close_after_response,
                            };
                        }
                    }
                    }
                    match ws_refusal {
                        Some(res) => res,
                        None => {
                            if let Some(handler_ref) = self.handlers.get(&handler_id) {
                                let Some(resp) = self
                                    .dispatch(
                                        handler_ref,
                                        parts.with_params(params),
                                        &self.state,
                                        watch,
                                        #[cfg(feature = "security")]
                                        csp_nonce.as_ref(),
                                    )
                                    .await
                                else {
                                    return ServeOutcome::ClientGone;
                                };
                                resp
                            } else {
                                Response::status(500, "Internal Server Error")
                            }
                        }
                    }
                }
                OwnedRoute::MethodNotAllowed { allowed_bitmask } => {
                    let allow_header = self.allow_header(&parts.path, allowed_bitmask);
                    let mut res = Response::status(405, "Method Not Allowed");
                    set_header_if_absent(&mut res, "Allow", allow_header);
                    res
                }
                OwnedRoute::NotFound => Response::status(404, "Not Found"),
            }
        };

        // A `101` is only true when the frontend synthesizes it for a handoff that happened, and
        // every response reaching this point came from somewhere else: a guard, a handler, the
        // router. Serving such a claim would move the client's framing while this server keeps
        // parsing the same bytes as HTTP/1 or HTTP/2 — and `h2` does not merely mis-serve it, it
        // resets the stream with a protocol error, so the peer gets no answer at all. The answer
        // is the one the WebSocket branch above already gives a guard's `101`, applied here so it
        // holds for both protocols and for every author of the claim.
        //
        // The refusal covers every informational status, not just `101`. The only `1xx` this
        // server writes by itself — `100 Continue` — goes straight to the stream in the HTTP/1
        // read loop before a response exists, so no `1xx` arriving here marks a transition this
        // server performed.
        if (100..200).contains(&response.status) {
            response = Response::status(500, "Internal Server Error");
        }

        self.post_process(
            &mut response,
            &mut close_after_response,
            PostFix {
                req_id: req_id_str,
                origin: origin.as_deref(),
                #[cfg(feature = "compression")]
                accept_encoding: accept_encoding.as_deref(),
                is_preflight,
                method: method_enum,
                path: log_path.as_deref(),
                logger_start: start_time,
                #[cfg(feature = "http2")]
                response_can_close: version != Version::Http2,
                #[cfg(not(feature = "http2"))]
                response_can_close: true,
                // The bare token, never the quoted source expression: the middleware owns the
                // quoting, so a policy that writes `{nonce}` unquoted is rendered the same way.
                #[cfg(feature = "security")]
                csp_nonce: csp_nonce.as_ref().map(CspNonce::as_str),
                #[cfg(not(feature = "security"))]
                csp_nonce: None,
                // A token to hand the browser, only when this request had none it was issued.
                #[cfg(feature = "security")]
                csrf: csrf_cookie.as_deref(),
            },
        );

        ServeOutcome::Response {
            response,
            close_after_response,
        }
    }

    /// The `Allow` value for a 405 or an OPTIONS answer on `path`.
    ///
    /// The registered bits are the starting point, not the answer: `OPTIONS` is served on every
    /// routable path, and `HEAD` rides along with `GET` — except on a WebSocket route, whose
    /// upgrade refuses every non-`GET` before the handler, so listing an inherited `HEAD` there
    /// would advertise a method that is answered `405`.
    fn allow_header(&self, path: &str, allowed_bitmask: u64) -> String {
        let get_allowed = allowed_bitmask & Method::Get.bitmask() != 0;
        #[cfg(feature = "websocket")]
        let is_websocket = get_allowed
            && matches!(
                self.router.find(Method::Get, path),
                MatchResult::Found { handler_id, .. } if self.ws_handlers.contains_key(&handler_id)
            );
        #[cfg(not(feature = "websocket"))]
        let is_websocket = {
            let _ = path;
            false
        };
        let head_served = get_allowed && !is_websocket;
        aether_router::trie::RadixRouter::allow_header_for_target(allowed_bitmask, head_served)
    }
}

/// Inputs to [`ServiceCore::post_process`].
struct PostFix<'a> {
    /// The id the core generated for this request, moved rather than copied into the
    /// response's `X-Request-ID` field. `Arc<str>` so cloning the `RequestContext` id into
    /// this field is an atomic refcount bump, not a heap allocation.
    req_id: Arc<str>,
    origin: Option<&'a str>,
    #[cfg(feature = "compression")]
    accept_encoding: Option<&'a str>,
    is_preflight: bool,
    method: Method,
    /// The path for the access-log line. `None` whenever request logging is off: that line is
    /// the only reader that needs the path after `parts` moves into the dispatch, so `serve`
    /// copies it only when this field is `Some`.
    path: Option<&'a str>,
    logger_start: Instant,
    /// `false` on HTTP/2, where a `Connection` field in a response is invalid and a
    /// response can never decide to close a multiplexed connection.
    response_can_close: bool,
    /// This request's CSP nonce, if its policy asked for one.
    csp_nonce: Option<&'a str>,
    /// The CSRF token this response must set as a cookie, when the request carried none.
    #[cfg(feature = "security")]
    csrf: Option<&'a str>,
}

/// RFC 9110 §9.2.1 safe methods: a page may make the browser send one cross-origin without the
/// target's consent, so a token check on them protects nothing and breaks every link and probe.
#[cfg(feature = "security")]
fn is_safe_method(method: Method) -> bool {
    matches!(
        method,
        Method::Get | Method::Head | Method::Options | Method::Trace
    )
}

/// The path copy a request carries past the move into the dispatch.
///
/// Only the access-log lines read the path after the parts move, so a core with request
/// logging off copies nothing; a logged core pays one `String` per request for the line it
/// is going to print. Both log sites — this core's post-process and the HTTP/1 loop's
/// WebSocket upgrade — take their copy through here, so the rule has one definition.
pub(crate) fn log_path_copy(enabled: bool, path: &str) -> Option<String> {
    enabled.then(|| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::log_path_copy;

    #[test]
    fn the_request_path_is_copied_only_for_the_access_log() {
        assert_eq!(log_path_copy(false, "/plaintext"), None);
        assert_eq!(
            log_path_copy(true, "/plaintext").as_deref(),
            Some("/plaintext")
        );
    }
}
