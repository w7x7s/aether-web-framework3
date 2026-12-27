//! Targeted hot-path micro-benchmarks: only the parts under suspicion.
//!
//! Deliberately small. These measure the HTTP/1 request parse and the response
//! head write in isolation, so a later change can be attributed to one stage
//! instead of to a whole-round delta that mixes client, server and OS noise.

use aether_http::limits::ServerLimits;
use aether_http::parser::parse_request;
use aether_http::response::Response;
use bytes::{Bytes, BytesMut};
use criterion::{Criterion, black_box, criterion_group, criterion_main};

/// A realistic small keep-alive request: five header lines and no body.
const SMALL_GET: &[u8] = b"GET /health HTTP/1.1\r\nHost: 127.0.0.1:3000\r\nUser-Agent: bench\r\nAccept: */*\r\nConnection: keep-alive\r\n\r\n";

fn bench_http1_parse(c: &mut Criterion) {
    let limits = ServerLimits::default();
    c.bench_function("http1_parse_small_get", |b| {
        b.iter(|| {
            let parsed = parse_request(black_box(SMALL_GET), &limits).expect("valid request");
            black_box(parsed);
        })
    });
}

fn bench_response_write(c: &mut Criterion) {
    let response = Response::json(Bytes::from_static(b"{\"status\":\"healthy\"}"));
    let mut out = BytesMut::with_capacity(512);
    c.bench_function("http1_write_json_response", |b| {
        b.iter(|| {
            out.clear();
            response.write_http1_to(&mut out);
            black_box(&out);
        })
    });
}

criterion_group!(benches, bench_http1_parse, bench_response_write);
criterion_main!(benches);
