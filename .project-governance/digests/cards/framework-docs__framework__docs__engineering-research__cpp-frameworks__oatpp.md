# Oat++ (source study, no measurements)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/cpp-frameworks/oatpp.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.8 KiB, 25 line(s), sha256 `1813da3f04d2`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `C:\tmp\oatpp-src\src\oatpp\web\server\HttpConnectionHandler.hpp` - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:4`

## Headings

- # Oat++ (source study, no measurements)
- ## Sources inspected
- ## Architecture (VERIFIED / partial)
- ## Comparison vs Aether
- ## Takeaways
- ## Deeper source pass (HttpProcessor)

## Decision coverage (verbatim)

### Sources inspected - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:3`

- `C:\tmp\oatpp-src\src\oatpp\web\server\HttpConnectionHandler.hpp` - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:4`

### Architecture (VERIFIED / partial) - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:6`

- `HttpConnectionHandler` implements connection handler and task-processing listener; owns components/router/config, tracks connections with spinlock+map, supports interceptors and error handler. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:7`

- One-thread-per-connection style is indicated by class comment in header. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:8`

### Comparison vs Aether - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:10`

- Aether uses async Tokio tasks and explicit stream/body pump; Oat++ handler abstraction is object-oriented and connection-handler centric. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:11`

- Oat++ interceptor/error-handler composition is a useful API ergonomics reference, but threading model is not directly adoptable. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:12`

### Takeaways - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:14`

- ADAPT: explicit interceptor/error-handler extension points in docs/API design. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:15`

- REJECT: thread-per-connection model for Aether. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:16`

- NEEDS DEEPER STUDY: HttpProcessor, router, parsing, async support. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:17`

### Deeper source pass (HttpProcessor) - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:19`

- Source: `C:\tmp\oatpp-src\src\oatpp\web\server\HttpProcessor.hpp`. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:21`

- `HttpProcessor::Config` exposes per-connection buffer sizes (`headersInBufferInitial`, `headersOutBufferInitial`, `headersReaderChunkSize`) and a `headersReaderMaxSize` (4 KiB default). - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:22`

- Components are explicit and injectable: router, content-encoding providers, body decoder, error handler, request/response interceptors, config. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:23`

- Comparison: Aether has the same concepts (ServerConfig limits, middleware, error reporter) but its limits live in `ServerLimits` rather than a per-connection processor config, and its interceptor equivalent is the middleware chain. Oat++'s explicit `Components` struct is a clear composition pattern. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:24`

- Takeaway: Aether's model is already equivalent; no code change recommended. The interceptor ordering documentation is the only idea worth borrowing. - `framework/docs/engineering-research/cpp-frameworks/oatpp.md:25`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Oat++ (source study, no measurements) | 1 | 0 |
| Sources inspected | 3 | 1 |
| Architecture (VERIFIED / partial) | 6 | 2 |
| Comparison vs Aether | 10 | 2 |
| Takeaways | 14 | 3 |
| Deeper source pass (HttpProcessor) | 19 | 5 |

per-file cap: 577 quoted decision lines

