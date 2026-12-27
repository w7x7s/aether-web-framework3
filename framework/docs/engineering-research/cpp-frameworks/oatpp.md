# Oat++ (source study, no measurements)

## Sources inspected
- `C:\tmp\oatpp-src\src\oatpp\web\server\HttpConnectionHandler.hpp`

## Architecture (VERIFIED / partial)
- `HttpConnectionHandler` implements connection handler and task-processing listener; owns components/router/config, tracks connections with spinlock+map, supports interceptors and error handler.
- One-thread-per-connection style is indicated by class comment in header.

## Comparison vs Aether
- Aether uses async Tokio tasks and explicit stream/body pump; Oat++ handler abstraction is object-oriented and connection-handler centric.
- Oat++ interceptor/error-handler composition is a useful API ergonomics reference, but threading model is not directly adoptable.

## Takeaways
- ADAPT: explicit interceptor/error-handler extension points in docs/API design.
- REJECT: thread-per-connection model for Aether.
- NEEDS DEEPER STUDY: HttpProcessor, router, parsing, async support.

## Deeper source pass (HttpProcessor)

- Source: `C:\tmp\oatpp-src\src\oatpp\web\server\HttpProcessor.hpp`.
- `HttpProcessor::Config` exposes per-connection buffer sizes (`headersInBufferInitial`, `headersOutBufferInitial`, `headersReaderChunkSize`) and a `headersReaderMaxSize` (4 KiB default).
- Components are explicit and injectable: router, content-encoding providers, body decoder, error handler, request/response interceptors, config.
- Comparison: Aether has the same concepts (ServerConfig limits, middleware, error reporter) but its limits live in `ServerLimits` rather than a per-connection processor config, and its interceptor equivalent is the middleware chain. Oat++'s explicit `Components` struct is a clear composition pattern.
- Takeaway: Aether's model is already equivalent; no code change recommended. The interceptor ordering documentation is the only idea worth borrowing.
