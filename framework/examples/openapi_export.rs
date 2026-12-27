use aether::prelude::*;

/// OpenAPI export example (optional feature: `openapi`).
///
/// Aether can derive an OpenAPI 3.1 document from the routes you actually registered.
/// It describes methods/paths (and marks WebSocket routes as 101 upgrades); it does NOT
/// infer request/response schemas or statuses produced by handlers/middleware.
///
/// Run:
///   cargo run -p aether-examples --bin openapi_export --features openapi
///
/// Then:
///   curl http://127.0.0.1:3000/openapi.json
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = AetherConfig::from_env()?;
    let addr = format!("{}:{}", config.host, config.port);

    let mut app = AetherApp::with_config(config);
    app = app.get("/health", |_req| {
        Response::json(bytes::Bytes::from_static(br#"{"ok":true}"#))
    });
    app = app.get("/users/{id}", |req: RequestContext| {
        let id = req.param("id").unwrap_or("unknown");
        Response::json(bytes::Bytes::from(format!(r#"{{"id":"{id}"}}"#)))
    });
    app = app.post("/users", |_req: RequestContext| {
        let mut r = Response::json(bytes::Bytes::from_static(br#"{"created":true}"#));
        r.status = 201;
        r.status_text = "Created";
        r
    });

    // Generate the spec from the registered route table.
    let spec = app.openapi_spec("Aether Example API", "1.0.0");
    let json = spec.to_json().expect("spec serializes");
    println!("=== OpenAPI 3.1 spec (derived from registered routes) ===");
    println!("{json}");

    // Also serve it, so tools/Swagger UI can fetch it.
    let served = json.clone();
    app = app.get("/openapi.json", move |_req| {
        Response::json(bytes::Bytes::from(served.clone()))
    });

    println!();
    println!("Serving on http://{addr}  (GET /openapi.json)");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(app.listen(&addr))
}
