use aether::prelude::*;

/// Response compression example (optional feature: `compression`).
///
/// Aether reads `Accept-Encoding` and can serve gzip/brotli bodies (and precompressed
/// static files) when compression is enabled. Compression is opt-in because it trades
/// CPU for smaller responses. `enable_compression()` alone is gzip-only (Brotli is off
/// in the default config), so this example enables Brotli explicitly.
///
/// Run:
///   cargo run -p aether-examples --bin compression_demo --features compression
///
/// Try it:
///   curl -H "Accept-Encoding: gzip" -i http://127.0.0.1:3000/
///   curl -H "Accept-Encoding: br"   -i http://127.0.0.1:3000/
///   curl -i http://127.0.0.1:3000/   # no Accept-Encoding => plain body
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = AetherConfig::from_env()?;
    let addr = format!("{}:{}", config.host, config.port);

    let text: &'static str = Box::leak("Aether compression demo. ".repeat(200).into_boxed_str());

    let app = AetherApp::with_config(config)
        .get("/", move |_req| Response::text(text))
        .get("/json", |_req| {
            #[derive(serde::Serialize)]
            struct Item {
                n: usize,
                msg: &'static str,
            }
            let items: Vec<Item> = (0..200)
                .map(|n| Item {
                    n,
                    msg: "compressed when the client advertises it",
                })
                .collect();
            let bytes = serde_json::to_vec(&items).unwrap_or_default();
            Response::json(bytes::Bytes::from(bytes))
        })
        // Opt in: without this, responses are never compressed. Brotli is enabled
        // explicitly here; `enable_compression()` alone stays gzip-only.
        .enable_compression_with(CompressionMiddleware::new(CompressionConfig {
            enable_brotli: true,
            ..CompressionConfig::default()
        }));

    println!("Compression demo listening on http://{addr}");
    println!("  curl -H \"Accept-Encoding: gzip\" -i http://{addr}/");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(app.listen(&addr))
}
