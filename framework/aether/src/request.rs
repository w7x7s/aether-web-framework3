//! Per-request data: the protocol-independent parts and the handler-visible context.
//!
//! Split out of `app.rs` as part of ARCH-001. `app` re-exports both types, so
//! `aether::app::RequestContext` and every crate-internal `crate::app::RequestParts`
//! path keep resolving.

use aether_http::method::Method;
use aether_http::url::{form_decode, form_decode_cow};
use aether_middleware::ClientAddr;
use bytes::Bytes;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use crate::app::AppStateContainer;
use crate::extract::Params;
use crate::header_store::{HeaderLines, HeaderStore};

/// The protocol-independent request fields, exactly the shape [`RequestContext`] owns.
///
/// A protocol frontend builds one from its own framing (HTTP/1.1 bytes, HTTP/2 headers)
/// and the serving core turns it into a `RequestContext` through
/// [`RequestContext::from_parts`]. That is the single place the two frontends are
/// guaranteed to agree: same case-insensitive first-line dedup, same lowercase multi
/// store, same parameter decoding, so a handler cannot see a different request depending
/// on which protocol carried it.
#[doc(hidden)]
pub struct RequestParts {
    /// Arc-backed so cloning is an atomic refcount bump, not a heap allocation.
    pub raw_uri: Arc<str>,
    /// Arc-backed so cloning is an atomic refcount bump, not a heap allocation.
    pub path: Arc<str>,
    pub query_str: Option<String>,
    pub method: Method,
    /// Captured path parameters, already percent-decoded. The core fills this from the
    /// router match, which is why [`Self::with_params`] replaces rather than merges.
    pub param_map: Vec<(&'static str, String)>,
    pub(crate) header_multi: HeaderStore,
    pub body: Bytes,
    /// The lane a streaming route reads its body from; `None` on every buffered request.
    ///
    /// `Some` means the frontend dispatched this request as soon as its head was complete, so
    /// [`Self::body`] is empty by construction and the body arrives through
    /// [`Self::body_stream`]. Both frontends set it for a `route_stream` route — the HTTP/1.1 loop reads the socket into the lane, the HTTP/2 pump reads DATA frames into it —
    /// and every other route is buffered, with `body` holding the bytes.
    pub body_stream: Option<crate::request_body::RequestBody>,
    /// Arc-backed so cloning is an atomic refcount bump, not a heap allocation.
    pub request_id: Arc<str>,
    /// The numeric half of [`Self::request_id`], kept so a redacted error can reconstruct the
    /// id on the failure path instead of copying the string on every request.
    pub request_serial: u64,
    pub peer_addr: Option<SocketAddr>,
    /// Values middleware attached for the handler. Empty until something is inserted, so the
    /// per-request cost is zero allocations.
    pub extensions: crate::extensions::Extensions,
}

impl RequestParts {
    pub(crate) fn with_params(mut self, param_map: Vec<(&'static str, String)>) -> Self {
        self.param_map = param_map;
        self
    }
}

/// سياق الطلب (`RequestContext`) الممرر لكل معالج مسار (Route Handler).
///
/// يحتوي على جميع بيانات الطلب المنقاة مع ملكية منضبطة تمنع تسريبات الذاكرة (No `Box::leak`).
/// يوفر دوال مساعدة لاستخراج المعلمات، الترويسات، وفك تشفير الـ JSON بسرعة فائقة وبدون عمليات نسخ للذاكرة.
///
/// يحمل أيضًا خريطة قيم خاصة بهذا الطلب فقط (`Extensions`) تملؤها الطبقات الوسيطة (Middleware)
/// وتقرأها الدوال المعالجة — تُخصَّص عند أول إدراج، وتبقى لكل اتصال HTTP/2 خريطة منفصلة لكل تدفق.
pub struct RequestContext {
    /// Arc-backed so cloning is an atomic refcount bump, not a heap allocation.
    pub raw_uri: Arc<str>,
    /// Arc-backed so cloning is an atomic refcount bump, not a heap allocation.
    pub path: Arc<str>,
    pub query_str: Option<String>,
    pub method: Method,
    pub params: Vec<(&'static str, String)>,
    /// Every field line of the request, keyed by ASCII-lowercase field name.
    ///
    /// A field name is case-insensitive on the wire (RFC 9110 §4.2), so the store normalises the
    /// name and keeps the lines in wire order; [`Self::header`] and [`Self::header_values`] are
    /// the whole read surface, and there is no write surface. One store is the point: a second,
    /// handler-visible map would let a middleware rewrite what the next handler reads while the
    /// framework kept deciding on the parsed lines, and the two frontends would then have to agree
    /// on two representations instead of one. Middleware that wants to pass a decision to the
    /// handler uses [`Self::extensions_mut`], which is per-request and is not consulted by any
    /// framework check.
    header_multi: HeaderStore,
    pub body: Bytes,
    body_stream: Option<crate::request_body::RequestBody>,
    /// Arc-backed so cloning is an atomic refcount bump, not a heap allocation.
    pub request_id: Arc<str>,
    /// The numeric half of the id above; see [`RequestParts::request_serial`].
    request_serial: u64,
    state: Arc<AppStateContainer>,
    /// Values a [`RouteGroup`] or a mounted [`Router`] registered for this route, consulted
    /// before [`Self::state`]. `None` for every route registered plain, which is what keeps a
    /// scoped route from paying a lookup the app-wide container could not answer anyway.
    scoped_state: Option<Arc<AppStateContainer>>,
    /// The TCP peer that opened the connection, kept private so adding it did not break
    /// construction: this struct already holds private fields, so no caller outside this
    /// module could build one with a literal in the first place.
    peer_addr: Option<SocketAddr>,
    /// Same reason for privacy: the accessors below are the API, and a literal construction of
    /// this struct is impossible outside the crate either way.
    extensions: crate::extensions::Extensions,
}

impl RequestContext {
    /// Build the handler-visible request from protocol-independent parts.
    ///
    /// `state` is not part of [`RequestParts`]: it belongs to the server, not to the
    /// request, so the serving core supplies it.
    pub(crate) fn from_parts(parts: RequestParts, state: &Arc<AppStateContainer>) -> Self {
        RequestContext {
            raw_uri: parts.raw_uri,
            path: parts.path,
            query_str: parts.query_str,
            method: parts.method,
            params: parts.param_map,
            header_multi: parts.header_multi,
            body: parts.body,
            body_stream: parts.body_stream,
            request_id: parts.request_id,
            request_serial: parts.request_serial,
            state: Arc::clone(state),
            scoped_state: None,
            peer_addr: parts.peer_addr,
            extensions: parts.extensions,
        }
    }

    /// Values attached to this request by middleware, keyed by type.
    ///
    /// This is how a middleware passes a per-request decision — an authenticated principal, a
    /// resolved tenant, a rate-limit verdict — to the handler without putting it in shared state,
    /// which is process-wide and would leak one request's answer into another.
    ///
    /// ```text
    /// app.use_middleware(|mut ctx: RequestContext, next| async move {
    ///     ctx.insert_extension(Principal("hamza"));
    ///     next.run(ctx).await
    /// });
    ///
    /// app.get_async("/me", |ctx: RequestContext| async move {
    ///     match ctx.extension::<Principal>() {
    ///         Some(p) => Response::text_dynamic(p.0.to_string()),
    ///         None => Response::status(401, "Unauthorized"),
    ///     }
    /// });
    /// ```
    ///
    /// A request has exactly one owner at a time — the context moves through the chain into the
    /// handler — so nothing here is synchronised, and a value stored by one request is not
    /// reachable from another. That last part is asserted by
    /// `an_extension_set_by_middleware_reaches_the_handler` and
    /// `extensions_do_not_leak_between_requests_on_one_connection`.
    pub fn extensions(&self) -> &crate::extensions::Extensions {
        &self.extensions
    }

    /// The writable map, for `insert`/`remove`/`get_mut` in one place.
    pub fn extensions_mut(&mut self) -> &mut crate::extensions::Extensions {
        &mut self.extensions
    }

    /// Shorthand for `self.extensions().get::<T>()`.
    pub fn extension<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.extensions.get::<T>()
    }

    /// Shorthand for `self.extensions_mut().insert(value)`.
    pub fn insert_extension<T: Send + Sync + 'static>(&mut self, value: T) -> Option<T> {
        self.extensions.insert(value)
    }

    /// Shorthand for `self.extensions_mut().insert_sized(value, owned_heap)` — the same insert,
    /// with the heap behind the value declared so the request's memory registration can hold it.
    ///
    /// Use it whenever the attached value is bigger than the struct it is stored in: a parsed
    /// document, a buffered report, a decompressed asset. Without the declaration the budget sees
    /// the container and the inline size, which for a `String` is 24 bytes no matter how many
    /// megabytes the `String` points at.
    pub fn insert_extension_sized<T: Send + Sync + 'static>(
        &mut self,
        value: T,
        owned_heap: usize,
    ) -> Option<T> {
        self.extensions.insert_sized(value, owned_heap)
    }

    /// The bytes this request's extension map has asked the scheduler to register for its values.
    /// Zero when the server runs without a scheduling layer.
    pub fn extension_charged_bytes(&self) -> u64 {
        self.extensions.charged_bytes()
    }

    /// Route this request's extension charges at the handler job the scheduler admitted for it.
    /// Called by the serving core between admission and the handler call; the registration is
    /// released with that job, so a payload's bytes cannot outlive the request that made them.
    #[allow(dead_code)]
    pub(crate) fn attach_extension_charge(
        &mut self,
        layer: Arc<crate::scheduling::SchedulingLayer>,
        id: crate::scheduling::JobId,
    ) {
        self.extensions.attach_charge(layer, id);
    }

    /// The peer address of the TCP connection that carried this request.
    ///
    /// `None` only for requests synthesized outside the listener (the in-process test
    /// helpers), which is why rate limiting keys off it rather than a `Host`-derived identity.
    /// This is the *transport* peer: behind a proxy it is the proxy, not the end client, so a
    /// deployment that terminates elsewhere must forward the real address itself — and configure
    /// [`AetherApp::enable_trusted_proxies`] so that [`Self::client_addr`] reports the caller.
    pub fn peer_addr(&self) -> Option<SocketAddr> {
        self.peer_addr
    }

    /// The caller's address, with a configured trusted-proxy chain resolved.
    ///
    /// Equal to [`Self::peer_addr`]'s address when no proxy list is configured, because the
    /// transport peer is then the only address the server can vouch for. The value comes from the
    /// forwarding headers only when the peer is a listed proxy and only up to the first hop that
    /// is not one (see [`aether_middleware::TrustedProxies`]).
    pub fn client_addr(&self) -> Option<std::net::IpAddr> {
        self.extensions
            .get::<ClientAddr>()
            .map(|client| client.0)
            .or_else(|| self.peer_addr.map(|peer| peer.ip()))
    }

    /// استخراج قيمة معلمة مسار ديناميكية (Dynamic Route Parameter) مثل `:id` أو `{id}`
    pub fn param(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.as_str())
    }

    /// عرض بصري不可-negotiable (borrowed, zero-copy) لجميع معلمات المسار الملتقطة،
    /// مستعار من التخزين المملوك للطلب دون نسخ أي `String`.
    ///
    /// يُستخدم للوصول بدون تخصيص إلى قيم المعلمات عندما لا يحتاج المعالج إلى ملكيتها.
    /// للمعالجة المخصصة (مثل `Path<MyStruct>`)، استخدَم [`Path`] بدلاً من ذلك.
    pub fn params(&self) -> Params<'_> {
        Params(&self.params)
    }

    /// استخراج معلمة المسار وتحويلها تلقائياً إلى نوع رقمي أو منطقي محدد (مثل `i32`, `u64`, `bool`).
    pub fn param_parse<T: std::str::FromStr>(&self, key: &str) -> Option<T> {
        self.param(key).and_then(|v| v.parse::<T>().ok())
    }

    /// استخراج قيمة معلمة استعلام (Query Parameter) من الرابط (مثل `?page=2&filter=active`).
    ///
    /// The value is returned exactly as it appeared on the wire, still percent-encoded.
    /// Use [`Self::query_decoded`] when the value contains escapes (any non-ASCII text, a
    /// space, `&`, `=`, …).
    pub fn query(&self, key: &str) -> Option<&str> {
        let q = self.query_str.as_deref()?;
        for pair in q.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                if k == key {
                    return Some(v);
                }
            } else if pair == key {
                return Some("");
            }
        }
        None
    }

    /// استخراج معلمة استعلام مع فك تشفير الـ percent-encoding.
    ///
    /// Decoding follows `application/x-www-form-urlencoded` rules for the key and the value
    /// alike, so `+` is a space and `%D9%85` is `م`: a browser sends a field named `first name`
    /// as `first+name=...`, and that is the name this lookup must accept. Returns `None` when
    /// the key is absent; an absent value (`?flag`) yields `Some("")`.
    pub fn query_decoded(&self, key: &str) -> Option<String> {
        let q = self.query_str.as_deref()?;
        for pair in q.split('&') {
            let (k, v) = match pair.split_once('=') {
                Some((k, v)) => (k, v),
                None => (pair, ""),
            };
            if form_decode_cow(k) == key {
                return Some(form_decode(v));
            }
        }
        None
    }

    /// Parse a query parameter into a typed value (e.g. `i32`, `u64`, `bool`, etc.)
    pub fn query_parse<T: std::str::FromStr>(&self, key: &str) -> Option<T> {
        self.query(key).and_then(|v| v.parse::<T>().ok())
    }

    /// Parse a percent-decoded query parameter into a typed value.
    pub fn query_parse_decoded<T: std::str::FromStr>(&self, key: &str) -> Option<T> {
        self.query_decoded(key).and_then(|v| v.parse::<T>().ok())
    }

    /// Retrieve all query parameters as a Map
    ///
    /// Keys and values are returned raw, exactly as received. See
    /// [`Self::queries_decoded`] for the decoded form.
    pub fn queries(&self) -> HashMap<&str, &str> {
        let mut map = HashMap::new();
        if let Some(ref q) = self.query_str {
            for pair in q.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    map.insert(k, v);
                } else if !pair.is_empty() {
                    map.insert(pair, "");
                }
            }
        }
        map
    }

    /// Retrieve all query parameters, percent-decoded.
    pub fn queries_decoded(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        if let Some(ref q) = self.query_str {
            for pair in q.split('&') {
                if pair.is_empty() {
                    continue;
                }
                let (k, v) = match pair.split_once('=') {
                    Some((k, v)) => (k, v),
                    None => (pair, ""),
                };
                map.insert(form_decode(k), form_decode(v));
            }
        }
        map
    }

    /// Parses URL-encoded form data (`application/x-www-form-urlencoded`) from request body into key-value map
    pub fn form_data(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        if let Ok(body_str) = self.body_str() {
            for pair in body_str.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    let decoded_k = form_decode(k);
                    let decoded_v = form_decode(v);
                    map.insert(decoded_k, decoded_v);
                } else if !pair.is_empty() {
                    map.insert(form_decode(pair), String::new());
                }
            }
        }
        map
    }

    /// Retrieve an HTTP header case-insensitively, returning the first field line.
    ///
    /// RFC 9110 §5.2 keeps the wire order of repeated lines, so the first one is the value
    /// every layer of the server must agree on: middleware, handler and the framework's own
    /// checks all resolve a duplicated field to this line.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.lines_for(name).and_then(|values| values.first())
    }

    /// Every field the request carried, as `(lowercase name, first line)`, in wire order.
    /// Repeated lines are reachable through [`Self::header_values`].
    ///
    /// Names are normalised because RFC 9110 §4.2 makes field names case-insensitive; the wire
    /// casing is not retained, so a proxy that must reproduce it byte-for-byte should read the
    /// connection instead. This is the only enumeration surface — the store itself is private,
    /// and there is deliberately no mutable counterpart:
    ///
    /// ```compile_fail,E0609
    /// # use aether::prelude::*;
    /// # fn middleware(mut ctx: RequestContext) {
    /// // No public field to rewrite, so a guard cannot grant or revoke an upgrade by editing
    /// // the request; it has to answer with a response.
    /// ctx.headers.insert("upgrade".to_string(), "websocket".to_string());
    /// # }
    /// ```
    pub fn headers(&self) -> impl Iterator<Item = (&str, &str)> {
        self.header_multi
            .iter()
            .map(|(name, lines)| (name, lines.first().unwrap_or("")))
    }

    /// Every field line received for `name`, in wire order.
    ///
    /// RFC 9110 §5.3 treats repeated field lines as equivalent to one comma-joined line
    /// for list-valued fields. A `HashMap<String, String>` cannot represent that, so
    /// `header()` only exposes the first line; this method exposes all of them. Values are
    /// not split on commas, because a comma may legitimately be data (for example inside
    /// a cookie value or a quoted string).
    pub fn header_values(&self, name: &str) -> Vec<&str> {
        self.lines_for(name)
            .map(|values| values.iter().collect())
            .unwrap_or_default()
    }

    /// Keys of the multi store are ASCII-lowercase, so a query that is already lowercase
    /// hits directly; only a mixed-case name needs a lowercased `String` to look up.
    fn lines_for(&self, name: &str) -> Option<HeaderLines<'_>> {
        if name.bytes().all(|b| !b.is_ascii_uppercase()) {
            self.header_multi.get(name)
        } else {
            self.header_multi.get(&name.to_ascii_lowercase())
        }
    }

    /// Parse the body as an RFC 7578 `multipart/form-data` payload.
    ///
    /// The returned parts borrow from [`Self::body`], so no file contents are copied.
    /// Returns [`aether_http::multipart::MultipartError::UnsupportedContentType`] when the request
    /// is not a multipart form. The request body is already bounded by the server's configured
    /// body limit before the handler runs.
    pub fn multipart(
        &self,
    ) -> Result<aether_http::multipart::MultipartForm<'_>, aether_http::multipart::MultipartError>
    {
        aether_http::multipart::MultipartForm::parse(
            self.header("content-type").unwrap_or(""),
            &self.body,
        )
    }

    /// قراءة قيمة ملف تعريف الارتباط (Cookie) بالاسم من ترويسة `Cookie`
    ///
    /// The `Cookie` field is not a list header in the `#field` sense, but a receiver still reads
    /// repeated lines as one jar: RFC 9113 §8.2.3 lets an HTTP/2 client split `Cookie` across
    /// fields, and RFC 6265 §5.4 wraps the whole jar in one field for that reason. Reading only
    /// the first line reported a cookie the client sent as absent — and inconsistently, since
    /// [`Self::signed_cookie`] and the CSRF check already read every line. When a name is carried
    /// more than once, the first occurrence wins exactly as it does within one field;
    /// [`Self::signed_cookie`] is the accessor that refuses that ambiguity instead of choosing.
    pub fn cookie(&self, name: &str) -> Option<&str> {
        for line in self.lines_for("cookie")?.iter() {
            for part in line.split(';') {
                let trimmed = part.trim();
                if let Some((k, v)) = trimmed.split_once('=')
                    && k.trim() == name
                {
                    return Some(v.trim());
                }
            }
        }
        None
    }

    /// استخراج جسم الطلب (Body) كنص UTF-8 مباشرة بدون أي عمليات نسخ للذاكرة.
    pub fn body_str(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.body)
    }

    /// فك تشفير جسم الطلب من صيغة JSON مباشرة إلى بنية بيانات Rust محددة النوع.
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_slice(&self.body)
    }

    /// The lane a streaming route reads its body from, if this request is being streamed.
    ///
    /// `Some` exactly when the route was registered with
    /// [`AetherApp::route_stream`](crate::AetherApp::route_stream) — on both frontends: the HTTP/1.1
    /// loop and the HTTP/2 one dispatch such a route from its head and pump DATA/DATA frames into
    /// the same lane. A handler written for both reads [`Self::read_body`], which takes the lane
    /// when there is one and the buffered body otherwise.
    ///
    /// On a streamed request [`Self::body`] is **empty**: the bytes have not arrived when the
    /// handler starts. Neither `Json<T>` nor `Form<T>` works on such a route for the same reason.
    pub fn body_stream(&mut self) -> Option<&mut crate::request_body::RequestBody> {
        self.body_stream.as_mut()
    }

    /// The whole request body, up to `max` bytes, from the lane if this request is streamed and
    /// from the buffered copy otherwise.
    ///
    /// `max` is the handler's own ceiling: a route that parses a document knows how large a
    /// document it will take. The server-wide ceiling (`max_stream_body_bytes`) still applies
    /// underneath.
    ///
    /// `413` is the answer for [`BodyError::TooLarge`], and it is the handler's to give — the
    /// framework cannot answer for a handler that has not returned yet. A body over `max` is also
    /// abandoned at this point: on HTTP/1.1 the unread remainder cannot be framed as another
    /// request, so the connection closes after the response; on HTTP/2 the remainder belongs to
    /// the one stream, which the peer's own framing closes, and the connection stays usable.
    pub async fn read_body(&mut self, max: usize) -> Result<Bytes, crate::request_body::BodyError> {
        match self.body_stream.as_mut() {
            Some(stream) => stream.read_to_end(max).await,
            None if self.body.len() > max => Err(crate::request_body::BodyError::TooLarge),
            None => Ok(self.body.clone()),
        }
    }

    /// استرجاع مرجع الخدمة أو الحالة المشتركة المحقونة بنظام الـ DI عبر نوعها `T`.
    ///
    /// تُقرأ حاوية المجموعة أو الراوتر المُثبَّت على هذا المسار أولًا ثم حاوية التطبيق: القيمة
    /// الأكثر تحديدًا تفوز، وأي نوع لم تسجّله المجموعة يظلّ ظاهرًا من حالة التطبيق المشتركة.
    /// A route registered without a scope resolves exactly as it did before — one map lookup.
    pub fn state<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        if let Some(scoped) = &self.scoped_state
            && let Some(value) = scoped.get::<T>()
        {
            return Some(value);
        }
        self.state.get::<T>()
    }

    /// Attach the state container a group or mounted router registered for this route.
    ///
    /// Only the scope's own chain entry calls this, and it calls it before that scope's
    /// middleware run, so a guard registered on the group reads the same value as its handlers.
    pub(crate) fn attach_scoped_state(&mut self, overlay: Arc<AppStateContainer>) {
        self.scoped_state = Some(overlay);
    }

    /// الحصول على المعرّف الفريد لتتبع هذا الطلب (Request Trace ID).
    pub fn request_id(&self) -> &str {
        self.request_id.as_ref()
    }

    /// The numeric half of [`Self::request_id`], used by the redacted-error report.
    pub(crate) fn request_serial(&self) -> u64 {
        self.request_serial
    }
}
