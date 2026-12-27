//! The Axum arm of the framework comparison.
//!
//! The canonical Axum idiom for a JSON handler (`Json`), a Tokio runtime sized from the same
//! `AETHER_WORKERS` variable the harness sets for every arm, and the banner shape
//! `load_arm.ps1` requires. Axum's own headers are left untouched: the README records the
//! `Content-Type` and `X-Request-ID` differences rather than normalizing them away.

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

async fn health() -> Json<Value> {
    // Serialized as `{"status":"healthy"}` — the same 20 bytes every other arm serves.
    Json(json!({ "status": "healthy" }))
}

fn workers() -> usize {
    std::env::var("AETHER_WORKERS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|count| *count > 0)
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|count| count.get())
                .unwrap_or(1)
        })
}

fn main() -> std::io::Result<()> {
    let port: u16 = std::env::var("AETHER_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let workers = workers();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(workers)
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let app = Router::new().route("/health", get(health));
        let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
        println!("http://0.0.0.0:{port}");
        println!("Workers     : {workers} (configured; tokio worker threads)");
        axum::serve(listener, app).await
    })
}
