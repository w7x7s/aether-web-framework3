# hamza-cpp-frameworks-drogon — Drogon (C++)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — HttpAppFrameworkImpl.h, lib/src structure)
**Source:** `C:\tmp\drogon-src\` (lib/src, trantor/, orm_lib/, nosql_lib/)

## 1. Architecture philosophy

Drogon is a C++14/17/20 web application framework. Plugin-based architecture with `HttpAppFrameworkImpl` as the core implementation. Uses `trantor` library for event loop networking.

## 2. Key patterns

### HttpAppFrameworkImpl (`lib/src/HttpAppFrameworkImpl.h`)
- `setThreadNum(size_t)` — configures number of worker threads
- `addListener(ip, port, useSSL, certFile, keyFile, ...)` — adds TCP listeners
- `getThreadNum()` — returns thread count
- Plugin system: `addPlugin()`, `getPlugin()`, `PluginBase` — extensibility via plugins
- `SessionManager` — session management

### trantor::EventLoopThreadPool
- Referenced in HttpAppFrameworkImpl — thread pool of event loops
- Likely one event loop per thread (similar to muduo/netty pattern)

### Plugins (`PluginBase`)
- Extensibility point — plugins can hook into application lifecycle
- `addPlugins(Json::Value)` — bulk plugin registration from config

## 3. Comparison with Aether

| Aspect | Drogon | Aether |
|---|---|---|
| Language | C++14/17/20 | Rust |
| Threading | `EventLoopThreadPool` — explicit thread count | Tokio worker threads (`workers` config) |
| Event loop | trantor event loops (one per thread likely) | Tokio runtime (epoll/kqueue/IOCP) |
| Extensibility | Plugin system (`PluginBase`) | Middleware chain + feature flags |
| Config | JSON config (`jsonConfig_`) | `AetherConfig` struct + env vars |
| Listeners | `addListener()` with SSL options | `AetherConfig.host:port` + TLS config |
| Controllers | `HttpControllerBinder` (not inspected) | Route registration on `AetherApp` |

## 4. Lessons for Aether

- **Adopt**: Explicit thread count config — Aether has `workers: usize` in config, similar concept
- **Adopt**: Plugin system — Aether's middleware + feature flags could be complemented by a plugin architecture for optional components (ORM, NoSQL, sessions)
- **Combine**: Drogon's `EventLoopThreadPool` with Tokio — Tokio already provides worker threads, but explicit loop-per-thread pinning could improve cache locality

## 5. Open questions

- Drogon's HTTP request/response handling not inspected
- Drogon's router implementation not inspected
- Drogon's body handling and backpressure not inspected
- Drogon's WebSocket implementation not inspected

## Related findings

- CONC-003: no worker-local state sharding in Aether
- Architecture comparison with multi-threaded event loop design
