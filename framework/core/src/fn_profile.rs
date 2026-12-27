//! Feature-gated per-function timing.
//!
//! Enabled with the `fn-profile` feature and dumped only when the binary asks for
//! it ([`dump`], or the `AETHER_FN_PROFILE_SECS` periodic dumper). Off by default:
//! with the feature disabled [`enter`] returns a zero-sized guard and does nothing.
//!
//! Overhead while enabled: two `Instant::now()` calls plus two relaxed atomic adds
//! per instrumented call. That is deliberately visible rather than hidden - the
//! numbers are for finding where time goes in a profiling build, not for quoting
//! as production performance.

#![cfg_attr(not(feature = "fn-profile"), allow(dead_code))]

/// The instrumented stages of one request.
///
/// A closed enum rather than a string registry: the hot path pays an array index,
/// never a hash or a lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Site {
    Serve,
    RouteMatch,
    HostValidate,
    RateLimit,
    Csrf,
    Dispatch,
    Admission,
    Handler,
    PostProcess,
    ResponseWrite,
    ResponseSerialize,
    ResponseSocketWrite,
    ResponseWriteAll,
    ResponseFlush,
    TransportWait,
    TlsHandshake,
    ParseHead,
    HttpParse,
    Httparse,
    HeaderScan,
    FramingValidate,
    Transport,
    BuildParts,
    BuildContext,
    SchedLockWait,
    SchedAdmit,
    SchedPump,
    SchedRelease,
    SchedReport,
    SliceWork,
    HeaderStore,
    SocketRead,
}

impl Site {
    /// Every site, in declaration order, with its report name.
    pub const ALL: &'static [(Site, &'static str)] = &[
        (Site::Serve, "serve"),
        (Site::RouteMatch, "router.find"),
        (Site::HostValidate, "host validation"),
        (Site::RateLimit, "rate limit"),
        (Site::Csrf, "csrf"),
        (Site::Dispatch, "dispatch"),
        (Site::Admission, "scheduler admit"),
        (Site::Handler, "handler"),
        (Site::PostProcess, "post-process"),
        (Site::ResponseWrite, "response write"),
        (Site::ResponseSerialize, "response serialize"),
        (Site::ResponseSocketWrite, "response socket write"),
        (Site::ResponseWriteAll, "response write_all"),
        (Site::ResponseFlush, "response flush"),
        (Site::TransportWait, "transport wait"),
        (Site::TlsHandshake, "tls handshake"),
        (Site::ParseHead, "parse head"),
        (Site::HttpParse, "http parse head"),
        (Site::Httparse, "httparse"),
        (Site::HeaderScan, "header scan"),
        (Site::FramingValidate, "framing validate"),
        (Site::Transport, "transport establish"),
        (Site::BuildParts, "build request parts"),
        (Site::BuildContext, "build context"),
        (Site::SchedLockWait, "sched lock wait"),
        (Site::SchedAdmit, "sched admit"),
        (Site::SchedPump, "sched pump"),
        (Site::SchedRelease, "sched release"),
        (Site::SchedReport, "sched report"),
        (Site::SliceWork, "slice work"),
        (Site::HeaderStore, "header store"),
        (Site::SocketRead, "socket read"),
    ];

    const COUNT: usize = Site::ALL.len();

    fn index(self) -> usize {
        self as usize
    }
}

#[cfg(feature = "fn-profile")]
mod imp {
    use super::Site;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    static CALLS: [AtomicU64; Site::COUNT] = [const { AtomicU64::new(0) }; Site::COUNT];
    static NANOS: [AtomicU64; Site::COUNT] = [const { AtomicU64::new(0) }; Site::COUNT];

    /// Times its scope: the accumulator is updated when the guard drops.
    #[must_use = "the scope ends when the guard is dropped"]
    pub struct Scope {
        site: Site,
        start: Instant,
    }

    impl Drop for Scope {
        fn drop(&mut self) {
            let elapsed = self.start.elapsed().as_nanos().min(u64::MAX as u128) as u64;
            NANOS[self.site.index()].fetch_add(elapsed, Ordering::Relaxed);
            CALLS[self.site.index()].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Start timing one site.
    #[inline]
    pub fn enter(site: Site) -> Scope {
        Scope {
            site,
            start: Instant::now(),
        }
    }

    /// Time a synchronous closure.
    #[inline]
    pub fn timed<R>(site: Site, f: impl FnOnce() -> R) -> R {
        let _scope = enter(site);
        f()
    }

    /// One row of the report.
    #[derive(Debug, Clone, Copy)]
    pub struct Row {
        pub name: &'static str,
        pub calls: u64,
        pub total_nanos: u64,
    }

    impl Row {
        pub fn mean_nanos(self) -> f64 {
            if self.calls == 0 {
                0.0
            } else {
                self.total_nanos as f64 / self.calls as f64
            }
        }
    }

    /// A snapshot of every site that was called at least once.
    pub fn report() -> Vec<Row> {
        let mut rows: Vec<Row> = Site::ALL
            .iter()
            .map(|(site, name)| Row {
                name,
                calls: CALLS[site.index()].load(Ordering::Relaxed),
                total_nanos: NANOS[site.index()].load(Ordering::Relaxed),
            })
            .filter(|row| row.calls > 0)
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.total_nanos));
        rows
    }

    /// Zero every accumulator (a test that profiles two phases in one process).
    pub fn reset() {
        for site in 0..Site::COUNT {
            CALLS[site].store(0, Ordering::Relaxed);
            NANOS[site].store(0, Ordering::Relaxed);
        }
    }

    /// Print the report to stderr, sorted by total time.
    pub fn dump() {
        let rows = report();
        if rows.is_empty() {
            eprintln!("fn-profile: no samples");
            return;
        }
        eprintln!(
            "\n{:<18} {:>10} {:>14} {:>14}",
            "function", "calls", "total ms", "mean us"
        );
        for row in rows {
            eprintln!(
                "{:<18} {:>10} {:>14.3} {:>14.3}",
                row.name,
                row.calls,
                row.total_nanos as f64 / 1_000_000.0,
                row.mean_nanos() / 1_000.0
            );
        }
    }

    /// Spawn a thread that dumps the report every `AETHER_FN_PROFILE_SECS` seconds.
    ///
    /// Called once at server start when the feature is compiled in; a no-op when the
    /// variable is unset or not a positive number.
    pub fn start_periodic_dumper() {
        let Ok(value) = std::env::var("AETHER_FN_PROFILE_SECS") else {
            return;
        };
        let Ok(secs) = value.parse::<u64>() else {
            return;
        };
        if secs == 0 {
            return;
        }
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(secs));
                dump();
            }
        });
    }
}

/// No-op guard when the feature is off.
#[cfg(not(feature = "fn-profile"))]
#[must_use = "the scope ends when the guard is dropped"]
pub struct Scope;

/// Start timing one site (no-op without the feature).
#[cfg(not(feature = "fn-profile"))]
#[inline(always)]
pub fn enter(_site: Site) -> Scope {
    Scope
}

/// Time a synchronous closure (no-op without the feature).
#[cfg(not(feature = "fn-profile"))]
#[inline(always)]
pub fn timed<R>(_site: Site, f: impl FnOnce() -> R) -> R {
    f()
}

/// Print the report (no-op without the feature).
#[cfg(not(feature = "fn-profile"))]
pub fn dump() {}

/// Zero every accumulator (no-op without the feature).
#[cfg(not(feature = "fn-profile"))]
pub fn reset() {}

/// Start the periodic dumper (no-op without the feature).
#[cfg(not(feature = "fn-profile"))]
pub fn start_periodic_dumper() {}

#[cfg(feature = "fn-profile")]
pub use imp::{Row, Scope, dump, enter, report, reset, start_periodic_dumper, timed};

#[cfg(all(test, feature = "fn-profile"))]
mod tests {
    use super::*;

    #[test]
    fn a_scope_is_recorded_under_its_site() {
        {
            let _scope = enter(Site::Handler);
        }
        let row = report()
            .into_iter()
            .find(|row| row.name == "handler")
            .expect("the handler site must be reported");
        assert!(row.calls >= 1);
    }
}
