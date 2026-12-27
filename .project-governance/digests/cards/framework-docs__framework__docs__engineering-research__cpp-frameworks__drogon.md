# Drogon (source study, no measurements)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/cpp-frameworks/drogon.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.9 KiB, 42 line(s), sha256 `5e4a64a9700e`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `C:\tmp\drogon-src\lib\inc\drogon\HttpAppFramework.h` - `framework/docs/engineering-research/cpp-frameworks/drogon.md:4`

## Headings

- # Drogon (source study, no measurements)
- ## Sources inspected
- ## Architecture (VERIFIED)
- ## Comparison vs Aether
- ## Takeaways
- ## Deeper source pass (routing)
- ## Deeper source pass (HTTP request parser)

## Decision coverage (verbatim)

### Sources inspected - `framework/docs/engineering-research/cpp-frameworks/drogon.md:3`

- `C:\tmp\drogon-src\lib\inc\drogon\HttpAppFramework.h` - `framework/docs/engineering-research/cpp-frameworks/drogon.md:4`

- `C:\tmp\drogon-src\lib\src\HttpAppFrameworkImpl.cc` - `framework/docs/engineering-research/cpp-frameworks/drogon.md:5`

### Architecture (VERIFIED) - `framework/docs/engineering-research/cpp-frameworks/drogon.md:7`

- Central singleton app framework (`HttpAppFramework::instance()` pattern in header/impl). - `framework/docs/engineering-research/cpp-frameworks/drogon.md:8`

- Integrates routing/controllers/filters/plugins/DB/Redis/session/static files/listeners in one framework surface (`HttpAppFrameworkImpl` members include listener manager, plugin manager, DB/Redis managers, static file router etc.). - `framework/docs/engineering-research/cpp-frameworks/drogon.md:9`

- Built on trantor event loop/net primitives (includes `trantor/net/EventLoop.h`). - `framework/docs/engineering-research/cpp-frameworks/drogon.md:10`

### Comparison vs Aether - `framework/docs/engineering-research/cpp-frameworks/drogon.md:12`

- Drogon is full-stack batteries-included C++ framework; Aether is Rust modular workspace with explicit security/scheduler focus. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:13`

- Drogon convenience/surface area is larger; Aether has smaller explicit core path but currently missing some ecosystem features. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:14`

- Risk pattern to avoid: monolithic framework coupling (Aether already shows signs in `app/serve` size; Drogon illustrates scale of monolith pressure). - `framework/docs/engineering-research/cpp-frameworks/drogon.md:15`

### Takeaways - `framework/docs/engineering-research/cpp-frameworks/drogon.md:17`

- ADAPT: clear plugin/bootstrap boundaries and docs. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:18`

- REJECT: singleton-centric global app model for Aether core. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:19`

### Deeper source pass (routing) - `framework/docs/engineering-research/cpp-frameworks/drogon.md:21`

- Source: `C:\tmp\drogon-src\lib\src\HttpControllersRouter.h`. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:23`

- The router keeps `unordered_map<string, ...>` for exact paths (simple controllers, HTTP controllers, WS controllers) and a `vector<HttpControllerRouterItem>` scanned for regexp paths; each item stores a `std::regex` and a per-method array of binders (`binders_[Invalid]`). - `framework/docs/engineering-research/cpp-frameworks/drogon.md:24`

- WebSocket routing is a separate map plus a separate regexp vector (`wsCtrlMap_`, `wsCtrlVector_`), mirroring Aether's separate `ws_handlers`. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:25`

- Comparison: Aether's segment trie resolves dynamic segments without regex compilation or a linear scan over patterns; Drogon's design favours flexible regexp paths at the cost of scan/compile work. Aether's separate WS map is the same trade-off Drogon makes. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:26`

- Takeaway: keep Aether's trie; no need for regexp routing unless a use case demands arbitrary patterns. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:27`

### Deeper source pass (HTTP request parser) - `framework/docs/engineering-research/cpp-frameworks/drogon.md:29`

- Source: `C:\tmp\drogon-src\lib\src\HttpRequestParser.cc`. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:31`

- A hand-written state machine over `trantor::MsgBuffer` (`kExpectMethod` ...), with a
  `requestsPool_` that recycles `HttpRequestImpl` objects across keep-alive requests
  instead of allocating one per request. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:32`

- `processRequestLine` splits method/target/version with pointer arithmetic and sets
  path/query as views into the buffer. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:35`

- Comparison: Aether uses httparse plus its own strict framing/smuggling validation;
  Drogon's parser is manual and the pooling is a C++-friendly optimisation. Rust cannot
  recycle `RequestContext` the same way because ownership moves into the handler; the
  request-scoped arena exists but is not on the default path. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:37`

- Takeaway: keep Aether's stricter parser. Request pooling is not portable to the Rust
  ownership model without changing the handler contract. - `framework/docs/engineering-research/cpp-frameworks/drogon.md:41`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Drogon (source study, no measurements) | 1 | 0 |
| Sources inspected | 3 | 2 |
| Architecture (VERIFIED) | 7 | 3 |
| Comparison vs Aether | 12 | 3 |
| Takeaways | 17 | 2 |
| Deeper source pass (routing) | 21 | 5 |
| Deeper source pass (HTTP request parser) | 29 | 12 |

per-file cap: 577 quoted decision lines

