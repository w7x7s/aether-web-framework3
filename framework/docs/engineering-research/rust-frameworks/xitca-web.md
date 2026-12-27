# Xitca-web / xitca-http / xitca-router (source study, no measurements)

## Sources inspected
- `C:\tmp\xitca-src\http\src\service.rs`
- `C:\tmp\xitca-src\router\src\router.rs`
- (deeper modules pending: router tree impl, http h1/h2 dispatcher, web handler extraction)

## Architecture (VERIFIED)
- `xitca-http::HttpService` is generic over protocol/IO/service/tls acceptor with compile-time buffer/header const limits (`service.rs`). Uses service trait composition and explicit date/timer/config fields.
- `xitca-router::Router` uses a tree (`Node`) with insert/at/remove/merge and mutable visitor (`router.rs`); returns `Match { value, params }`.

## Comparison vs Aether
- Similar: explicit protocol/service composition and performance-oriented low-level control.
- Aether difference: Aether router is a custom segment trie specialized to HTTP method bitmasks and allow-header behavior (`framework/router/src/trie.rs`); Xitca router is generic value router.
- Potential adaptation: Xitca's const-generic config style is conceptually similar to Aether `AetherConfig<const MAX_HEADERS...>`.

## Takeaways
- ADAPT: keep borrowing lessons from generic service composition boundaries (for testability), but not at cost of Aether's simpler runtime path.
- NEEDS DEEPER STUDY: xitca-http dispatcher/h1/h2 body handling, allocation patterns, error model.


## Deeper source pass (dispatcher/body)

### Xitca H1 dispatcher (VERIFIED)
- Source: `C:\tmp\xitca-src\http\src\h1\dispatcher.rs`.
- `Dispatcher::run` drives read/decode service call/encode/write loop with explicit timer (`KeepAlive`), read/write buffers (`BytesMut`), and shutdown handling.
- Decodes head, constructs request body (`RequestBody` or default), calls service, encodes head, then polls body frames (`Frame::Data`/`Trailers`) while interleaving writes when buffer threshold exceeded.
- Uses `SelectOutput` to multiplex body frame readiness vs writable buffer pressure; maps body/service/io errors into dispatcher error type.

### Comparison vs Aether
- Similar goal: explicit H1 state driving and bounded buffers/timeouts.
- Difference: Xitca is generic over IO/service/body types and heavily type-composed; Aether is concrete and purpose-built for framework serve path.
- Takeaway: Xitca confirms value of explicit timer+buffer+frame loop; Aether already has this but can benefit from clearer lifecycle/state audit docs.
