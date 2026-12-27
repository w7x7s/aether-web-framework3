# Cinatra (source study, no measurements)

## Sources inspected
- `C:\tmp\cinatra-src\include\cinatra.hpp`
- `C:\tmp\cinatra-src\include\cinatra\coro_http_server.hpp`

## Architecture (VERIFIED / partial)
- Header-first C++20 coroutine HTTP framework facade (`cinatra.hpp` exports coro_http_client/server).
- `coro_http_server` manages io_context/thread pool, SSL options, body/header limits, routing (`coro_http_router`), connection handling.
- Includes precompressed static-file sidecar selection logic (`.br/.gz`) with Accept-Encoding quality checks.

## Comparison vs Aether
- Similar concern: bounded header/body and static file serving optimizations.
- Aether differs by explicit Rust type-state/runtime separation and no coroutine framework-specific user API surface.
- Cinatra's precompressed sidecar selection is a concrete feature idea for Aether static_dir (needs design; no perf claim).

## Takeaways
- ADAPT (candidate): precompressed asset negotiation (`br/gz`) with safe fallback.
- NEEDS DEEPER STUDY: request parser, router internals, backpressure, connection lifecycle.

## Deeper source pass (routing)

- Source: `C:\tmp\cinatra-src\include\cinatra\coro_http_router.hpp`.
- Registration key is `"METHOD path"`. Three routing shapes:
  1. `coro_radix_tree` for paths with `:` parameters (inserted with the method string),
  2. a vector of `std::regex` for `{...}` patterns (the pattern is rewritten, `{}` -> `([^/]+)`, and scanned),
  3. an `unordered_map` for exact paths.
- Handlers can carry "aspects" (before/after hooks) detected by SFINAE (`has_before`, `has_after`), and sync vs coroutine (lazy) handlers take different storage.
- Comparison: Aether's segment trie handles static, `{name}` and `*catch-all` in one structure with no regex fallback; Cinatra needs a regex vector for brace patterns, which is more flexible but costs compile/scan work. Cinatra's before/after aspects are conceptually Aether's middleware, attached per handler.
- Takeaway: keep Aether's trie. The aspect idea is already covered by per-route middleware.

## Deeper source pass (connection loop)

- Source: `C:\tmp\cinatra-src\include\cinatra\coro_http_connection.hpp`.
- One coroutine loop per connection (`start()`), reading into an Asio `streambuf` with a
  `bounded_http_header_matcher` that stops at `max_http_header_size_` and reports
  `header_too_large` (answered 431).
- TLS handshake happens inside the loop on first use; an optional TLS buffering mode pre-sizes
  a 16 KiB record buffer.
- Keep-alive is the loop itself; request/response objects are reused per connection
  (`request_(parser_, this)`, `response_(this, default_headers)`).
- Comparison: Aether has the same bounded-head idea (8 KiB budget, 431), keeps a `BytesMut`
  connection buffer, and reuses the connection task for keep-alive. Cinatra's reusable
  request/response objects per connection are the interesting difference; Aether builds a
  fresh `RequestContext` per request because ownership moves into the handler.
- Takeaway: no change recommended - Aether's move-based context is the Rust-appropriate shape.
