//! The Aether arm of the framework comparison.
//!
//! One static JSON route on the shipped `AetherApp::run` path, so the measured work is the
//! framework's own request path and not a reimplementation of it. The body is the same 20 bytes
//! every other arm serves; the response headers are whatever Aether emits unmodified, which is the
//! "measure the product as it is" decision recorded in this directory's README.

use aether::prelude::*;
use bytes::Bytes;

const HEALTH: &[u8] = br#"{"status":"healthy"}"#;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = AetherConfig::from_env()?;
    let addr = config.listen_addr();

    // The framework banner maps a wildcard bind to its loopback display host. The harness checks
    // the arm's own bind identity, so state it explicitly, as the other comparator arms do.
    println!("http://0.0.0.0:{}", config.port);

    let mut app = AetherApp::with_config(config);
    app = app.get("/health", |_req| Response::json(Bytes::from_static(HEALTH)));

    // `run` builds the runtime from `AETHER_WORKERS` and prints the framework's own banner, whose
    // `Address` and `Workers` lines are what `load_arm.ps1` checks the arm against.
    app.run(&addr)
}
