# uWebSockets (source study, no measurements)

## Sources inspected
- `C:\tmp\uwebsockets-src\src\App.h`

## Architecture (VERIFIED / partial)
- Templated app over SSL/non-SSL with tightly integrated HTTP/WebSocket contexts and uSockets options.
- Strong focus on low-level performance primitives (permessage-deflate handling, topic tree/pubsub, socket-context tuning).
- Uses builder-style app configuration and move-only handlers.

## Comparison vs Aether
- uWS optimizes for extreme low-level C++ performance and specialized runtime; Aether prioritizes Rust safety/contracts and explicit correctness.
- uWS has rich WS/pubsub integration; Aether websocket is RFC-focused transport/driver crate but framework integration needs deeper audit.

## Takeaways
- ADAPT: explicit WS backpressure/pubsub boundary considerations (design only).
- REJECT: unsafe low-level style/ABI-coupled patterns.
- NEEDS DEEPER STUDY: HttpContext/HttpResponse internals, routing, memory model.

## Deeper source pass (HTTP parser)

- Source: `C:\tmp\uwebsockets-src\src\HttpParser.h`.
- Request storage is a fixed array of `std::string_view` header pairs (zero-copy into the read buffer), with a `BloomFilter` consulted before the linear header scan (`getHeader`).
- Method access lowercases the method in place in the receive buffer (`headers->key.data()` mutated) - a C++ shortcut Aether cannot and should not copy.
- Header limits are compile-time/env: `UWS_HTTP_MAX_HEADERS_COUNT` (100), `UWS_HTTP_MAX_HEADERS_SIZE` (4096 bytes fallback).
- Comparison: Aether also keeps 100 field lines as its default cap, but stores names interned and values in one contiguous buffer, and parses through httparse's safe API. The bloom filter is an interesting idea only if header counts grow; with the 100-line cap and typical 8-12 fields, a linear scan over interned names is already short. No change recommended without measurement.
- Takeaway: preserve Aether's safe parser; the useful lesson is the explicit, documented wire budget.

## Deeper source pass (query parsing)

- Source: `C:\tmp\uwebsockets-src\src\QueryParser.h`.
- `getDecodedQueryValue(key, rawQuery)` scans the raw query, and when the key matches it decodes **in place** in the receive buffer (mutating it) and returns a `string_view`; no map is built.
- It distinguishes a valueless key (`?debug`) from an empty value (`?debug=`) with a sentinel pointer.
- Comparison: Aether's `RequestContext::query` returns the raw `&str`, and `query_decoded` returns an owned `String` (safe, allocating only that one value). uWS pays zero allocation but mutates the input buffer, which Rust's aliasing rules make unsafe. The valueless/empty distinction is a small semantic nicety Aether does not model; no caller currently needs it.
- Takeaway: Aether's safe approach is the right one for the public API. A `query_decoded_cow` helper could remove the allocation for unescaped values if an internal caller ever needs it.
