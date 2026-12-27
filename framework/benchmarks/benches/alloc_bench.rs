//! Allocation counts per HTTP/1 parse and per response-head write.
//!
//! Process-wide counting allocator (one relaxed atomic per allocation). The number
//! printed is allocations plus the instrument's own; compare a change against this
//! same instrument, not against a no-instrument build.

use aether_http::limits::ServerLimits;
use aether_http::parser::parse_request;
use aether_http::response::Response;
use bytes::{Bytes, BytesMut};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

pub static ALLOCS: AtomicU64 = AtomicU64::new(0);

pub struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn count() -> u64 {
    ALLOCS.load(Ordering::Relaxed)
}

const SMALL_GET: &[u8] = b"GET /health HTTP/1.1\r\nHost: 127.0.0.1:3000\r\nUser-Agent: bench\r\nAccept: */*\r\nConnection: keep-alive\r\n\r\n";

fn main() {
    let limits = ServerLimits::default();
    let iterations: u64 = 1_000_000;

    let before = count();
    for _ in 0..iterations {
        let parsed = parse_request(SMALL_GET, &limits).expect("valid request");
        std::hint::black_box(parsed);
    }
    let parse_allocs = count() - before;

    let response = Response::json(Bytes::from_static(b"{\"status\":\"healthy\"}"));
    let mut out = BytesMut::with_capacity(512);
    let before = count();
    for _ in 0..iterations {
        out.clear();
        response.write_http1_to(&mut out);
        std::hint::black_box(&out);
    }
    let write_allocs = count() - before;

    // Instrument self-check: one heap String push per iteration must show allocations.
    let before = count();
    for _ in 0..iterations {
        let mut s = String::new();
        s.push('x');
        std::hint::black_box(&s);
    }
    let string_allocs = count() - before;

    println!(
        "parse_small_get allocations/op: {:.2}",
        parse_allocs as f64 / iterations as f64
    );
    println!(
        "write_json_response allocations/op: {:.2}",
        write_allocs as f64 / iterations as f64
    );
    println!(
        "string_push allocations/op (instrument check): {:.2}",
        string_allocs as f64 / iterations as f64
    );
}
