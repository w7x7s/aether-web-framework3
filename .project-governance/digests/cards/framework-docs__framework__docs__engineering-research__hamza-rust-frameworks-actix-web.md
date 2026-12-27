# hamza-rust-frameworks-actix-web — Actix Web (4.17.0) + actix-http (3.19.0)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.8 KiB, 104 line(s), sha256 `18e716b623b4`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (direct source inspection) **Source:** `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-web-4.17.0\`, `...actix-http-3.19.0\` - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:3`

## Headings

- # hamza-rust-frameworks-actix-web — Actix Web (4.17.0) + actix-http (3.19.0)
- ## 1. Architecture philosophy
- ## 2. Core types
- ### App<T>
- ### HttpServer<F, I, S, B>
- ## 3. Middleware
- ## 4. State
- ## 5. Routing
- ## 6. Extractors
- ## 7. HTTP layer (actix-http)
- ## 8. Comparison with Aether
- ## 9. Lessons for Aether
- ## 10. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-rust-frameworks-actix-web — Actix Web (4.17.0) + actix-http (3.19.0) - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-web-4.17.0\`, `...actix-http-3.19.0\` - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:8`

Actix Web is a pragmatic, fast web framework for Rust. Uses Tokio but is not actor-based in the modern version (actix-web 4.x moved away from the actor model of earlier versions). Built on `actix-http` for HTTP parsing/transport and `actix-service`/`actix-server` for service/server abstraction. - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:10`

Key types: `App` (application builder), `HttpServer` (server instance), `HttpRequest`/`HttpResponse`, `Responder`. - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:12`

### App<T> - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:16`

- Builder pattern: `App::new().service(...)` - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:28`

- `Rc<RefCell<...>>` — single-threaded interior mutability at build time - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:29`

- `data_factories` — `Data<T>` factories for typed state - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:30`

- `extensions: Extensions` — per-app extension storage - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:31`

### HttpServer<F, I, S, B> - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:33`

- Factory `F` creates app instances (one per worker, typically) - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:41`

- `client_request_timeout`, `client_disconnect_timeout`, `keep_alive`, `tcp_nodelay` config - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:42`

- `h1_write_buffer_size`, `h2_initial_window_size` — HTTP-level buffer tuning - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:43`

- Uses `actix_server::Server`/`ServerBuilder` for the actual TCP listening - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:44`

### 3. Middleware - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:46`

Uses `actix_service::ServiceFactory` / `Transform`: - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:48`

- `apply`, `apply_fn_factory`, `IntoServiceFactory`, `Transform` traits - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:49`

- Middleware transforms one service into another - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:50`

- `ServiceRequest`/`ServiceResponse` pass through the middleware chain - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:51`

- Built-in: Logger, CORS, Compression, Session, etc. - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:52`

### 4. State - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:54`

`Data<T>` — `Arc<T>`-wrapped shared state. Registered via `App::app_data(Data::new(...))`. Accessed in handlers via `web::Data<T>` extractor or `HttpRequest::app_data()`. `DataFactory` trait for construction. - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:56`

### 5. Routing - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:58`

`web::resource("/path")` → `ResourceDef`, then `.route()` or `.to(handler)`. Route macros (`#[get]`, `#[post]`, etc.) generate route registration code. `Resource` type holds route definitions. - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:60`

### 6. Extractors - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:62`

Implements `FromRequest` for many types: `web::Path<T>`, `web::Query<T>`, `web::Json<T>`, `web::Form<T>`, `web::Data<T>`, `web::Payload` (body stream), `HttpRequest`. Extraction failures produce `actix_web::Error` responses. - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:64`

### 7. HTTP layer (actix-http) - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:66`

- `h1/` and `h2/` modules — HTTP/1.1 and HTTP/2 protocol implementations - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:68`

- `payload.rs` — request body payload streaming - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:69`

- `extensions.rs` — request extensions map - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:70`

- `KeepAlive` config, `client_request_timeout`, `h1_write_buffer_size`, `h2_initial_window_size` - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:71`

- TLS via `actix-tls` (openssl/rustls backends) - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:72`

### 9. Lessons for Aether - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:87`

- **Adopt**: `Data<T>` typed state pattern — simpler and faster than `TypeId` downcast `HashMap` - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:89`

- **Adopt**: HTTP-level buffer tuning config (`h1_write_buffer_size`, `h2_initial_window_size`) — Aether has read/write timeouts but no buffer size tuning - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:90`

- **Adopt**: `Payload` stream extractor for body streaming — Aether has `RequestBody` lane but `Payload` is a more ergonomic extractor - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:91`

- **Combine**: Actix's factory-per-worker model (`HttpServer::new(|| App::new())`) with Aether's connection model — could enable worker-local state sharding - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:92`

### 10. Open questions - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:94`

- actix-web 4.x is not actor-based despite the name; confirms Tokio-only model - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:96`

- `actix_service::Transform` vs Aether's `MiddlewareEntry` — both type-erase but Actix uses `ServiceFactory` - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:97`

- Body streaming backpressure in actix-http's `Payload` not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:98`

### Related findings - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:100`

- CONC-003: no worker-local state sharding in Aether - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:102`

- DX-001: handler arity limited - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:103`

- MEM-001: extension pricing (Actix's `Data<T>` is simpler) - `framework/docs/engineering-research/hamza-rust-frameworks-actix-web.md:104`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-rust-frameworks-actix-web — Actix Web (4.17.0) + actix-http (3.19.0) | 1 | 4 |
| 1. Architecture philosophy | 8 | 2 |
| 2. Core types | 14 | 0 |
| App<T> | 16 | 4 |
| HttpServer<F, I, S, B> | 33 | 4 |
| 3. Middleware | 46 | 5 |
| 4. State | 54 | 1 |
| 5. Routing | 58 | 1 |
| 6. Extractors | 62 | 1 |
| 7. HTTP layer (actix-http) | 66 | 5 |
| 8. Comparison with Aether | 74 | 0 |
| 9. Lessons for Aether | 87 | 4 |
| 10. Open questions | 94 | 3 |
| Related findings | 100 | 3 |

per-file cap: 577 quoted decision lines

