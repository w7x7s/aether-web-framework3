//! How the single scheduler mutex scales with threads, and whether
//! `parking_lot::Mutex` beats `std::sync::Mutex` on the same critical section.
//!
//! Not a server benchmark: it prices only the admission critical section
//! (`admit` + `complete`). A collapsing curve is the evidence a sharding or
//! lock change would need; a flat one says leave it alone.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aether_scheduler::{NewJob, ResourceConfig, SchedulerEngine, SchedulingConfig};

const OPS_PER_THREAD: u64 = 200_000;

fn admit_complete(engine: &mut SchedulerEngine) {
    if let Ok(id) = engine.admit(NewJob::handler(1024), Duration::ZERO) {
        engine.complete(id, Duration::ZERO);
    }
}

enum Locked {
    Std(Arc<Mutex<SchedulerEngine>>),
    Pl(Arc<parking_lot::Mutex<SchedulerEngine>>),
}

impl Locked {
    fn run(&self) {
        match self {
            Locked::Std(lock) => admit_complete(&mut lock.lock().unwrap()),
            Locked::Pl(lock) => admit_complete(&mut lock.lock()),
        }
    }
}

fn engine_ops(threads: usize, kind: fn() -> Locked) -> f64 {
    let locked = Arc::new(kind());
    let start = Instant::now();
    let mut handles = Vec::new();
    for _ in 0..threads {
        let locked = Arc::clone(&locked);
        handles.push(std::thread::spawn(move || {
            for _ in 0..OPS_PER_THREAD {
                locked.run();
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    (threads as u64 * OPS_PER_THREAD) as f64 / start.elapsed().as_secs_f64()
}

fn std_lock() -> Locked {
    Locked::Std(Arc::new(Mutex::new(SchedulerEngine::new(
        SchedulingConfig::default(),
        ResourceConfig::default(),
    ))))
}

fn pl_lock() -> Locked {
    Locked::Pl(Arc::new(parking_lot::Mutex::new(SchedulerEngine::new(
        SchedulingConfig::default(),
        ResourceConfig::default(),
    ))))
}

fn main() {
    println!(
        "{:>7} {:>14} {:>14} {:>10}",
        "threads", "std ops/s", "parking ops/s", "parking/std"
    );
    for threads in [1usize, 2, 4, 8, 16] {
        let std_ops = engine_ops(threads, std_lock);
        let pl_ops = engine_ops(threads, pl_lock);
        println!(
            "{threads:>7} {std_ops:>14.0} {pl_ops:>14.0} {:>10.2}",
            pl_ops / std_ops
        );
    }
}
