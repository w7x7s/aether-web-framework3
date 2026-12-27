//! The header-cell arm of the framework comparison.
//!
//! One static JSON route on the shipped `AetherApp::run` path, like `aether_arm`, with the two
//! response-side differences from Actix isolated into a 2x2 cell selected by `AETHER_ARM_CELL`:
//!
//! | cell   | `X-Request-ID` | `Content-Type`                        |
//! |--------|----------------|---------------------------------------|
//! | `base` | emitted        | `application/json; charset=utf-8`     |
//! | `nid`  | dropped        | `application/json; charset=utf-8`     |
//! | `nct`  | emitted        | `application/json`                    |
//! | `norm` | dropped        | `application/json`                    |
//!
//! All four build the response through `Response::bytes`, so the cells differ in one `&'static str`
//! and one config bit, not in the construction path. `base` therefore serves the same bytes as
//! `Response::json`, which `aether_arm` uses; the `json`->`bytes` rewrite is inside the rebuild
//! control (`aether_flat` vs `aether`), not inside a cell delta.
//!
//! Dropping `X-Request-ID` through `AetherConfig::x_request_id` stops emission only: the id is still
//! generated and cloned before the gate, so the allocation stays. Shortening `Content-Type` still
//! allocates the header `String`. The declared prediction of the round, written in the README before
//! it ran, hangs on exactly that: the allocation count must not move across cells.
//!
//! ## The allocation instrument
//!
//! With the default `alloc_count` feature, a `#[global_allocator]` wrapper around `System` counts
//! `alloc`, `alloc_zeroed` and `realloc` calls. `GET /__alloc` answers `{"allocs":N}` with the count
//! read at handler entry, so the harness can take a baseline before the load and a final value
//! after it and divide the difference by the generator's own completed count. That is the process
//! allocator's count, not a tally of `with_capacity` calls read off the source.
//!
//! The counter has a cost (one relaxed atomic per allocation), which is why the control build with
//! the feature off exists: `aether_base - aether_flat` is that cost, and no cell delta smaller than
//! it is read as a header effect.

use aether::prelude::*;
use bytes::Bytes;

#[cfg(feature = "alloc_count")]
mod counting {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicU64, Ordering};

    pub static ALLOCS: AtomicU64 = AtomicU64::new(0);

    pub struct Counting;

    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            System.alloc(layout)
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            System.dealloc(ptr, layout)
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            System.alloc_zeroed(layout)
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            System.realloc(ptr, layout, new_size)
        }
    }

    #[global_allocator]
    pub static GLOBAL: Counting = Counting;

    pub fn count() -> u64 {
        ALLOCS.load(Ordering::Relaxed)
    }
}

const HEALTH: &[u8] = br#"{"status":"healthy"}"#;
const CT_CHARSET: &str = "application/json; charset=utf-8";
const CT_PLAIN: &str = "application/json";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Base,
    NoId,
    NoContentType,
    Normalized,
}

impl Cell {
    fn from_env() -> Result<Self, String> {
        match std::env::var("AETHER_ARM_CELL").as_deref() {
            Err(_) | Ok("") | Ok("base") => Ok(Cell::Base),
            Ok("nid") => Ok(Cell::NoId),
            Ok("nct") => Ok(Cell::NoContentType),
            Ok("norm") => Ok(Cell::Normalized),
            Ok(other) => Err(format!(
                "Invalid AETHER_ARM_CELL: '{other}' (must be base, nid, nct or norm)"
            )),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Cell::Base => "base",
            Cell::NoId => "nid",
            Cell::NoContentType => "nct",
            Cell::Normalized => "norm",
        }
    }

    fn x_request_id(self) -> bool {
        !matches!(self, Cell::NoId | Cell::Normalized)
    }

    fn content_type(self) -> &'static str {
        match self {
            Cell::Base | Cell::NoId => CT_CHARSET,
            Cell::NoContentType | Cell::Normalized => CT_PLAIN,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cell = match Cell::from_env() {
        Ok(c) => c,
        Err(msg) => {
            // A refused cell is a refused arm. The harness reads stderr as the arm's own statement
            // that it was not the shape its label claims, so this must not be silent.
            eprintln!("{msg}");
            std::process::exit(3);
        }
    };

    let mut config = AetherConfig::from_env()?;
    config.x_request_id = cell.x_request_id();
    let addr = config.listen_addr();
    // Captured before `config` moves into the app: the harness checks the arm's bind identity.
    let port = config.port;

    let mut app = AetherApp::with_config(config);
    app = app.get("/health", move |_req| {
        Response::bytes(Bytes::from_static(HEALTH), cell.content_type())
    });

    #[cfg(feature = "alloc_count")]
    {
        app = app.get("/__alloc", |_req| {
            let n = counting::count();
            Response::json(Bytes::from(format!("{{\"allocs\":{n}}}")))
        });
    }

    // The arm's own statement of which cell it is, before the framework's banner. load_arm.ps1
    // compares this line against the label, so a copied or swapped binary is refused instead of
    // recorded as the cell it was supposed to be.
    println!("Variant: {}", cell.name());
    // The framework banner maps a wildcard bind to its loopback display host; state the bind
    // identity explicitly, as the non-Aether arms do, so the harness can prove which port this
    // process owns.
    println!("http://0.0.0.0:{port}");

    app.run(&addr)
}
