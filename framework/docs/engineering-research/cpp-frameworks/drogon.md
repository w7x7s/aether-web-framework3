# Drogon (source study, no measurements)

## Sources inspected
- `C:\tmp\drogon-src\lib\inc\drogon\HttpAppFramework.h`
- `C:\tmp\drogon-src\lib\src\HttpAppFrameworkImpl.cc`

## Architecture (VERIFIED)
- Central singleton app framework (`HttpAppFramework::instance()` pattern in header/impl).
- Integrates routing/controllers/filters/plugins/DB/Redis/session/static files/listeners in one framework surface (`HttpAppFrameworkImpl` members include listener manager, plugin manager, DB/Redis managers, static file router etc.).
- Built on trantor event loop/net primitives (includes `trantor/net/EventLoop.h`).

## Comparison vs Aether
- Drogon is full-stack batteries-included C++ framework; Aether is Rust modular workspace with explicit security/scheduler focus.
- Drogon convenience/surface area is larger; Aether has smaller explicit core path but currently missing some ecosystem features.
- Risk pattern to avoid: monolithic framework coupling (Aether already shows signs in `app/serve` size; Drogon illustrates scale of monolith pressure).

## Takeaways
- ADAPT: clear plugin/bootstrap boundaries and docs.
- REJECT: singleton-centric global app model for Aether core.

## Deeper source pass (routing)

- Source: `C:\tmp\drogon-src\lib\src\HttpControllersRouter.h`.
- The router keeps `unordered_map<string, ...>` for exact paths (simple controllers, HTTP controllers, WS controllers) and a `vector<HttpControllerRouterItem>` scanned for regexp paths; each item stores a `std::regex` and a per-method array of binders (`binders_[Invalid]`).
- WebSocket routing is a separate map plus a separate regexp vector (`wsCtrlMap_`, `wsCtrlVector_`), mirroring Aether's separate `ws_handlers`.
- Comparison: Aether's segment trie resolves dynamic segments without regex compilation or a linear scan over patterns; Drogon's design favours flexible regexp paths at the cost of scan/compile work. Aether's separate WS map is the same trade-off Drogon makes.
- Takeaway: keep Aether's trie; no need for regexp routing unless a use case demands arbitrary patterns.

## Deeper source pass (HTTP request parser)

- Source: `C:\tmp\drogon-src\lib\src\HttpRequestParser.cc`.
- A hand-written state machine over `trantor::MsgBuffer` (`kExpectMethod` ...), with a
  `requestsPool_` that recycles `HttpRequestImpl` objects across keep-alive requests
  instead of allocating one per request.
- `processRequestLine` splits method/target/version with pointer arithmetic and sets
  path/query as views into the buffer.
- Comparison: Aether uses httparse plus its own strict framing/smuggling validation;
  Drogon's parser is manual and the pooling is a C++-friendly optimisation. Rust cannot
  recycle `RequestContext` the same way because ownership moves into the handler; the
  request-scoped arena exists but is not on the default path.
- Takeaway: keep Aether's stricter parser. Request pooling is not portable to the Rust
  ownership model without changing the handler contract.
