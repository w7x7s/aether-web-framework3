//! Request-scoped extensions, end to end over the HTTP/1.1 frontend.
//!
//! The unit tests in `aether/src/extensions.rs` cover the type-map itself. What these wire tests
//! have to prove is the part a type-map alone cannot: that a value inserted by a middleware on a
//! real connection is the *same request's* value by the time the handler runs, that nothing is
//! pre-populated for a request that nobody served, and that one connection carrying several
//! requests does not carry one request's values into the next.

use aether::prelude::*;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// A per-request value deliberately **not** `Clone`: storing it proves the map does not require
/// cloning (which would silently forbid the common case of a handler taking ownership).
struct Principal(String);

/// A second type, so a test can show two middlewares coexist rather than overwrite.
struct Tenant(u32);

fn marked_app() -> AetherApp {
    let mut app = AetherApp::new();
    app.use_middleware(|mut req: RequestContext, next: Next| async move {
        // Stamps only an authenticated-looking request, which is what an auth middleware really
        // does — and what makes the "no marker" case below a test of absence rather than of an
        // empty value.
        if let Some(marker) = req.header("x-marker") {
            let marker = marker.to_string();
            req.insert_extension(Principal(format!("mw:{marker}")));
        }
        next(req).await
    });
    app.get_async("/who", |req: RequestContext| async move {
        match req.extension::<Principal>() {
            Some(principal) => Response::text_dynamic(principal.0.clone()),
            None => Response::text_dynamic("none".to_string()),
        }
    });
    app
}

#[tokio::test]
async fn an_extension_set_by_middleware_reaches_the_handler() {
    let client = TestClient::start(marked_app()).await;
    let served = client.get("/who").header("X-Marker", "alpha").send().await;
    assert_eq!(served.status, 200);
    assert_eq!(served.text(), "mw:alpha");

    // The negative half on the same server: the middleware ran and chose not to stamp, so the
    // handler must read an absent extension.
    let unstamped = client.get("/who").send().await;
    assert_eq!(unstamped.text(), "none");
    client.shutdown().await;
}

#[tokio::test]
async fn two_middlewares_share_one_map_and_both_values_survive() {
    let mut app = AetherApp::new();
    app.use_middleware(|mut req: RequestContext, next: Next| async move {
        req.insert_extension(Tenant(42));
        next(req).await
    });
    app.use_middleware(|mut req: RequestContext, next: Next| async move {
        // Reads the first middleware's value, which proves the chain passes one context along
        // rather than a copy per link.
        let tenant = req.extension::<Tenant>().map(|t| t.0).unwrap_or(0);
        req.insert_extension(Principal(format!("second:see{tenant}")));
        next(req).await
    });
    app.get_async("/who", |req: RequestContext| async move {
        let principal = req
            .extension::<Principal>()
            .map(|p| p.0.clone())
            .unwrap_or_default();
        let tenant = req.extension::<Tenant>().map(|t| t.0).unwrap_or_default();
        Response::text_dynamic(format!("{principal}|tenant={tenant}"))
    });

    let client = TestClient::start(app).await;
    let response = client.get("/who").send().await;
    assert_eq!(response.text(), "second:see42|tenant=42");
    client.shutdown().await;
}

#[tokio::test]
async fn a_group_extension_reaches_its_routes_and_no_others() {
    let mut app = AetherApp::new();
    app.group("/admin", |g| {
        g.use_middleware(|mut req: RequestContext, next: Next| async move {
            req.insert_extension(Principal("admin".to_string()));
            next(req).await
        });
        g.get_async("/who", |req: RequestContext| async move {
            Response::text_dynamic(
                req.extension::<Principal>()
                    .map(|p| p.0.clone())
                    .unwrap_or("none".to_string()),
            )
        });
    });
    // Same handler, registered outside the group: the scoped middleware never runs for it, so the
    // map must be empty rather than inherited from the neighbouring route.
    app.get_async("/public/who", |req: RequestContext| async move {
        Response::text_dynamic(
            req.extension::<Principal>()
                .map(|p| p.0.clone())
                .unwrap_or("none".to_string()),
        )
    });

    let client = TestClient::start(app).await;
    assert_eq!(client.get("/admin/who").send().await.text(), "admin");
    assert_eq!(client.get("/public/who").send().await.text(), "none");
    client.shutdown().await;
}

/// The isolation claim that only a shared connection can test: keep-alive reuses one task, one read
/// buffer and one connection registration for request two, so a map that was connection-scoped
/// rather than request-scoped would answer the second request with the first's principal.
#[tokio::test]
async fn extensions_do_not_leak_between_requests_on_one_connection() {
    let client = TestClient::start(marked_app()).await;
    let addr = client.addr();
    let mut tcp = TcpStream::connect(addr).await.expect("connect");

    tcp.write_all(
        b"GET /who HTTP/1.1\r\nHost: local\r\nX-Marker: first\r\nConnection: keep-alive\r\n\r\n",
    )
    .await
    .expect("write first request");
    let first = read_one_response(&mut tcp).await;
    assert!(first.contains("mw:first"), "first request: {first}");

    // Same connection, no marker at all: what the handler must see is an absent extension.
    tcp.write_all(b"GET /who HTTP/1.1\r\nHost: local\r\nConnection: close\r\n\r\n")
        .await
        .expect("write second request");
    let mut second = String::new();
    tokio::time::timeout(Duration::from_secs(5), tcp.read_to_string(&mut second))
        .await
        .expect("second request answered")
        .expect("read second response");
    assert!(
        second.contains("none") && !second.contains("mw:first"),
        "second request on the same connection saw the first one's extension: {second}"
    );
    client.shutdown().await;
}

/// Read exactly one response from a keep-alive socket, so the next read starts at the following
/// response instead of mid-frame.
async fn read_one_response(tcp: &mut TcpStream) -> String {
    let mut buffer = vec![0u8; 4096];
    let mut text = String::new();
    loop {
        let n = tokio::time::timeout(Duration::from_secs(5), tcp.read(&mut buffer))
            .await
            .expect("response arrived before the deadline")
            .expect("read");
        if n == 0 {
            panic!("server closed before finishing the response: {text}");
        }
        text.push_str(&String::from_utf8_lossy(&buffer[..n]));
        let Some(head_end) = text.find("\r\n\r\n") else {
            continue;
        };
        let length = text[..head_end]
            .lines()
            .find(|line| line.to_ascii_lowercase().starts_with("content-length:"))
            .and_then(|line| line.split(':').nth(1))
            .and_then(|value| value.trim().parse::<usize>().ok())
            .unwrap_or_else(|| panic!("no Content-Length in: {text}"));
        if text[head_end + 4..].len() >= length {
            return text;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The `Extension<T>` extractor: the same map, reached as a typed handler argument.
// ---------------------------------------------------------------------------------------------

/// A `Clone` per-request value, which is what the extractor form requires (Axum's `Extension<T>`
/// is gated the same way — the map holds one owner, so handing a copy onward is the only safe form).
#[derive(Clone)]
struct TenantId(u32);

fn extractor_app() -> AetherApp {
    let mut app = AetherApp::new();
    app.use_middleware(|mut req: RequestContext, next: Next| async move {
        if req.header("x-tenant").is_some() {
            req.insert_extension(TenantId(7));
        }
        next(req).await
    });
    // `Extension` before the context-consuming last argument: the borrowing position the parts
    // extractors are documented to occupy.
    app.get_async(
        "/tenant",
        |Extension(tenant): Extension<TenantId>, req: RequestContext| async move {
            Response::text_dynamic(format!(
                "tenant={}|header={}",
                tenant.0,
                req.header("x-tenant").unwrap_or("")
            ))
        },
    );
    app
}

#[tokio::test]
async fn the_extension_extractor_hands_the_middleware_value_to_the_handler() {
    let client = TestClient::start(extractor_app()).await;
    let served = client.get("/tenant").header("X-Tenant", "7").send().await;
    assert_eq!(served.status, 200);
    assert_eq!(served.text(), "tenant=7|header=7");
    client.shutdown().await;
}

#[tokio::test]
async fn extracting_an_absent_extension_is_a_500_and_the_handler_never_runs() {
    let client = TestClient::start(extractor_app()).await;
    // Absent marker → nothing in the map → the extractor rejects before the handler body exists.
    // A "tenant=…" body here would mean the handler ran anyway.
    let refused = client.get("/tenant").send().await;
    assert_eq!(refused.status, 500);
    assert!(
        refused.text().contains("no extension of this type"),
        "rejection body: {}",
        refused.text()
    );
    client.shutdown().await;
}
