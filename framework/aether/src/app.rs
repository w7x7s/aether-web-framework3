use aether_http::limits::ServerLimits;
use aether_middleware::{
    CorsMiddleware, HostValidation, LoggerMiddleware, RateLimiter, SecurityHeadersMiddleware,
    TrustedProxies,
};
use aether_router::trie::RadixRouter;
#[cfg(feature = "security")]
use aether_security::CsrfTokens;
use std::collections::HashMap;
use std::sync::Arc;

#[cfg(test)]
use std::sync::atomic::Ordering;
#[cfg(test)]
use std::time::Duration;

use crate::config::AetherConfig;
use crate::handler::HandlerEntry;

pub(crate) mod request_id;
#[cfg(test)]
pub(crate) use request_id::REQUEST_ID_CAPACITY;
#[cfg(feature = "websocket")]
pub(crate) use request_id::WS_SHUTDOWN_GRACE;
pub(crate) use request_id::{SHED_CLASSIFY_GRACE, next_request_id};

/// Trait converting various types into a unified HTTP Response.
///
pub use crate::responder::{IntoResponse, IntoResponseError};

pub use crate::state::AppStateContainer;

/// The field-name key of the request header store.
///
pub(crate) use crate::header_store::*;

pub use crate::request::RequestContext;
pub(crate) use crate::request::RequestParts;

#[cfg(feature = "websocket")]
pub use crate::middleware_chain::WsHandlerFn;
pub use crate::middleware_chain::{AsyncHandlerFn, BoxFutureResponse, MiddlewareEntry, Next};
pub(crate) use crate::middleware_chain::{
    attach_state_entry, middleware_entry, wrap_with_middleware,
};

/// The per-handler execution guard owned by a serving task. `dispatch` takes it out of
/// the scheduler and completes it when the handler returns.
#[cfg(feature = "scheduler")]
pub(crate) type HandlerGuard = Option<crate::scheduling::AdmissionGuard>;

/// When the scheduler feature is off there is no guard at all: `()` keeps every
/// call site compiling without scheduling code being present.
#[cfg(not(feature = "scheduler"))]
pub(crate) type HandlerGuard = ();

/// كائن تطبيق Aether الأساسي والمسؤول عن إدارة المسارات، البرمجيات الوسيطة، وحلقة تشغيل الخادم.
pub struct AetherApp {
    pub(crate) router: RadixRouter,
    pub(crate) handlers: HashMap<u32, HandlerEntry>,
    #[cfg(feature = "websocket")]
    pub(crate) ws_handlers: HashMap<u32, WsHandlerFn>,
    /// The middleware chain a WebSocket route must clear before its handshake is validated.
    /// Stored per route and unfolded at serve time, because the chain's terminal here hands the
    /// request to the socket instead of answering it, so it cannot be pre-bound at registration.
    #[cfg(feature = "websocket")]
    pub(crate) ws_middleware: HashMap<u32, Arc<Vec<MiddlewareEntry>>>,
    /// The subprotocols a WebSocket route accepts, in the route's preference order. Absent means
    /// the route declared none, so a client's offer is ignored rather than negotiated.
    #[cfg(feature = "websocket")]
    pub(crate) ws_subprotocols: HashMap<u32, Arc<Vec<String>>>,
    /// Routes registered to consume their body as it arrives. Empty unless `route_stream` is
    /// used, and the HTTP/1 loop checks the emptiness before it looks at any head twice.
    pub(crate) streaming_routes: std::collections::HashSet<u32>,
    pub(crate) next_id: u32,
    pub(crate) limits: ServerLimits,
    pub(crate) state: AppStateContainer,
    pub(crate) cors: Option<CorsMiddleware>,
    #[cfg(feature = "compression")]
    pub(crate) compression: Option<aether_middleware::CompressionMiddleware>,
    pub(crate) security: Option<SecurityHeadersMiddleware>,
    pub(crate) host_validation: Option<HostValidation>,
    pub(crate) trusted_proxies: Option<Arc<TrustedProxies>>,
    pub(crate) rate_limit: Option<Arc<RateLimiter>>,
    /// The CSRF layer, app-wide when configured: a per-route opt-in would leave every route the
    /// operator forgot to list unprotected, which is the opposite of what this layer is for.
    #[cfg(feature = "security")]
    pub(crate) csrf: Option<Arc<CsrfTokens>>,
    pub(crate) logger: LoggerMiddleware,
    pub(crate) user_middleware: Vec<MiddlewareEntry>,
    pub(crate) config: AetherConfig,
    #[cfg(feature = "websocket")]
    pub(crate) websocket_limits: aether_websocket::WebSocketLimits,
    pub(crate) scheduling: Option<Arc<crate::scheduling::SchedulingLayer>>,
    #[cfg(feature = "tls")]
    pub(crate) tls: Option<crate::tls::TlsAcceptor>,
    #[cfg(feature = "http2")]
    pub(crate) h2c: bool,
}

impl Default for AetherApp {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) use crate::conn::*;
pub use crate::server::{AetherServer, RouteGroup, Router};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scheduling::{CONN_BUF_INITIAL_CAPACITY, WRITE_BUF_INITIAL_CAPACITY};
    use aether_core::error::AetherError;
    use aether_http::method::Method;
    use aether_http::response::Response;
    use bytes::Bytes;
    use bytes::BytesMut;

    fn defaults() -> (String, u16) {
        let c = AetherConfig::default();
        (c.host, c.port)
    }

    fn listen(addr: &str) -> (String, u16) {
        let mut c = AetherConfig::default();
        apply_listen_addr(&mut c, addr).expect("address must parse");
        (c.host, c.port)
    }

    #[test]
    fn listen_addr_forms_select_the_requested_host_and_port() {
        let (dh, dp) = defaults();
        assert_eq!(listen("127.0.0.1:8080"), ("127.0.0.1".to_string(), 8080));
        assert_eq!(listen("[::1]:8080"), ("::1".to_string(), 8080));
        assert_eq!(listen("[::1]"), ("::1".to_string(), dp));
        assert_eq!(listen("0.0.0.0"), ("0.0.0.0".to_string(), dp));
        assert_eq!(listen("3000"), (dh.clone(), 3000));
    }

    #[test]
    fn bare_ipv6_literal_keeps_its_address_instead_of_losing_a_group() {
        let (_, dp) = defaults();
        // `::1` once split into host `::` and port 1, binding somewhere else entirely.
        assert_eq!(listen("::1"), ("::1".to_string(), dp));
        assert_eq!(listen("::"), ("::".to_string(), dp));
        // `::1:3000` is itself a valid address, so an unbracketed port is not recoverable.
        assert_eq!(listen("::1:3000"), ("::1:3000".to_string(), dp));
    }

    fn active_workers(app: &AetherApp) -> usize {
        let runtime = app.build_runtime().expect("runtime");
        runtime.block_on(async { tokio::runtime::Handle::current().metrics().num_workers() })
    }

    /// `workers` reached the banner and nothing else: `AETHER_WORKERS` was parsed, displayed and
    /// ignored. The count given to `build_runtime` is now the count Tokio starts.
    #[test]
    fn build_runtime_starts_the_configured_number_of_workers() {
        let config = AetherConfig {
            workers: 3,
            ..AetherConfig::default()
        };
        assert_eq!(active_workers(&AetherApp::with_config(config)), 3);
    }

    #[test]
    fn zero_workers_is_served_by_one_instead_of_a_builder_error() {
        let config = AetherConfig {
            workers: 0,
            ..AetherConfig::default()
        };
        assert_eq!(active_workers(&AetherApp::with_config(config)), 1);
    }

    /// `run` builds a runtime, so it must refuse to be called from inside one — the alternative
    /// is Tokio's "Cannot start a runtime from within a runtime" panic in the caller's face.
    #[test]
    fn run_refuses_to_nest_inside_an_existing_runtime() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let error = runtime
            .block_on(async { AetherApp::new().run("127.0.0.1:0") })
            .expect_err("run must refuse a nested runtime");
        assert!(error.to_string().contains("listen"), "{error}");
    }

    /// `AetherConfig` is what an operator sets, `ServerLimits` is what the frontends enforce. The
    /// one derivation between them must carry every configurable bound: a field dropped here is a
    /// number that is configured, documented, and never used.
    #[test]
    fn config_derivation_carries_the_header_and_stream_bounds() {
        let server_default = ServerLimits::default();
        let from_default = AetherApp::limits_for(&AetherConfig::default());
        // The whole struct, field by field: a default that quietly moved would fail here rather
        // than only showing up as a changed limit in production.
        assert_eq!(from_default.max_body_bytes, server_default.max_body_bytes);
        assert_eq!(
            from_default.max_header_bytes,
            server_default.max_header_bytes
        );
        assert_eq!(
            (
                from_default.max_headers_count,
                from_default.max_concurrent_streams
            ),
            (
                server_default.max_headers_count,
                server_default.max_concurrent_streams
            ),
            "the default configuration must not restate a bound the server already carries"
        );
        assert_eq!(from_default.request_timeout, server_default.request_timeout);
        assert_eq!(from_default.receive_timeout, server_default.receive_timeout);
        assert_eq!(from_default.write_timeout, server_default.write_timeout);
        assert_eq!(
            from_default.keep_alive_timeout,
            server_default.keep_alive_timeout
        );
        // Fields `AetherConfig` does not carry must survive the derivation untouched.
        assert_eq!(from_default.max_connections, server_default.max_connections);
        assert_eq!(from_default.read_timeout, server_default.read_timeout);
        assert_eq!(
            from_default.tls_handshake_timeout,
            server_default.tls_handshake_timeout
        );

        let configured = AetherConfig {
            max_headers_count: 7,
            max_concurrent_streams: 3,
            max_receive_time: Duration::from_secs(2),
            ..AetherConfig::default()
        };
        let from_configured = AetherApp::limits_for(&configured);
        assert_eq!(
            (
                from_configured.max_headers_count,
                from_configured.max_concurrent_streams
            ),
            (7, 3)
        );
        assert_eq!(
            (
                from_configured.receive_timeout,
                from_configured.request_timeout
            ),
            (Duration::from_secs(2), server_default.request_timeout),
            "the receive budget is its own field, and the handler budget is untouched"
        );
        assert_eq!(
            from_configured.max_body_bytes,
            server_default.max_body_bytes
        );

        // The second site, not just the first: `bind_with_config` re-derives through
        // `apply_config`, which used to keep the limits of whichever config the app was built
        // with. Both now go through the same function, and this is what shows it.
        let mut app = AetherApp::new();
        app.apply_config(configured.clone());
        assert_eq!(
            (
                app.limits.max_headers_count,
                app.limits.max_concurrent_streams
            ),
            (7, 3),
            "`apply_config` left the limits it derived at construction in place"
        );
        assert_eq!(app.config.max_concurrent_streams, 3);
    }

    #[test]
    fn non_numeric_port_is_an_error_not_a_silent_default() {
        let mut c = AetherConfig::default();
        assert!(apply_listen_addr(&mut c, "127.0.0.1:http").is_err());
        assert!(apply_listen_addr(&mut c, "127.0.0.1:70000").is_err());
    }

    /// The E1001 hint once ordered every reader to run `lsof … | xargs kill -9` — commands that do
    /// not exist on the only platform this tree builds — about port 3000 whatever had actually
    /// failed. Asserted by content, not by shape: the commands named, and the port carried.
    #[test]
    fn bind_advice_names_the_failed_port_and_a_command_this_platform_has() {
        let advice = port_holder_advice(8123).join("\n");
        assert!(
            advice.contains("8123"),
            "advice lost the failing port: {advice}"
        );
        assert!(
            !advice.contains("3000"),
            "advice hard-codes a port: {advice}"
        );
        if cfg!(windows) {
            assert!(
                advice.contains("netstat") && advice.contains("taskkill"),
                "Windows advice names no command Windows has: {advice}"
            );
            assert!(
                !advice.contains("lsof"),
                "Windows advice says lsof: {advice}"
            );
            // Unfiltered, `findstr :PORT` also matches TIME_WAIT clients connecting TO that port,
            // and their PID column is 0 — the advice would send the reader to kill the System
            // process. Measured against a live server on 3215, which is where this came from.
            assert!(
                advice.contains("LISTENING"),
                "Windows advice can name a connection, not a holder: {advice}"
            );
        } else {
            assert!(
                advice.contains("lsof"),
                "non-Windows advice lost lsof: {advice}"
            );
        }
        let change = port_change_advice(8123);
        assert!(
            change.contains("AETHER_PORT=8124"),
            "alternative port: {change}"
        );
    }

    fn multi(pairs: &[(&str, &[&str])]) -> HeaderStore {
        let mut map = HeaderStore::default();
        for (name, values) in pairs {
            for value in *values {
                map.push_line(intern_field_name(name), value);
            }
        }
        map
    }

    /// The table is the matching side of a case-insensitive lookup, so every entry must be the
    /// canonical lowercase spelling, a non-empty token, and listed once: a duplicate lengthens the
    /// scan, and an uppercase entry would be unreachable by the comparisons it is meant to win.
    #[test]
    fn interned_field_names_are_lowercase_unique_tokens() {
        let mut seen: Vec<&str> = Vec::new();
        for name in INTERNED_FIELD_NAMES {
            assert!(!name.is_empty(), "empty entry");
            assert!(
                name.bytes().all(|b| !b.is_ascii_uppercase()),
                "{name:?} is not lowercase"
            );
            assert!(
                name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
                "{name:?} is not an RFC 9110 token"
            );
            assert!(!seen.contains(name), "{name:?} listed twice");
            seen.push(name);
        }
    }

    /// The allocation this table exists to remove is the per-line name `String`. A known name must
    /// therefore come back borrowed whatever casing the wire used; an owned answer here is the
    /// allocation the change was supposed to remove.
    #[test]
    fn a_known_name_is_interned_whatever_its_wire_casing() {
        for name in [
            "host",
            "Host",
            "HOST",
            "user-agent",
            "User-Agent",
            "CONTENT-LENGTH",
        ] {
            match intern_field_name(name) {
                HeaderName::Borrowed(interned) => {
                    assert_eq!(interned, name.to_ascii_lowercase(), "{name}");
                }
                HeaderName::Owned(owned) => panic!("{name} interned as an owned {owned:?}"),
            }
        }
    }

    /// An unknown name keeps the pre-table behaviour, and the key it produces is still the
    /// lowercase spelling every lookup uses.
    #[test]
    fn an_unknown_name_is_owned_lowercase() {
        for name in ["x-custom-thing", "X-Custom-Thing"] {
            match intern_field_name(name) {
                HeaderName::Owned(owned) => assert_eq!(owned, "x-custom-thing", "{name}"),
                HeaderName::Borrowed(interned) => {
                    panic!("{name} was interned as {interned:?}")
                }
            }
        }
    }

    /// Interning compares whole names, not substrings: a field that merely contains a known name
    /// must not be filed under it, or `X-Host-Chain` would answer a `host` lookup.
    #[test]
    fn near_misses_are_not_interned() {
        for name in [
            "hostile",
            "xhost",
            "hosts",
            "x-origin",
            "orientation",
            "accepts",
        ] {
            match intern_field_name(name) {
                HeaderName::Owned(owned) => assert_eq!(owned, name),
                HeaderName::Borrowed(interned) => {
                    panic!("{name} must not match the entry {interned:?}")
                }
            }
        }
    }

    /// Two spellings of one field must land on one key with both lines in wire order: that is what
    /// `header()` resolving to the first line and `header_values()` returning both depend on.
    #[test]
    fn two_spellings_of_one_name_share_one_store_key() {
        let mut store = HeaderStore::default();
        store.push_line(intern_field_name("Host"), "a.example");
        store.push_line(intern_field_name("HOST"), "b.example");
        assert_eq!(store.iter().count(), 1);
        assert_eq!(header_first(&store, "host").as_deref(), Some("a.example"));
        assert_eq!(
            store.get("host").map(|lines| lines.len()),
            Some(2),
            "both wire lines must survive under the one key"
        );
    }

    /// A head with more distinct names than the inline array holds spills the entries to the heap;
    /// every name must still own its own lines, in wire order, after the spill and after a later
    /// append grows the value buffer. The ranges are offsets into the buffer, so a copied or
    /// reallocated entry array would otherwise hand one name another name's bytes.
    #[test]
    fn a_head_past_the_inline_capacity_still_groups_its_lines() {
        let mut store = HeaderStore::default();
        for index in 0..(INLINE_HEADER_FIELDS + 4) {
            let name = format!("x-field-{index}");
            store.push_line(intern_field_name(&name), &format!("v{index}"));
        }
        // A second line on the first name, after the entry array has spilled.
        store.push_line(intern_field_name("x-field-0"), "second");

        assert_eq!(store.iter().count(), INLINE_HEADER_FIELDS + 4);
        assert_eq!(
            store
                .get("x-field-0")
                .map(|lines| lines.iter().collect::<Vec<_>>()),
            Some(vec!["v0", "second"])
        );
        for index in 1..(INLINE_HEADER_FIELDS + 4) {
            let name = format!("x-field-{index}");
            let expected = format!("v{index}");
            assert_eq!(
                store
                    .get(&name)
                    .map(|lines| lines.iter().collect::<Vec<_>>()),
                Some(vec![expected.as_str()]),
                "{name} lost its line or took another field's bytes"
            );
        }
    }

    /// The request-id buffer is sized for the longest id the format can produce, so the write
    /// cannot grow it and charge a second allocation to the request.
    #[test]
    fn the_request_id_buffer_fits_the_longest_id() {
        let longest = format!("req_{:012x}", u64::MAX);
        assert!(
            REQUEST_ID_CAPACITY >= longest.len(),
            "capacity {REQUEST_ID_CAPACITY} cannot hold {}/{longest:?}",
            longest.len()
        );
        let (serial, id) = next_request_id(true);
        assert_eq!(id, format!("req_{serial:012x}"));
    }

    #[test]
    fn duplicated_single_value_fields_resolve_to_the_first_wire_line() {
        let headers = multi(&[("origin", &["https://a.example", "https://b.example"])]);
        assert_eq!(
            header_first(&headers, "origin").as_deref(),
            Some("https://a.example")
        );
        assert_eq!(header_first(&headers, "missing"), None);
    }

    #[test]
    fn connection_tokens_are_read_per_token_not_per_line() {
        assert!(connection_has_token(
            &multi(&[("connection", &["keep-alive, close"])]),
            "close"
        ));
        assert!(connection_has_token(
            &multi(&[("connection", &["\u{FFFD}close", "close"])]),
            "close"
        ));
        assert!(!connection_has_token(
            &multi(&[("connection", &["keep-alive"])]),
            "close"
        ));
    }

    /// More field lines than the inline capacity must spill to the heap without losing one:
    /// a list-valued field is comma-joined across *every* line (RFC 9110 §5.3).
    #[test]
    fn lines_beyond_the_inline_capacity_are_still_all_read() {
        let headers = multi(&[
            (
                "accept-encoding",
                &["gzip", "br", "zstd", "deflate", "identity"],
            ),
            ("cookie", &["a=1", "b=2", "c=3", "d=4", "e=5", "f=6"]),
        ]);
        assert_eq!(
            header_value_multi(&headers, "accept-encoding").as_deref(),
            Some("gzip, br, zstd, deflate, identity")
        );
        assert_eq!(header_first(&headers, "cookie").as_deref(), Some("a=1"));
        assert!(connection_has_token(
            &multi(&[("connection", &["keep-alive", "Upgrade", "close"])]),
            "close"
        ));
    }

    /// A connection that has read nothing must still cost exactly its base: the 8 KiB block
    /// allocated before the first byte is what `CONN_BASE_MEMORY` pays for, so pricing
    /// capacity may not push the idle charge (and therefore the admitted-connection count at
    /// the default budget) above what it was while len was charged.
    #[test]
    fn fresh_buffer_adds_nothing_to_the_base_charge() {
        let buf = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
        assert_eq!(buf.capacity(), CONN_BUF_INITIAL_CAPACITY);
        assert_eq!(conn_buffer_charge(&buf), 0);
    }

    /// `bytes` hands out a block, not a length: growing an 8 KiB buffer in 8 KiB reads to
    /// hold 1.5 MiB reserves 2 MiB. The registration must follow the block, which is the
    /// memory the process really holds.
    #[test]
    fn buffer_charge_follows_the_reserved_block_not_the_bytes_written() {
        let mut buf = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
        for _ in 0..(1_572_864 / 8192) {
            buf.extend_from_slice(&[7u8; 8192]);
        }
        assert_eq!(buf.len(), 1_572_864);
        assert_eq!(
            buf.capacity(),
            2 * 1_024 * 1024,
            "the doubling measured for bytes 1.12.1 is what this pricing assumes"
        );
        assert_eq!(
            conn_buffer_charge(&buf),
            (2 * 1_024 * 1024 - CONN_BUF_INITIAL_CAPACITY) as u64,
            "reserved bytes below the written length were not priced"
        );
        assert!(conn_buffer_charge(&buf) > buf.len() as u64);
    }

    /// The block that doubled for one body stays doubled: `split_to` reclaims the front, it
    /// does not shrink the allocation. So an emptied oversized buffer is replaced, otherwise
    /// an honest capacity price would tax an idle keep-alive socket forever for a single
    /// earlier upload — and the RSS is real until the block is handed back.
    #[test]
    fn emptied_oversized_buffer_is_released_when_the_request_is_done() {
        let mut buf = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
        // The read loop's shape matters: 8 KiB per read doubles the block, while one big
        // `extend_from_slice` grows it to fit exactly and leaves nothing to reclaim.
        for _ in 0..(1_572_864 / 8192) {
            buf.extend_from_slice(&[7u8; 8192]);
        }
        let _ = buf.split_to(1_572_864);
        assert!(buf.is_empty());
        assert!(
            buf.capacity() > 2 * CONN_BUF_INITIAL_CAPACITY,
            "precondition: split_to reclaims the front, it does not shrink the block (got {})",
            buf.capacity()
        );

        if buf.is_empty() && buf.capacity() > 2 * CONN_BUF_INITIAL_CAPACITY {
            buf = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
        }
        assert_eq!(conn_buffer_charge(&buf), 0);
    }

    /// The response side starts where the read side finished: a connection that has only ever
    /// written small answers must cost nothing above its base, or the honest capacity price
    /// would tax every idle keep-alive socket for a block it never grew.
    #[test]
    fn fresh_write_buffer_adds_nothing_to_the_base_charge() {
        let buf = BytesMut::with_capacity(WRITE_BUF_INITIAL_CAPACITY);
        assert_eq!(buf.capacity(), WRITE_BUF_INITIAL_CAPACITY);
        assert_eq!(write_buffer_charge(&buf), 0);
        let read = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
        assert_eq!(conn_buffered_charge(&read, &buf), 0);
    }

    /// A 2 MiB answer is serialized into `write_buf` before `write_all` hands it to the socket,
    /// and the block it reserves is larger than the bytes it holds. Both blocks are the
    /// connection's real RSS, so the charge is the sum, not the read block alone.
    #[test]
    fn a_large_answer_is_priced_by_the_block_it_reserved() {
        let mut write = BytesMut::with_capacity(WRITE_BUF_INITIAL_CAPACITY);
        for _ in 0..(1_572_864 / 1024) {
            write.extend_from_slice(&[7u8; 1024]);
        }
        assert_eq!(write.len(), 1_572_864);
        assert_eq!(
            write.capacity(),
            2 * 1_024 * 1024,
            "the doubling measured for bytes 1.12.1 is what this pricing assumes"
        );
        assert_eq!(
            write_buffer_charge(&write),
            (2 * 1_024 * 1024 - WRITE_BUF_INITIAL_CAPACITY) as u64
        );
        assert!(write_buffer_charge(&write) > write.len() as u64);

        let mut read = BytesMut::with_capacity(CONN_BUF_INITIAL_CAPACITY);
        read.extend_from_slice(&[1u8; 4096]);
        assert_eq!(
            conn_buffered_charge(&read, &write),
            conn_buffer_charge(&read) + write_buffer_charge(&write),
            "one of the two buffers was priced out of the registration"
        );
    }

    /// `clear()` reclaims the length, never the block, so the release has to replace the
    /// buffer. Under the doubled headroom the block is kept: a connection answering many
    /// small responses must not reallocate per answer.
    #[test]
    fn oversized_write_buffer_is_handed_back_and_small_ones_are_kept() {
        let mut write = BytesMut::with_capacity(WRITE_BUF_INITIAL_CAPACITY);
        for _ in 0..(1_572_864 / 1024) {
            write.extend_from_slice(&[7u8; 1024]);
        }
        write.clear();
        assert!(write.capacity() > 2 * WRITE_BUF_INITIAL_CAPACITY);

        let kept = write.capacity();
        let mut small = BytesMut::with_capacity(WRITE_BUF_INITIAL_CAPACITY);
        small.extend_from_slice(b"HTTP/1.1 200 OK\r\n\r\nok");
        small.clear();
        release_oversized_write_buf(&mut small);
        assert_eq!(
            small.capacity(),
            WRITE_BUF_INITIAL_CAPACITY,
            "a buffer inside the headroom must survive untouched"
        );

        release_oversized_write_buf(&mut write);
        assert_eq!(write.capacity(), WRITE_BUF_INITIAL_CAPACITY);
        assert_eq!(write_buffer_charge(&write), 0);
        assert!(kept > 2 * WRITE_BUF_INITIAL_CAPACITY);
    }

    struct Shadowed(&'static str);
    struct AppOnly(&'static str);
    struct NeverRegistered;

    fn bare_ctx(state: &Arc<AppStateContainer>) -> RequestContext {
        RequestContext::from_parts(
            RequestParts {
                raw_uri: "/x".into(),
                path: "/x".into(),
                query_str: None,
                method: Method::Get,
                param_map: Vec::new(),
                header_multi: HeaderStore::default(),
                body: Bytes::new(),
                body_stream: None,
                request_id: "t".into(),
                request_serial: 1,
                peer_addr: None,
                extensions: crate::extensions::Extensions::new(),
            },
            state,
        )
    }

    fn app_container() -> Arc<AppStateContainer> {
        let mut container = AppStateContainer::new();
        container.insert(Shadowed("app"));
        container.insert(AppOnly("app"));
        Arc::new(container)
    }

    /// The resolution rule of a scoped route: the scope's own value wins for the type it
    /// registered, and every type it never mentions still comes from the app.
    ///
    /// Both halves are the contract. Answering the shadowed type from the app container would
    /// make a mount a no-op; answering an unshadowed type from the overlay's absence would make
    /// a mount hide the application's own services, which is the failure mode that turns a
    /// sub-app into a wall instead of a feature.
    #[test]
    fn the_scoped_overlay_answers_its_own_type_and_the_app_answers_the_rest() {
        let app = app_container();
        let mut ctx = bare_ctx(&app);
        assert_eq!(ctx.state::<Shadowed>().unwrap().0, "app");
        assert_eq!(ctx.state::<AppOnly>().unwrap().0, "app");

        let mut overlay = AppStateContainer::new();
        overlay.insert(Shadowed("scoped"));
        ctx.attach_scoped_state(Arc::new(overlay));

        assert_eq!(ctx.state::<Shadowed>().unwrap().0, "scoped");
        assert_eq!(
            ctx.state::<AppOnly>().unwrap().0,
            "app",
            "a scope that never mentions a type must not hide the app's value for it"
        );
        assert!(ctx.state::<NeverRegistered>().is_none());
    }

    /// A group that registered neither state nor middleware contributes no chain entry, so its
    /// routes are compiled to exactly the chain a plain registration gets. With state alone the
    /// entry is the overlay and it sits **in front of** the group's own middleware, which is what
    /// lets a guard read the same value as the handler it guards.
    #[test]
    fn a_scope_contributes_one_entry_for_state_and_none_for_nothing() {
        let mut app = AetherApp::new();
        app = app.group("/bare", |g| {
            assert!(
                g.scope().is_empty(),
                "an empty group must not add a layer to its routes"
            );
        });
        app = app.group("/state", |g| {
            g.manage(Shadowed("scoped"));
            assert_eq!(g.scope().len(), 1, "state alone costs one entry");
        });
        app.group("/both", |g| {
            g.manage(Shadowed("scoped"));
            g.use_middleware(|ctx, next| async move { next(ctx).await });
            assert_eq!(g.scope().len(), 2, "state plus one guard is two entries");
        });
    }

    /// The overlay entry runs before the scope's middleware, and the app-wide stack still runs
    /// before the overlay. Reordering these two is invisible to any test that only reads state in
    /// a handler, so the chain itself is driven here.
    #[tokio::test]
    async fn the_overlay_reaches_the_scope_middleware_and_not_the_app_stack() {
        let seen = Arc::new(std::sync::Mutex::new(Vec::<&'static str>::new()));
        let mut app = AetherApp::new();
        app = app.manage(Shadowed("app"));
        app = app.use_middleware({
            let seen = Arc::clone(&seen);
            move |ctx: RequestContext, next: Next| {
                let seen = Arc::clone(&seen);
                async move {
                    seen.lock()
                        .unwrap()
                        .push(ctx.state::<Shadowed>().unwrap().0);
                    next(ctx).await
                }
            }
        });
        let scoped_id = app.next_id;
        app = app.group("/g", |g| {
            g.manage(Shadowed("scoped"));
            g.use_middleware({
                let seen = Arc::clone(&seen);
                move |ctx: RequestContext, next: Next| {
                    let seen = Arc::clone(&seen);
                    async move {
                        seen.lock()
                            .unwrap()
                            .push(ctx.state::<Shadowed>().unwrap().0);
                        next(ctx).await
                    }
                }
            });
            g.get_async("/x", {
                let seen = Arc::clone(&seen);
                move |ctx: RequestContext| {
                    let seen = Arc::clone(&seen);
                    async move {
                        seen.lock()
                            .unwrap()
                            .push(ctx.state::<Shadowed>().unwrap().0);
                        "ok"
                    }
                }
            });
        });

        let chain = app.handlers.get(&scoped_id).expect("the scoped route");
        chain.clone().run(bare_ctx(&app_container())).await;
        assert_eq!(
            seen.lock().unwrap().clone(),
            vec!["app", "scoped", "scoped"],
            "the app stack must see the app's value, the scope's guard and handler the scope's"
        );
    }

    /// A nested group shares its parent's container until it registers a value of its own, and
    /// the first write copies out instead of editing the shared map. Mutating in place would
    /// publish the inner value to every route of the outer group — a leak one level up that no
    /// wire test of the inner route can see.
    #[test]
    fn a_child_group_copies_the_container_out_on_its_first_value() {
        let app = AetherApp::new();
        app.group("/outer", |outer| {
            outer.manage(Shadowed("outer"));
            let outer_state = Arc::as_ptr(&outer.state);
            outer.group("/inner", |inner| {
                assert_eq!(
                    Arc::as_ptr(&inner.state),
                    outer_state,
                    "a child must share its parent's container, not clone it per level"
                );
                inner.manage(Shadowed("inner"));
                assert_ne!(
                    Arc::as_ptr(&inner.state),
                    outer_state,
                    "registering a value must not write through the shared handle"
                );
            });
            assert_eq!(
                outer.state.get::<Shadowed>().unwrap().0,
                "outer",
                "the inner value leaked into the outer group"
            );
        });
    }

    /// `IntoResponseError` picks the status in this crate and `AetherError::error_code` picks the
    /// code in `aether-core`. Their agreement was documented on `error_code` and checked nowhere:
    /// `typed_handler_errors_answer_their_own_class` covers four variants on the wire, and the
    /// rest could drift one variant at a time. This walks every variant through the *conversion*
    /// and reads the status, the code in the JSON body, the detail and the redaction together —
    /// the four facts that made PROB-0009 a contradiction rather than a typo.
    #[test]
    fn every_aether_error_answers_the_status_class_its_code_names() {
        let expected: [(AetherError, u16, &str); 12] = [
            (AetherError::HeaderTooLarge, 431, "E3002"),
            (AetherError::BodyLimitExceeded, 413, "E3002"),
            (AetherError::MalformedRequest, 400, "E3001"),
            (AetherError::UnsupportedExpectation, 417, "E3003"),
            (AetherError::RouteNotFound, 404, "E2002"),
            (AetherError::MethodNotAllowed, 405, "E2003"),
            (
                AetherError::ValidationFailed("bad".to_string()),
                400,
                "E4002",
            ),
            (
                AetherError::DependencyCycleDetected("cycle".to_string()),
                500,
                "E5001",
            ),
            (AetherError::Timeout, 504, "E5002"),
            (
                AetherError::Io(std::io::Error::other("disk says no")),
                500,
                "E5002",
            ),
            (
                AetherError::Serialization("missing".to_string()),
                400,
                "E4001",
            ),
            (AetherError::Custom("nope".to_string()), 400, "E4003"),
        ];

        for (error, status, code) in expected {
            assert_eq!(error.error_status(), status, "{error:?}");
            assert_eq!(error.error_code().code_str(), code, "{error:?}");
            assert_eq!(
                error.to_diagnostic().code.code_str(),
                code,
                "the developer's diagnostic and the wire body must name one code: {error:?}"
            );

            let internal = status >= 500;
            assert_eq!(
                internal,
                code.starts_with("E5"),
                "a {} status carries {}: {error:?}",
                if internal { "5xx" } else { "4xx" },
                code
            );
            assert_eq!(
                error.error_detail().is_some(),
                !internal,
                "a 5xx body must redact its detail and a 4xx must send it: {error:?}"
            );
            assert_eq!(
                error.redacted_detail().is_some(),
                internal,
                "only a redacted 5xx detail reaches the error reporter: {error:?}"
            );

            let response = Result::<&'static str, AetherError>::Err(error).into_response();
            assert_eq!(response.status, status);
            let body = String::from_utf8_lossy(&response.body);
            assert!(
                body.contains(&format!("\"code\":\"{code}\"")),
                "the answer's own code is missing from its body: {body}"
            );
            if internal {
                assert!(
                    !body.contains("disk says no"),
                    "an internal detail reached the wire: {body}"
                );
            }
        }
    }

    /// A middleware-free sync route keeps its closure instead of erasing it into a boxed future.
    /// The erased shape carries the whole request context in the box, so the registration shape
    /// is what makes the route body cost no heap block; a route with middleware still needs the
    /// erased form, because the chain's continuation is typed as a boxed future.
    #[test]
    fn a_sync_route_keeps_its_body_only_without_middleware() {
        let plain = AetherApp::new().get("/plain", |_ctx: RequestContext| Response::text("ok"));
        assert_eq!(plain.handlers.len(), 1, "one route, one entry");
        assert!(
            matches!(plain.handlers.values().next(), Some(HandlerEntry::Sync(_))),
            "a route with no middleware must keep the sync body"
        );

        let guarded = AetherApp::new().route_sync_with(
            Method::Get,
            "/guarded",
            |req: RequestContext, next: Next| async move { next(req).await },
            |_ctx: RequestContext| Response::text("ok"),
        );
        assert!(
            matches!(
                guarded.handlers.values().next(),
                Some(HandlerEntry::Async(_))
            ),
            "a route with middleware hands its body to the chain as an erased future"
        );
    }

    /// The sync body runs on the first poll of its future, not when the future is built.
    /// Dispatch relies on this: it builds the future where no request scope or panic guard is
    /// active and polls it inside both, so a call that ran before the poll would leave the
    /// scope and escape the guard.
    #[test]
    fn a_sync_route_answers_on_the_first_poll_not_when_its_future_is_built() {
        static RAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let app = AetherApp::new().get("/sync", |_ctx: RequestContext| {
            RAN.store(true, Ordering::SeqCst);
            Response::text("ok")
        });
        let entry = app
            .handlers
            .values()
            .next()
            .expect("the registered route")
            .clone();
        let waker = std::task::Waker::noop();
        let mut cx = std::task::Context::from_waker(waker);
        let mut run = std::pin::pin!(entry.run(bare_ctx(&app_container())));
        assert!(
            !RAN.load(Ordering::SeqCst),
            "building the dispatch future must not run the handler"
        );
        let response = match run.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(response) => response,
            std::task::Poll::Pending => panic!("a sync route has nothing to await"),
        };
        assert!(
            RAN.load(Ordering::SeqCst),
            "the first poll must run the handler"
        );
        assert_eq!(response.status, 200);
        assert_eq!(&response.body[..], b"ok");
    }

    /// The scheduler is insurance, not a default: nothing is admitted through it unless
    /// the application asked for it.
    #[cfg(feature = "scheduler")]
    #[test]
    fn scheduling_is_off_until_requested() {
        assert!(AetherApp::new().scheduling().is_none());
        let app = AetherApp::new().with_scheduling_resources(
            crate::SchedulingConfig::default(),
            crate::SchedulingResourceConfig::default(),
        );
        assert!(app.scheduling().is_some());
    }
}
