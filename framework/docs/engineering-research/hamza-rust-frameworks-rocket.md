# hamza-rust-frameworks-rocket — Rocket

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — root structure only)
**Source:** `C:\tmp\rocket-src\` (workspace: core, contrib, docs, examples)

## 1. Architecture philosophy

Rocket is a Rust web framework focused on developer experience, ease of use, and type safety. Uses proc macros extensively for routing (`#[get]`, `#[post]`, etc.) and has guards for declarative request filtering.

## 2. Key patterns (from source structure)

### Core (`core/`)
- Core framework types, routing, request handling

### Contrib (`contrib/`)
- Additional functionality (templating, etc.)

### Routing
- Proc-macro based: `#[get("/path")]`, `#[post]`, `#[put]`, `#[delete]`, etc.
- Guards — declarative types that implement `FromRequest` for route-level access control
- Type-safe route parameters via `FromParam`

## 3. Comparison with Aether

| Aspect | Rocket | Aether |
|---|---|---|
| Routing | Proc macros (`#[get]`) | Manual registration (`app.get(...)`, etc.) |
| Guards | `FromRequest`-based route guards | Middleware chain + extractors |
| Extractors | `FromRequest` with rich type system | `FromRequestParts`/`FromRequest` |
| DX focus | High (macros, guards, defaults) | Moderate (manual, explicit) |
| Compile-time checking | Strong (macro-generated) | Moderate (trait-based) |

## 4. Lessons for Aether

- **Adapt**: Rocket's guards pattern — declarative access control at route level — Aether could add guard-like extractors that run before handler execution
- **Adapt**: Proc-macro route registration for less boilerplate — Aether's manual registration is more verbose
- **Combine**: Rocket's ergonomics + Axum's tower middleware — Aether could have both ergonomic macros and composable middleware

## 5. Open questions

- Rocket's core routing implementation not inspected
- Rocket's request lifecycle and body handling not inspected
- Rocket's concurrency model (Tokio vs custom) not inspected
- Rocket's middleware architecture not inspected

## Related findings

- DX-001: handler/extractor arity limited (Aether — Rocket's macros handle arbitrary arity)
