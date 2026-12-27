# hamza-comparisons-developer-experience — Developer Experience Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source inspection + module docs)
**Sources:** hamza-aether-middleware.md, hamza-rust-frameworks-*

## 1. API ergonomics

| Project | Route registration | Extractors | Macros | Error model |
|---|---|---|---|---|
| Aether | Manual (`app.get(...)`, etc.) | `FromRequestParts`/`FromRequest` | None | `IntoResponse` + `IntoResponseError` |
| Axum | Manual (`Router::route()`) | `FromRequestParts`/`FromRequest` + `Rejection` | None | `IntoResponse` |
| Actix Web | Manual + macros (`#[get]`) | `FromRequest` + `web::Data<T>` | `#[get]`/`#[post]` etc. | `actix_web::Error` |
| Rocket | Macros only (`#[get]`) | `FromRequest` + `FromParam` | Heavy macro use | Rocket errors |
| Xitca-web | Manual (`App::at()`) | Zero-copy (`PathRef`, `LazyJson`) | `codegen` feature | `xitca_web::Error` |

## 2. Handler arity

| Project | Max args | Pattern |
|---|---|---|
| Aether | 4 | Manual trait impls for tuples |
| Axum | 16 | Macro-generated |
| Actix Web | Not limited | `FromRequest` per arg |
| Rocket | Not limited | Proc macros |

**Aether weakness:** `Handler` trait implemented manually for tuples up to 4 arguments (`()`, `(E1,)`, `(P1,E2)`, `(P1,P2,E3)`, `(P1,P2,P3,E4)`). Axum supports 16 via macros; Rocket has no practical limit.

## 3. State injection

| Project | Pattern | Ergonomics |
|---|---|---|
| Aether | `AppStateContainer` (`HashMap<TypeId, Arc<dyn Any>>`) | `state<T>()` — runtime downcast |
| Axum | Static generic `S` on `Router<S>` | Compile-time, zero downcast |
| Actix Web | `Data<T>` (`Arc<T>`) | `web::Data<T>` extractor |
| Rocket | `State<T>` via `FromRequest` | `#[state]` / `State<T>` |

**Aether weakness:** Runtime `TypeId` downcast is less ergonomic and slower than compile-time generics (Axum) or `Arc<T>` (Actix).

## 4. Middleware authoring

| Project | Authoring model | Complexity |
|---|---|---|
| Aether | `Arc<dyn Fn(RequestContext, Next) -> BoxFutureResponse>` | Type-erased, boxed |
| Axum | `tower::Layer` + `Service` | Composable, ecosystem-wide |
| Actix Web | `Transform` + `ServiceFactory` | Trait-based |
| Xitca-web | `enclosed_fn` / `enclosed` | Unboxed, inlined |

**Aether weakness:** Type-erased `Arc<dyn Fn>` prevents inlining and adds indirection per middleware call.

## 5. Documentation and discoverability

| Project | Docs | Evidence |
|---|---|---|
| Aether | `framework/docs/` (existing docs + this research) | — |
| Axum | Docs.rs + module docs | axum `lib.rs` docs |
| Actix Web | actix.rs website + docs.rs | actix-web `lib.rs` docs |
| Xitca-web | Module docs with feature list | xitca-web `web/src/lib.rs` (comprehensive feature docs) |

**Xitca lesson:** Comprehensive feature-flag documentation in `lib.rs` helps users understand what's available. Aether's `lib.rs` docs are good but could list features more systematically.

## Related findings

- DX-001: handler/extractor arity limited
- AXUM + NTEX: Composable service architecture
