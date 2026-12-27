# hamza-comparisons-middleware — Middleware Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-middleware.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*

## 1. Middleware architecture

| Project | Middleware type | Composition | Evidence |
|---|---|---|---|
| Aether | `MiddlewareEntry = Arc<dyn Fn(RequestContext, Next) -> BoxFutureResponse>` | Reverse-iteration wrapping (`wrap_with_middleware`) | `app.rs:1093-1140` |
| Axum | `tower::Service` / `Layer` | `ServiceBuilder`, layer stacking | axum `lib.rs` docs |
| Actix Web | `actix_service::Transform` | `ServiceFactory`, `apply()` | actix-web `app.rs` |
| ntex | Service chain / pipeline | `chain.rs`, `pipeline.rs`, `middleware.rs` | ntex-src `ntex-service/` |
| Xitca-web | `ServiceExt::enclosed_fn` / `enclosed` | Unboxed, inlined middleware | xitca-web `web/src/lib.rs` |
| Drogon | Plugin system (`PluginBase`) | `addPlugin()`, lifecycle hooks | drogon `HttpAppFrameworkImpl.h` |
| Oat++ | Component-based | `AppComponent` | oatpp-src |

## 2. Middleware cost

| Project | Boxing | Inlining potential | Evidence |
|---|---|---|---|
| Aether | `Arc<dyn Fn>` — boxed, type-erased | No (trait object) | `app.rs:1093` |
| Xitca-web | `enclosed_fn`/`enclosed` — unboxed | Yes, potentially inlined | xitca-web `web/src/lib.rs` |
| Axum | `tower::Layer` — monomorphized | Yes | tower `Layer` trait |
| Actix Web | `Transform` — trait object | Partial | actix-service `Transform` |

**Aether weakness:** `MiddlewareEntry` uses `Arc<dyn Fn>` — every middleware is a boxed trait object, preventing inlining and adding indirection. Xitca's `enclosed_fn`/`enclosed` and Axum's tower `Layer` avoid this.

## 3. Error handling in middleware

| Project | Error model | Evidence |
|---|---|---|
| Aether | `IntoResponseError` — error types declare status | `app.rs:159-202` |
| Axum | `IntoResponse` + `Rejection` types | axum-core `extract/mod.rs` |
| Actix Web | `actix_web::Error` | actix-web `error.rs` |

**Aether strength:** `IntoResponseError` requires explicit status declaration — prevents internal failures from being answered as 400. Similar to Axum's `Rejection` pattern.

## 4. Extractors and guards

| Project | Extractor pattern | Guards | Evidence |
|---|---|---|---|
| Aether | `FromRequestParts`/`FromRequest` | Middleware chain | `handler.rs` |
| Axum | `FromRequestParts`/`FromRequest` + `Rejection` | Middleware (tower) | axum-core |
| Actix Web | `FromRequest` + `web::Data<T>` | Not deeply inspected | actix-web `extract.rs` |
| Rocket | `FromRequest` + guards | Route-level guards | rocket-src `core/` |

**Rocket lesson:** Guards provide declarative access control at route level — Aether could add guard-like extractors.

## Related findings

- DX-001: handler/extractor arity limited (4 args)
- AXUM + NTEX: Composable service architecture (tower Service)
