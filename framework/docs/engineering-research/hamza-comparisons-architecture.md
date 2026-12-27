# hamza-comparisons-architecture — Architecture Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (synthesis of source inspections)
**Sources:** hamza-aether-architecture.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-*

## 1. Application initialization and lifecycle

| Project | Pattern | Evidence |
|---|---|---|
| Aether | `AetherApp` builds router + middleware, `AetherServer` binds listener | `app.rs:1143`, `serve.rs` |
| Axum | `Router::new().route(...)` then `axum::serve(listener, app)` | axum `lib.rs` |
| Actix Web | `App::new().service(...)`, `HttpServer::new(|| app).bind().run()` | actix-web `app.rs`, `server.rs` |
| ntex | Modular crates, service factories | ntex-src `ntex-service` |
| Xitca-web | `App::new().at(...).serve().bind().run().wait()` | xitca-web `web/src/lib.rs` |
| Rocket | Proc macro routes, `rocket::build().mount(...).launch()` | rocket-src `core/` |
| Drogon | `HttpAppFramework::instance().addListener().setThreadNum().run()` | drogon `HttpAppFrameworkImpl.h` |
| Cinatra | Header-only ASIO server | cinatra-src `include/cinatra.hpp` |
| Oat++ | Component-based: `AppComponent`, server via `network::Server` | oatpp-src `src/oatpp/` |
| uWebSockets | `App().get(...).listen(...).run()` | uwebsockets-src `src/App.h` |
| facil.io 0.7.x | `fio.c` event loop + `http1.c` | facil-io-0.7x-src `lib/facil/` |
| facil.io CSTL 0.8.x | C STL headers + `fio.c` compilation unit | facil-cstl-src `lib/fio.h` |

**Aether position:** Custom `AetherServer` + transport classifier gives full control over protocol selection (h1/h2/TLS on one port), but more maintenance burden than delegating to hyper (Axum) or actix-server (Actix).

## 2. TCP listener and connection acceptance

| Project | Accept model | Evidence |
|---|---|---|
| Aether | `tokio::net::TcpListener`, per-connection task, `transport::establish()` with peek classifier | `app.rs`, `transport.rs` |
| Axum | Delegated to hyper | axum `serve()` |
| Actix Web | `actix_server::Server`, one `App` factory per worker | `server.rs` |
| ntex | `ntex-server` / `ntex-net` | ntex-src |
| Xitca-web | `server/` crate, Tokio or io-uring | xitca-src `server/` |
| Drogon | `trantor::EventLoopThreadPool`, accept on loop threads | drogon `HttpAppFrameworkImpl.h` |
| uWebSockets | `libusockets`, per-thread `Loop` | uwebsockets-src `src/Loop.h` |
| facil.io 0.7.x | `fio.c` with epoll/kqueue/WSAPoll | facil-io-0.7x-src `lib/facil/fio.c` |

**Aether position:** Peek-based protocol classifier (`transport.rs:304`) is a strength — non-consuming, supports h1/h2/TLS on one port. Bounded by `CLASSIFY_RETRY_LIMIT=4` (100ms max).

## 3. State management

| Project | State pattern | Evidence |
|---|---|---|
| Aether | `HashMap<TypeId, Arc<dyn Any + Send + Sync>>`, runtime downcast | `app.rs:307` |
| Axum | Static generic `S` on `Router<S>`, extractors read `&S` | axum `routing/mod.rs` |
| Actix Web | `Data<T>` (`Arc<T>`), typed extractor | actix-web `data.rs` |
| Xitca-web | `WebContext`, `Extension` middleware | xitca-web `web/src/` |
| Drogon | Plugin system (`PluginBase`) | drogon `HttpAppFrameworkImpl.h` |
| Oat++ | `AppComponent` components | oatpp-src |

**Aether weakness:** Single global `HashMap` with `TypeId` downcast — no sharding, potential contention. Axum/Actix typed state is faster and safer.

## 4. Cross-cutting architectural insights

- **Axum + ntex: Composable service architecture** — Axum's tower `Service` + ntex's service chain/pipeline show that middleware should be `Service`-compatible, not custom closures.
- **Actix + Tokio: Worker-local state without abandoning Tokio** — Actix's `HttpServer::new(|| App::new())` factory creates one app per worker, enabling worker-local state. Aether's single global `AppStateContainer` misses this opportunity.
- **Xitca + Hyper: Efficient request representation** — Xitca's zero-copy `PathRef`/`LazyJson` borrow from request buffer; Aether's parser borrows but `RequestContext.body` is owned `Bytes`.
- **Drogon + Cinatra: Connection lifecycle** — Drogon's explicit thread count + event loop pool; Cinatra's ASIO-based async. Aether uses Tokio which abstracts both.

## Related findings

- ARCH-001: large app/serve files
- ARCH-002: runtime crate legacy prototype
- CONC-003: no worker-local state sharding
