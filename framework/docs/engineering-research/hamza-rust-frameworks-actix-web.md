# hamza-rust-frameworks-actix-web — Actix Web (4.17.0) + actix-http (3.19.0)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-web-4.17.0\`, `...actix-http-3.19.0\`

## 1. Architecture philosophy

Actix Web is a pragmatic, fast web framework for Rust. Uses Tokio but is not actor-based in the modern version (actix-web 4.x moved away from the actor model of earlier versions). Built on `actix-http` for HTTP parsing/transport and `actix-service`/`actix-server` for service/server abstraction.

Key types: `App` (application builder), `HttpServer` (server instance), `HttpRequest`/`HttpResponse`, `Responder`.

## 2. Core types

### App<T>
```rust
pub struct App<T> {
    endpoint: T,
    services: Vec<Box<dyn AppServiceFactory>>,
    default: Option<Rc<BoxedHttpServiceFactory>>,
    factory_ref: Rc<RefCell<Option<AppRoutingFactory>>>,
    data_factories: Vec<FnDataFactory>,
    external: Vec<ResourceDef>,
    extensions: Extensions,
}
```
- Builder pattern: `App::new().service(...)`
- `Rc<RefCell<...>>` — single-threaded interior mutability at build time
- `data_factories` — `Data<T>` factories for typed state
- `extensions: Extensions` — per-app extension storage

### HttpServer<F, I, S, B>
```rust
pub struct HttpServer<F, I, S, B>
where
    F: Fn() -> I + Send + Clone + 'static,
    I: IntoServiceFactory<S, Request>,
    S: ServiceFactory<Request, Config = AppConfig>,
```
- Factory `F` creates app instances (one per worker, typically)
- `client_request_timeout`, `client_disconnect_timeout`, `keep_alive`, `tcp_nodelay` config
- `h1_write_buffer_size`, `h2_initial_window_size` — HTTP-level buffer tuning
- Uses `actix_server::Server`/`ServerBuilder` for the actual TCP listening

## 3. Middleware

Uses `actix_service::ServiceFactory` / `Transform`:
- `apply`, `apply_fn_factory`, `IntoServiceFactory`, `Transform` traits
- Middleware transforms one service into another
- `ServiceRequest`/`ServiceResponse` pass through the middleware chain
- Built-in: Logger, CORS, Compression, Session, etc.

## 4. State

`Data<T>` — `Arc<T>`-wrapped shared state. Registered via `App::app_data(Data::new(...))`. Accessed in handlers via `web::Data<T>` extractor or `HttpRequest::app_data()`. `DataFactory` trait for construction.

## 5. Routing

`web::resource("/path")` → `ResourceDef`, then `.route()` or `.to(handler)`. Route macros (`#[get]`, `#[post]`, etc.) generate route registration code. `Resource` type holds route definitions.

## 6. Extractors

Implements `FromRequest` for many types: `web::Path<T>`, `web::Query<T>`, `web::Json<T>`, `web::Form<T>`, `web::Data<T>`, `web::Payload` (body stream), `HttpRequest`. Extraction failures produce `actix_web::Error` responses.

## 7. HTTP layer (actix-http)

- `h1/` and `h2/` modules — HTTP/1.1 and HTTP/2 protocol implementations
- `payload.rs` — request body payload streaming
- `extensions.rs` — request extensions map
- `KeepAlive` config, `client_request_timeout`, `h1_write_buffer_size`, `h2_initial_window_size`
- TLS via `actix-tls` (openssl/rustls backends)

## 8. Comparison with Aether

| Aspect | Actix Web | Aether |
|---|---|---|
| Middleware | `actix_service::Transform` (ServiceFactory-based) | Custom `MiddlewareEntry` closures |
| State | `Data<T>` (`Arc<T>`) typed | `HashMap<TypeId, Arc<dyn Any>>` runtime downcast |
| Server | `actix_server::Server` + `HttpServer` factory | Own `AetherServer` + transport |
| Extractors | `FromRequest` with `actix_web::Error` | `FromRequest`/`FromRequestParts` + `IntoResponseError` |
| Body | `Payload` stream (actix-http) | `Bytes` buffered + `RequestBody` lane |
| HTTP impl | Own `actix-http` (h1/h2 modules) | Own parser + hyper/h2 (future) |
| Runtime | Tokio | Tokio |
| Route macros | `#[get]`/`#[post]` proc macros | Manual registration |

## 9. Lessons for Aether

- **Adopt**: `Data<T>` typed state pattern — simpler and faster than `TypeId` downcast `HashMap`
- **Adopt**: HTTP-level buffer tuning config (`h1_write_buffer_size`, `h2_initial_window_size`) — Aether has read/write timeouts but no buffer size tuning
- **Adopt**: `Payload` stream extractor for body streaming — Aether has `RequestBody` lane but `Payload` is a more ergonomic extractor
- **Combine**: Actix's factory-per-worker model (`HttpServer::new(|| App::new())`) with Aether's connection model — could enable worker-local state sharding

## 10. Open questions

- actix-web 4.x is not actor-based despite the name; confirms Tokio-only model
- `actix_service::Transform` vs Aether's `MiddlewareEntry` — both type-erase but Actix uses `ServiceFactory`
- Body streaming backpressure in actix-http's `Payload` not inspected

## Related findings

- CONC-003: no worker-local state sharding in Aether
- DX-001: handler arity limited
- MEM-001: extension pricing (Actix's `Data<T>` is simpler)
