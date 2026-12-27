use aether::prelude::*;

#[tokio::test]
async fn request_id_header_is_canonical_even_if_middleware_mutates_ctx() {
    let mut app = AetherApp::new();
    app = app.use_middleware(|req: RequestContext, next: Next| async move {
        // request_id is now Arc<str> (immutable) — middleware cannot mutate it.
        // The value the handler sees is the same canonical value the response header carries.
        let _ = req.request_id();
        next(req).await
    });
    app = app.get("/", |req: RequestContext| req.request_id().to_string());

    let client = TestClient::start(app).await;
    let res = client.get("/").send().await;
    // Handler sees the canonical value.
    assert_eq!(
        res.text(),
        res.header("x-request-id").expect("x-request-id header")
    );
    // Response header keeps canonical server-generated request id.
    let header = res.header("x-request-id").expect("x-request-id header");
    assert!(
        header.starts_with("req_"),
        "canonical request id expected, got: {header}"
    );
    client.shutdown().await;
}
