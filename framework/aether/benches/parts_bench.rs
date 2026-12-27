//! Allocations for building a fully-owned `RequestParts` from a parsed HTTP/1 head.
//!
//! The head has three owned strings in the public API (`raw_uri`, `path`, `request_id`) plus a
//! private header buffer. This bench separates them so a change can be judged on the actual
//! source of a cost instead of on the total.
//!
//! The parse is done once and the borrowed view is reused, so the counters cover only the
//! owned conversion, never the (already zero-allocation) parser.

use aether::conn::parts_from_view;
use aether_http::limits::ServerLimits;
use aether_http::parser::parse_request;
use bytes::Bytes;
use std::alloc::{GlobalAlloc, Layout, System};
use std::net::SocketAddr;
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

const WITH_HEADERS: &[u8] = b"GET /health HTTP/1.1\r\nHost: 127.0.0.1:3000\r\nUser-Agent: bench\r\nAccept: */*\r\nConnection: keep-alive\r\n\r\n";
// HTTP/1.0 needs no Host, so this isolates the header buffer from the three public strings.
const NO_HEADERS: &[u8] = b"GET /health HTTP/1.0\r\n\r\n";

fn parse(buf: &[u8]) -> aether_http::parser::RequestView<'_> {
    let limits = ServerLimits::default();
    let Some((view, _body, _minor)) = parse_request(buf, &limits).expect("valid request") else {
        panic!("expected a complete request");
    };
    view
}

fn measure_parts(
    view: &aether_http::parser::RequestView<'_>,
    peer: SocketAddr,
    iterations: u64,
) -> u64 {
    let before = count();
    for _ in 0..iterations {
        let (parts, _minor) = parts_from_view(view, Bytes::new(), None, peer);
        std::hint::black_box(parts);
    }
    count() - before
}

fn measure_string(value: &str, iterations: u64) -> u64 {
    let before = count();
    for _ in 0..iterations {
        let owned = value.to_string();
        std::hint::black_box(&owned);
    }
    count() - before
}

fn main() {
    let peer: SocketAddr = "127.0.0.1:12345".parse().expect("addr");
    let iterations: u64 = 1_000_000;

    let with_headers = parse(WITH_HEADERS);
    let no_headers = parse(NO_HEADERS);

    // Instrument self-check: one heap String push per iteration must show allocations.
    let before = count();
    for _ in 0..iterations {
        let mut s = String::new();
        s.push('x');
        std::hint::black_box(&s);
    }
    let string_allocs = count() - before;

    let uri = measure_string(with_headers.raw_uri, iterations);
    let path = measure_string(with_headers.path, iterations);
    let parts_with_headers = measure_parts(&with_headers, peer, iterations);
    let parts_no_headers = measure_parts(&no_headers, peer, iterations);

    println!(
        "string_push allocations/op (instrument check): {:.2}",
        string_allocs as f64 / iterations as f64
    );
    println!(
        "raw_uri allocations/op: {:.2}",
        uri as f64 / iterations as f64
    );
    println!(
        "path allocations/op: {:.2}",
        path as f64 / iterations as f64
    );
    println!(
        "header_store allocations/op (with minus without headers): {:.2}",
        (parts_with_headers - parts_no_headers) as f64 / iterations as f64
    );
    println!(
        "request_id allocations/op (remainder): {:.2}",
        (parts_no_headers - uri - path) as f64 / iterations as f64
    );
    println!(
        "parts_from_view total allocations/op: {:.2}",
        parts_with_headers as f64 / iterations as f64
    );
}
