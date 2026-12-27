//! A serve path with the admission scheduler switched on, for measuring it under real load.
//!
//! `PROB-0037` is the open trade-off around `ADMISSION_SCAN_WINDOW`: the simulator measures what
//! the bounded admission walk costs in tail latency but cannot price what it buys (bounded policy
//! work per `pump`), and the serve path was never measured at all. This binary is the server half
//! of that measurement. `framework/tools/admission_ab.ps1` builds it from two trees whose only
//! difference is the constant and rotates the two arms under one load.
//!
//! Everything else is the shipped serve path: `AetherConfig::from_env`, `AetherApp::run`, and the
//! runtime's own banner, so the harness checks the arm against what it says it became.
//!
//! Environment:
//!   `AETHER_PORT`               listen port (the framework's normal variable)
//!   `AETHER_WORKERS`            worker count (printed in the banner)
//!   `AETHER_SCHED_SLOTS`        handler slots the scheduler admits at once (default 2)
//!   `AETHER_SCHED_STALL_MS`     length of a `/tail` stall window (default 20; 0 disables)
//!   `AETHER_SCHED_STALL_PERIOD_MS`  spacing of those windows (default 500)
//!   `AETHER_SCHED_HEAVY_MS`     hold length of `/tail?slow=1` (default 0 = off)
//!
//! `GET /ping` answers `pong`. `GET /sched-stats` answers the live counters; the A/B records it
//! after a rep's load has stopped, because `peak_queue` is what shows whether the admission walk
//! was exercised at all — a comparison whose queue never reached the window answers nothing.
//!
//! `GET /tail` answers `tail`, and every request whose handler starts inside a stall window sleeps
//! until that window ends. The route exists because the queue cannot otherwise pass the 32-job
//! window: the open-loop generator keeps one request in flight per connection and refuses a run
//! that does not deliver 99% of its schedule, so pacing it above the handler capacity to build a
//! queue produces a rejected rep, and pacing it below leaves a queue near zero. A handler that
//! stalls in short windows is the compatible shape — the schedule stays deliverable, and each
//! window deepens the queue past the bound. Windows are measured from the first `/tail` request,
//! which is a clock rather than shared state: every handler stalled in a window wakes at the same
//! instant without coordinating with any other.
//!
//! The slow route exists for the same reason one level down. A stalled window builds a queue of
//! requests that cost the same once they start, so a walk that rotates its start position is a
//! permutation of identical jobs and changes no percentile — the first A/B against this fixture
//! measured exactly that null. What the bounded walk defers is a job's *turn*, and a turn is worth
//! something only if the work ahead of a job differs in cost from the work behind it.
//!
//! That cost has to belong to the job, not to the clock. A first version classified a request by
//! the wall-clock phase it *started* in, and it could not work: every job queued at one instant
//! then receives the same hold, so the queue still holds one cost and the arms still permute
//! identical work — and worse, the same request would cost differently in the two arms, so the
//! schedule itself, not only its order, would depend on the scheduler. Here the class is the
//! request's own URL: `/tail?slow=1` holds its slot for `AETHER_SCHED_HEAVY_MS` whatever the time,
//! exactly as a slow handler in an application is slow whenever it runs. The generator reaches the
//! mix by rotating a repeated `--url` (one `?slow=1` in every N), so both arms are offered the
//! same work in the same order and the only variable left is admission order. The hold is `max`
//! against the stall, not a sum, so a heavy request that starts inside a stall window still wakes
//! with that window; and when the stall's remaining hold is longer than the heavy one, it is the
//! stall that decides the wake time. `/sched-stats` reports how many heavy requests each arm
//! served, so an unequal mix is refused by the harness instead of assumed away.

use aether::prelude::*;
use aether::{PolicyKind, SchedulingConfig, SchedulingResourceConfig};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

fn env_usize(name: &str, default: usize) -> Result<usize, String> {
    match std::env::var(name) {
        Ok(v) => v
            .parse()
            .map_err(|_| format!("{name}='{v}' is not a whole number")),
        Err(_) => Ok(default),
    }
}

fn env_u64(name: &str, default: u64) -> Result<u64, String> {
    match std::env::var(name) {
        Ok(v) => v
            .parse()
            .map_err(|_| format!("{name}='{v}' is not a whole number")),
        Err(_) => Ok(default),
    }
}

/// The query that marks a `/tail` request as heavy. The generator reaches it by repeating
/// `--url` with one `.../tail?slow=1` in every N, so the mix is a property of the schedule.
const SLOW_QUERY: &str = "slow";

static TAIL_EPOCH: OnceLock<Instant> = OnceLock::new();
static HEAVY_SERVED: AtomicU64 = AtomicU64::new(0);

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = AetherConfig::from_env()?;
    let addr = config.listen_addr();
    let slots = env_usize("AETHER_SCHED_SLOTS", 2)?;
    let stall_ms = env_u64("AETHER_SCHED_STALL_MS", 20)?;
    let stall_period_ms = env_u64("AETHER_SCHED_STALL_PERIOD_MS", 500)?.max(1);
    let heavy_ms = env_u64("AETHER_SCHED_HEAVY_MS", 0)?;

    let mut app = AetherApp::with_config(config);
    let scfg = SchedulingConfig {
        policy: PolicyKind::AdaptiveTree,
        ..SchedulingConfig::default()
    };
    let rcfg = SchedulingResourceConfig {
        max_active_handlers: Some(slots),
        min_slots: slots,
        ..SchedulingResourceConfig::default()
    };
    app = app.with_scheduling_resources(scfg, rcfg);
    let layer = app.scheduling().expect("scheduling enabled directly above");

    app = app.get("/ping", |_req| "pong");
    app = app.get_async("/tail", move |req: RequestContext| {
        // The slow class is the request's own query, so it travels with the job: the same request
        // costs the same whenever it runs, and the client's URL list decides the mix.
        let heavy = heavy_ms > 0 && req.query(SLOW_QUERY).is_some();
        if heavy {
            HEAVY_SERVED.fetch_add(1, Ordering::Relaxed);
        }
        // Read before the future is created: the handler starts once the handler slot has been
        // admitted, so this is the request's own start instant relative to the window clock.
        let phase =
            TAIL_EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64 % stall_period_ms;
        let stall = if stall_ms > 0 && phase < stall_ms {
            stall_ms - phase
        } else {
            0
        };
        // max, not a sum: a heavy request that starts inside a stall window must still wake with
        // the window, and a stall still running longer than the heavy hold decides the wake time.
        let hold = stall.max(if heavy { heavy_ms } else { 0 });
        async move {
            if hold > 0 {
                tokio::time::sleep(Duration::from_millis(hold)).await;
            }
            "tail"
        }
    });
    {
        let layer = Arc::clone(&layer);
        app = app.get_async("/sched-stats", move |_req: RequestContext| {
            let layer = Arc::clone(&layer);
            async move {
                let m = layer.metrics();
                let r = layer.resources();
                let body = serde_json::json!({
                    "policy": layer.policy_name(),
                    "baseline_work": layer.baseline(),
                    // The constant this binary was built with, read back from the binary itself:
                    // an A/B whose two arms both report 32 never varied anything, whatever their
                    // file hashes say.
                    "scan_window": aether_scheduler::ADMISSION_SCAN_WINDOW,
                    "admitted": m.admitted,
                    "completed": m.completed,
                    "cancelled": m.cancelled,
                    "rejected_queue_full": m.rejected_queue_full,
                    "starvation_promotions": m.starvation_promotions,
                    "grants_issued": m.grants_issued,
                    "work_executed": m.work_executed,
                    "peak_queue": m.peak_queue,
                    // Walks that ended at the window bound with jobs still unexamined. This is the
                    // regime evidence: zero here means the window never changed an admission order,
                    // so the rep cannot say anything about what the window costs.
                    "scan_window_halts": m.scan_window_halts,
                    "skipped_unfit": m.skipped_unfit,
                    // The heavy shape this binary actually ran under, and how many heavy requests
                    // it served. A rep whose heavy count is zero never offered the cost difference
                    // the rotation is supposed to price, whatever its percentiles say.
                    "heavy_ms": heavy_ms,
                    "heavy_served": HEAVY_SERVED.load(Ordering::Relaxed),
                    "active_handlers": r.active_handlers,
                    "active_connections": r.active_connections,
                    "handler_slots": r.handler_slots,
                    "registered_memory_bytes": r.registered_memory_bytes,
                })
                .to_string();
                Response::json(bytes::Bytes::from(body))
            }
        });
    }

    app.run(&addr)
}
