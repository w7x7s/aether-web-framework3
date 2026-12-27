# hamza-cpp-frameworks-oatpp — Oat++ (C++)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — src/oatpp structure)
**Source:** `C:\tmp\oatpp-src\` (src/oatpp/async, base, codegen, concurrency, data, encoding, json, macro, network, orm, provider, utils, web)

## 1. Architecture philosophy

Oat++ is a C++ web framework with modular component design. Separate modules for web, network, data, JSON, async, concurrency, ORM, etc.

## 2. Key modules

| Module | Role |
|---|---|
| `oatpp/web` | HTTP server/client, controllers, endpoints |
| `oatpp/network` | TCP server/client, connection providers |
| `oatpp/data` | Data transfer objects, type mapping |
| `oatpp/json` | JSON serialization |
| `oatpp/async` | Async coroutines |
| `oatpp/concurrency` | Thread-safe primitives |
| `oatpp/codegen` | Code generation macros |
| `oatpp/orm` | ORM |

## 3. Comparison with Aether

| Aspect | Oat++ | Aether |
|---|---|---|
| Language | C++ | Rust |
| Modularity | Separate modules (web, network, data, etc.) | Workspace crates (aether, http, middleware, core, etc.) |
| Async | `oatpp/async` coroutines | Tokio async/await |
| JSON | `oatpp/json` | `serde_json` via `Response::json()` |
| Codegen | Macros for DTOs/endpoints | Proc macros not used (manual registration) |

## 4. Lessons for Aether

- **Adopt**: Explicit module separation — Oat++ clearly separates network, web, data, JSON. Aether's workspace already does this (http, core, middleware, websocket, security) but could be clearer
- **Adopt**: Data transfer objects with type mapping — Aether uses serde for JSON; Oat++'s DTO approach could inform typed response handling
- **Combine**: Oat++'s async coroutines + Tokio — both are async models; coroutines could be an alternative to async/await for certain workloads

## 5. Open questions

- Oat++ HTTP server implementation details not inspected
- Oat++ routing, middleware, body handling not inspected
- Oat++ concurrency model (thread pool, event loop) not inspected

## Related findings

- Memory-and-allocation comparison (explicit resource separation)
