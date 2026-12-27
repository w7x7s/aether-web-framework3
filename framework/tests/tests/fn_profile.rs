//! Per-function timing on the real HTTP path.
//!
//! Run with the instrumentation enabled and see both tables:
//!
//! ```text
//! cargo test -p aether-tests --features fn-profile --release --test fn_profile -- --nocapture
//! ```
//!
//! This is a profiling build, not a performance result: each instrumented call adds
//! two clock reads and two atomics, so the table shows where time goes, not how fast
//! the framework is.

#![cfg(feature = "fn-profile")]

use aether::prelude::*;
use aether::{SchedulingConfig, SchedulingResourceConfig};

async fn run_phase(scheduling: bool) {
    let mut app = AetherApp::new();
    if scheduling {
        app = app.with_scheduling_resources(
            SchedulingConfig::default(),
            SchedulingResourceConfig::default(),
        );
    }
    app = app.get("/health", |_| "ok");
    app = app.get("/users/{id}", |req: RequestContext| {
        format!("user {}", req.param("id").unwrap_or("?"))
    });
    app = app.post_async("/echo", |req: RequestContext| async move {
        req.body_str().unwrap_or("").to_string()
    });

    let client = TestClient::start(app).await;
    for i in 0..500u32 {
        let res = match i % 3 {
            0 => client.get("/health").send().await,
            1 => client.get(&format!("/users/{i}")).send().await,
            _ => client.post("/echo").body("payload").send().await,
        };
        assert_eq!(res.status, 200);
    }
    client.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn per_function_timings() {
    run_phase(false).await;
    println!("--- without scheduling ---");
    aether::fn_profile::dump();

    // Same process, fresh accumulators: the second table isolates the scheduler.
    aether::fn_profile::reset();
    run_phase(true).await;
    println!("--- with scheduling ---");
    aether::fn_profile::dump();
}
