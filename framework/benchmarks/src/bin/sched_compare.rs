//! Policy comparison benchmark: FIFO vs Round Robin vs Deficit RR vs Adaptive Tree
//! on identical seeded workloads inside the deterministic simulator
//! (`aether_scheduler::sim`). Prints markdown tables; output is transcribed
//! verbatim into framework/docs/SCHEDULING_COMPARISON.md.
//!
//! Run: `cargo run -p aether-benchmarks --bin sched_compare --release [job_count] [seed_count]`
//!
//! Three sections: the per-scenario tables at the document's fixed seeds, an
//! aggregate over `seed_count` consecutive seeds, and a head-to-head win/tie/loss
//! count. The aggregate exists because one seed per scenario cannot separate a
//! policy difference from arrival-pattern noise; the fixed-seed tables stay for
//! continuity with the earlier readings and for exact reproduction.

use std::env;

use aether_scheduler::{PolicyKind, Scenario, SimResult, run, workload};

const POLICIES: [(PolicyKind, &str); 4] = [
    (PolicyKind::Fifo, "FIFO"),
    (PolicyKind::RoundRobin, "RoundRobin"),
    (PolicyKind::Deficit, "DeficitRR"),
    (PolicyKind::AdaptiveTree, "AdaptiveTree"),
];

const SCENARIOS: [(Scenario, u64); 4] = [
    (Scenario::MixedSteady, 7),
    (Scenario::Burst, 5),
    (Scenario::LargeHeavy, 3),
    (Scenario::UnknownHeavy, 9),
];

const TABLE_HEADER: &str = "| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | work served | thr. work/s | cap. changes | class promos | peak queue | slices/large |";

fn sweep(scenario: Scenario, policy: PolicyKind, jobs: usize, seeds: u64) -> Vec<SimResult> {
    (1..=seeds)
        .map(|seed| {
            let jobs_vec = workload(seed, scenario, jobs);
            run(policy, &jobs_vec, scenario)
        })
        .collect()
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn tally(better: &[bool], equal: &[bool], worse: &[bool]) -> (usize, usize, usize) {
    (
        better.iter().filter(|b| **b).count(),
        equal.iter().filter(|b| **b).count(),
        worse.iter().filter(|b| **b).count(),
    )
}

fn main() {
    let jobs_count = env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(400);
    let seed_count = env::args()
        .nth(2)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(12)
        .max(1);
    println!(
        "workloads: {} jobs per scenario, seeds: mixed-steady=7 burst=5 large-heavy=3 unknown-heavy=9",
        jobs_count
    );
    println!(
        "resources (identical for every policy): 3 divisible slots, queue bound 64, starvation guard 1500ms, adapt interval 100ms\n"
    );

    for (scenario, seed) in SCENARIOS {
        let jobs = workload(seed, scenario, jobs_count);
        println!("## scenario: {} (seed {})\n", scenario.name(), seed);
        println!("{TABLE_HEADER}");
        println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
        for (policy, label) in POLICIES {
            let r = run(policy, &jobs, scenario);
            println!(
                "| {} | {} | {} | {:.1} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.0} | {} | {} | {} | {:.1} |",
                label,
                r.completed,
                r.rejected,
                r.tat_mean_ms,
                r.tat_p50_ms,
                r.tat_p95_ms,
                r.tat_p99_ms,
                r.small_p99_ms,
                r.large_p99_ms,
                r.max_start_wait_ms,
                r.starvation_promotions,
                r.makespan_ms,
                r.served_work,
                r.throughput_work_per_s,
                r.capacity_changes,
                r.class_promotions,
                r.peak_queue,
                r.avg_slices_per_large,
            );
        }
        println!();
    }

    // ---- aggregate over consecutive seeds --------------------------------
    println!("## aggregate over seeds 1..={seed_count}\n");
    println!(
        "| scenario | policy | done mean | done min..max | TAT mean avg ms | p99 avg ms | small p99 avg ms | large p99 avg ms | served work avg | slices/large avg |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for (scenario, _) in SCENARIOS {
        for (policy, label) in POLICIES {
            let results = sweep(scenario, policy, jobs_count, seed_count);
            let done: Vec<f64> = results.iter().map(|r| r.completed as f64).collect();
            let tat: Vec<f64> = results.iter().map(|r| r.tat_mean_ms).collect();
            let p99: Vec<f64> = results.iter().map(|r| r.tat_p99_ms as f64).collect();
            let small: Vec<f64> = results.iter().map(|r| r.small_p99_ms as f64).collect();
            let large: Vec<f64> = results.iter().map(|r| r.large_p99_ms as f64).collect();
            let served: Vec<f64> = results.iter().map(|r| r.served_work as f64).collect();
            let slices: Vec<f64> = results.iter().map(|r| r.avg_slices_per_large).collect();
            let done_min = done.iter().cloned().fold(f64::INFINITY, f64::min);
            let done_max = done.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            println!(
                "| {} | {} | {:.1} | {:.0}..{:.0} | {:.1} | {:.0} | {:.0} | {:.0} | {:.0} | {:.1} |",
                scenario.name(),
                label,
                mean(&done),
                done_min,
                done_max,
                mean(&tat),
                mean(&p99),
                mean(&small),
                mean(&large),
                mean(&served),
                mean(&slices),
            );
        }
        println!();
    }

    // ---- head-to-head: AdaptiveTree against each baseline ---------------
    println!("## head-to-head, AdaptiveTree vs each baseline over seeds 1..={seed_count}\n");
    println!("W/T/L = AdaptiveTree better / equal / worse than the baseline on that metric\n");
    println!("| scenario | baseline | done W/T/L | TAT mean W/T/L | p99 W/T/L |");
    println!("|---|---|---|---|---|");
    for (scenario, _) in SCENARIOS {
        let at = sweep(scenario, PolicyKind::AdaptiveTree, jobs_count, seed_count);
        for (policy, label) in POLICIES {
            if policy == PolicyKind::AdaptiveTree {
                continue;
            }
            let base = sweep(scenario, policy, jobs_count, seed_count);
            let done_better: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.completed > b.completed)
                .collect();
            let done_equal: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.completed == b.completed)
                .collect();
            let done_worse: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.completed < b.completed)
                .collect();
            let tat_better: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.tat_mean_ms < b.tat_mean_ms)
                .collect();
            let tat_equal: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.tat_mean_ms == b.tat_mean_ms)
                .collect();
            let tat_worse: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.tat_mean_ms > b.tat_mean_ms)
                .collect();
            let p99_better: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.tat_p99_ms < b.tat_p99_ms)
                .collect();
            let p99_equal: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.tat_p99_ms == b.tat_p99_ms)
                .collect();
            let p99_worse: Vec<bool> = at
                .iter()
                .zip(&base)
                .map(|(a, b)| a.tat_p99_ms > b.tat_p99_ms)
                .collect();
            let d = tally(&done_better, &done_equal, &done_worse);
            let t = tally(&tat_better, &tat_equal, &tat_worse);
            let p = tally(&p99_better, &p99_equal, &p99_worse);
            println!(
                "| {} | {} | {}/{}/{} | {}/{}/{} | {}/{}/{} |",
                scenario.name(),
                label,
                d.0,
                d.1,
                d.2,
                t.0,
                t.1,
                t.2,
                p.0,
                p.1,
                p.2
            );
        }
        println!();
    }
}
