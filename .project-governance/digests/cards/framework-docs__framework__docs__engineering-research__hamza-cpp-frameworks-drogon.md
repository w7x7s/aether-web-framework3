# hamza-cpp-frameworks-drogon — Drogon (C++)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.7 KiB, 57 line(s), sha256 `cd64659bd6d0`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source partially inspected — HttpAppFrameworkImpl.h, lib/src structure) **Source:** `C:\tmp\drogon-src\` (lib/src, trantor/, orm_lib/, nosql_lib/) - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:3`

## Headings

- # hamza-cpp-frameworks-drogon — Drogon (C++)
- ## 1. Architecture philosophy
- ## 2. Key patterns
- ### HttpAppFrameworkImpl (`lib/src/HttpAppFrameworkImpl.h`)
- ### trantor::EventLoopThreadPool
- ### Plugins (`PluginBase`)
- ## 3. Comparison with Aether
- ## 4. Lessons for Aether
- ## 5. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-cpp-frameworks-drogon — Drogon (C++) - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — HttpAppFrameworkImpl.h, lib/src structure)
**Source:** `C:\tmp\drogon-src\` (lib/src, trantor/, orm_lib/, nosql_lib/) - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:8`

Drogon is a C++14/17/20 web application framework. Plugin-based architecture with `HttpAppFrameworkImpl` as the core implementation. Uses `trantor` library for event loop networking. - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:10`

### HttpAppFrameworkImpl (`lib/src/HttpAppFrameworkImpl.h`) - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:14`

- `setThreadNum(size_t)` — configures number of worker threads - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:15`

- `addListener(ip, port, useSSL, certFile, keyFile, ...)` — adds TCP listeners - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:16`

- `getThreadNum()` — returns thread count - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:17`

- Plugin system: `addPlugin()`, `getPlugin()`, `PluginBase` — extensibility via plugins - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:18`

- `SessionManager` — session management - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:19`

### trantor::EventLoopThreadPool - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:21`

- Referenced in HttpAppFrameworkImpl — thread pool of event loops - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:22`

- Likely one event loop per thread (similar to muduo/netty pattern) - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:23`

### Plugins (`PluginBase`) - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:25`

- Extensibility point — plugins can hook into application lifecycle - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:26`

- `addPlugins(Json::Value)` — bulk plugin registration from config - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:27`

### 4. Lessons for Aether - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:41`

- **Adopt**: Explicit thread count config — Aether has `workers: usize` in config, similar concept - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:43`

- **Adopt**: Plugin system — Aether's middleware + feature flags could be complemented by a plugin architecture for optional components (ORM, NoSQL, sessions) - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:44`

- **Combine**: Drogon's `EventLoopThreadPool` with Tokio — Tokio already provides worker threads, but explicit loop-per-thread pinning could improve cache locality - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:45`

### 5. Open questions - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:47`

- Drogon's HTTP request/response handling not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:49`

- Drogon's router implementation not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:50`

- Drogon's body handling and backpressure not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:51`

- Drogon's WebSocket implementation not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:52`

### Related findings - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:54`

- CONC-003: no worker-local state sharding in Aether - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:56`

- Architecture comparison with multi-threaded event loop design - `framework/docs/engineering-research/hamza-cpp-frameworks-drogon.md:57`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-cpp-frameworks-drogon — Drogon (C++) | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key patterns | 12 | 0 |
| HttpAppFrameworkImpl (`lib/src/HttpAppFrameworkImpl.h`) | 14 | 5 |
| trantor::EventLoopThreadPool | 21 | 2 |
| Plugins (`PluginBase`) | 25 | 2 |
| 3. Comparison with Aether | 29 | 0 |
| 4. Lessons for Aether | 41 | 3 |
| 5. Open questions | 47 | 4 |
| Related findings | 54 | 2 |

per-file cap: 577 quoted decision lines

