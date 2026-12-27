use aether::prelude::*;

/// HTTP/2 over cleartext (h2c, prior knowledge) example (optional feature: `http2`).
///
/// This serves HTTP/1.1 normally and also accepts an HTTP/2 connection that starts with
/// the RFC 9113 connection preface ("prior knowledge"). The deprecated `Upgrade: h2c`
/// exchange is not implemented.
///
/// Run:
///   cargo run -p aether-examples --bin http2_h2c --features http2
///
/// Try it (curl built with HTTP/2):
///   curl --http2-prior-knowledge -v http://127.0.0.1:3000/
///   curl -v http://127.0.0.1:3000/          # plain HTTP/1.1 still works
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = AetherConfig::from_env()?;
    let addr = format!("{}:{}", config.host, config.port);

    let app = AetherApp::with_config(config)
        .get("/", |_req| {
            Response::text("hello over HTTP/1.1 or HTTP/2 (h2c prior knowledge)")
        })
        .get("/json", |_req| {
            #[derive(serde::Serialize)]
            struct Msg {
                protocol: &'static str,
                feature: &'static str,
            }
            let body = serde_json::to_vec(&Msg {
                protocol: "h2c prior knowledge / http1.1",
                feature: "http2",
            })
            .unwrap_or_default();
            Response::json(bytes::Bytes::from(body))
        })
        // Opt in to cleartext HTTP/2 (prior knowledge). Off by default.
        .enable_h2c();

    println!("HTTP/2 (h2c, prior knowledge) listening on http://{addr}");
    println!("  curl --http2-prior-knowledge http://{addr}/");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(app.listen(&addr))
}
