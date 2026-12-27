# Cinatra (source study, no measurements)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/cpp-frameworks/cinatra.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.0 KiB, 46 line(s), sha256 `d3aa868ceb95`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `C:\tmp\cinatra-src\include\cinatra.hpp` - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:4`

## Headings

- # Cinatra (source study, no measurements)
- ## Sources inspected
- ## Architecture (VERIFIED / partial)
- ## Comparison vs Aether
- ## Takeaways
- ## Deeper source pass (routing)
- ## Deeper source pass (connection loop)

## Key lines (verbatim)

- [number] Comparison: Aether has the same bounded-head idea (8 KiB budget, 431), keeps a `BytesMut` connection buffer, and reuses the connection task for keep-alive. Cinatra's reusable request/response objects per connection are the interesting difference; Aether builds a fresh `RequestContext` per request because ownership moves into the handler. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:42`

## Decision coverage (verbatim)

### Sources inspected - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:3`

- `C:\tmp\cinatra-src\include\cinatra.hpp` - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:4`

- `C:\tmp\cinatra-src\include\cinatra\coro_http_server.hpp` - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:5`

### Architecture (VERIFIED / partial) - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:7`

- Header-first C++20 coroutine HTTP framework facade (`cinatra.hpp` exports coro_http_client/server). - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:8`

- `coro_http_server` manages io_context/thread pool, SSL options, body/header limits, routing (`coro_http_router`), connection handling. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:9`

- Includes precompressed static-file sidecar selection logic (`.br/.gz`) with Accept-Encoding quality checks. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:10`

### Comparison vs Aether - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:12`

- Similar concern: bounded header/body and static file serving optimizations. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:13`

- Aether differs by explicit Rust type-state/runtime separation and no coroutine framework-specific user API surface. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:14`

- Cinatra's precompressed sidecar selection is a concrete feature idea for Aether static_dir (needs design; no perf claim). - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:15`

### Takeaways - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:17`

- ADAPT (candidate): precompressed asset negotiation (`br/gz`) with safe fallback. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:18`

- NEEDS DEEPER STUDY: request parser, router internals, backpressure, connection lifecycle. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:19`

### Deeper source pass (routing) - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:21`

- Source: `C:\tmp\cinatra-src\include\cinatra\coro_http_router.hpp`. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:23`

- Registration key is `"METHOD path"`. Three routing shapes: - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:24`

  1. `coro_radix_tree` for paths with `:` parameters (inserted with the method string), - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:25`

  2. a vector of `std::regex` for `{...}` patterns (the pattern is rewritten, `{}` -> `([^/]+)`, and scanned), - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:26`

  3. an `unordered_map` for exact paths. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:27`

- Handlers can carry "aspects" (before/after hooks) detected by SFINAE (`has_before`, `has_after`), and sync vs coroutine (lazy) handlers take different storage. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:28`

- Comparison: Aether's segment trie handles static, `{name}` and `*catch-all` in one structure with no regex fallback; Cinatra needs a regex vector for brace patterns, which is more flexible but costs compile/scan work. Cinatra's before/after aspects are conceptually Aether's middleware, attached per handler. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:29`

- Takeaway: keep Aether's trie. The aspect idea is already covered by per-route middleware. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:30`

### Deeper source pass (connection loop) - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:32`

- Source: `C:\tmp\cinatra-src\include\cinatra\coro_http_connection.hpp`. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:34`

- One coroutine loop per connection (`start()`), reading into an Asio `streambuf` with a
  `bounded_http_header_matcher` that stops at `max_http_header_size_` and reports
  `header_too_large` (answered 431). - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:35`

- TLS handshake happens inside the loop on first use; an optional TLS buffering mode pre-sizes
  a 16 KiB record buffer. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:38`

- Keep-alive is the loop itself; request/response objects are reused per connection
  (`request_(parser_, this)`, `response_(this, default_headers)`). - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:40`

- Comparison: Aether has the same bounded-head idea (8 KiB budget, 431), keeps a `BytesMut`
  connection buffer, and reuses the connection task for keep-alive. Cinatra's reusable
  request/response objects per connection are the interesting difference; Aether builds a
  fresh `RequestContext` per request because ownership moves into the handler. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:42`

- Takeaway: no change recommended - Aether's move-based context is the Rust-appropriate shape. - `framework/docs/engineering-research/cpp-frameworks/cinatra.md:46`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Cinatra (source study, no measurements) | 1 | 0 |
| Sources inspected | 3 | 2 |
| Architecture (VERIFIED / partial) | 7 | 3 |
| Comparison vs Aether | 12 | 3 |
| Takeaways | 17 | 2 |
| Deeper source pass (routing) | 21 | 8 |
| Deeper source pass (connection loop) | 32 | 13 |

per-file cap: 577 quoted decision lines

