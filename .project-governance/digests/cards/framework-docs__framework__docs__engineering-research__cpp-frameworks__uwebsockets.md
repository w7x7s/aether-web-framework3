# uWebSockets (source study, no measurements)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.9 KiB, 35 line(s), sha256 `a668c58489e0`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Templated app over SSL/non-SSL with tightly integrated HTTP/WebSocket contexts and uSockets options. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:7`

## Headings

- # uWebSockets (source study, no measurements)
- ## Sources inspected
- ## Architecture (VERIFIED / partial)
- ## Comparison vs Aether
- ## Takeaways
- ## Deeper source pass (HTTP parser)
- ## Deeper source pass (query parsing)

## Decision coverage (verbatim)

### Sources inspected - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:3`

- `C:\tmp\uwebsockets-src\src\App.h` - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:4`

### Architecture (VERIFIED / partial) - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:6`

- Templated app over SSL/non-SSL with tightly integrated HTTP/WebSocket contexts and uSockets options. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:7`

- Strong focus on low-level performance primitives (permessage-deflate handling, topic tree/pubsub, socket-context tuning). - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:8`

- Uses builder-style app configuration and move-only handlers. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:9`

### Comparison vs Aether - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:11`

- uWS optimizes for extreme low-level C++ performance and specialized runtime; Aether prioritizes Rust safety/contracts and explicit correctness. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:12`

- uWS has rich WS/pubsub integration; Aether websocket is RFC-focused transport/driver crate but framework integration needs deeper audit. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:13`

### Takeaways - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:15`

- ADAPT: explicit WS backpressure/pubsub boundary considerations (design only). - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:16`

- REJECT: unsafe low-level style/ABI-coupled patterns. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:17`

- NEEDS DEEPER STUDY: HttpContext/HttpResponse internals, routing, memory model. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:18`

### Deeper source pass (HTTP parser) - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:20`

- Source: `C:\tmp\uwebsockets-src\src\HttpParser.h`. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:22`

- Request storage is a fixed array of `std::string_view` header pairs (zero-copy into the read buffer), with a `BloomFilter` consulted before the linear header scan (`getHeader`). - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:23`

- Method access lowercases the method in place in the receive buffer (`headers->key.data()` mutated) - a C++ shortcut Aether cannot and should not copy. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:24`

- Header limits are compile-time/env: `UWS_HTTP_MAX_HEADERS_COUNT` (100), `UWS_HTTP_MAX_HEADERS_SIZE` (4096 bytes fallback). - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:25`

- Comparison: Aether also keeps 100 field lines as its default cap, but stores names interned and values in one contiguous buffer, and parses through httparse's safe API. The bloom filter is an interesting idea only if header counts grow; with the 100-line cap and typical 8-12 fields, a linear scan over interned names is already short. No change recommended without measurement. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:26`

- Takeaway: preserve Aether's safe parser; the useful lesson is the explicit, documented wire budget. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:27`

### Deeper source pass (query parsing) - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:29`

- Source: `C:\tmp\uwebsockets-src\src\QueryParser.h`. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:31`

- `getDecodedQueryValue(key, rawQuery)` scans the raw query, and when the key matches it decodes **in place** in the receive buffer (mutating it) and returns a `string_view`; no map is built. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:32`

- It distinguishes a valueless key (`?debug`) from an empty value (`?debug=`) with a sentinel pointer. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:33`

- Comparison: Aether's `RequestContext::query` returns the raw `&str`, and `query_decoded` returns an owned `String` (safe, allocating only that one value). uWS pays zero allocation but mutates the input buffer, which Rust's aliasing rules make unsafe. The valueless/empty distinction is a small semantic nicety Aether does not model; no caller currently needs it. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:34`

- Takeaway: Aether's safe approach is the right one for the public API. A `query_decoded_cow` helper could remove the allocation for unescaped values if an internal caller ever needs it. - `framework/docs/engineering-research/cpp-frameworks/uwebsockets.md:35`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| uWebSockets (source study, no measurements) | 1 | 0 |
| Sources inspected | 3 | 1 |
| Architecture (VERIFIED / partial) | 6 | 3 |
| Comparison vs Aether | 11 | 2 |
| Takeaways | 15 | 3 |
| Deeper source pass (HTTP parser) | 20 | 6 |
| Deeper source pass (query parsing) | 29 | 5 |

per-file cap: 577 quoted decision lines

