# Aether Master Redesign Plan (consolidated)

Date: 2026-12-19/20
Basis: `engineering-research/` (both research registers: this session's and hamza's; see
`findings/id-namespaces.md` for the ID mapping),
`engineering-implementation/PROGRESS.md`, and direct source reads of Aether and the
10 reference frameworks.
Rule: a proposal is adopted only when it survives the five-question gate
(source -> weakness -> design -> trade-offs -> verification). Nothing here is a
performance claim; measurements live in `engineering-implementation/BENCHMARKS.md`.

## 1. What has been proven and built (27 changes, all tested)

| Area | Change | Evidence |
|---|---|---|
| Dispatch | handler clone removed (`serve/dispatch.rs`) | `http_e2e` 110 passed |
| Headers | `Allow` set-if-absent | e2e 405/OPTIONS tests |
| Routing | params buffer taken, not cloned | router tests |
| DX | handler arity 5..16 via macro | extractor tests |
| DX | `FromRequestParts`/`FromRequest` derives | extractor tests |
| TLS | `RwLock` snapshot + `HashMap` SNI | 29 TLS tests |
| HTTP/2 | no lowercase allocation per header | h2 unit/e2e |
| Static | allocation-free MIME table | 119 http tests |
| WebSocket | permessage-deflate with bounded inflate | 45 WS tests + e2e |
| Interop | Tower `Service` route adapter | 2 adapter tests |
| Rate limit | 16 shards, global bound | 58 middleware tests |
| Architecture | `header_store`, `request`, `responder`, `middleware_chain`, `state`, `serve/{dispatch,post_process,route}`, `server`, `conn`, `app_impl` modules (app.rs 4,900 -> 1,016 lines) | full suites after each slice |

## 2. Rejected with evidence (do not re-litigate without new data)

| Idea | Source | Why rejected |
|---|---|---|
| C/C++ byte-scan kernel | cross-language mandate | SSE2 vs word scan <= 0.6 ns at 16-256 B; a call costs ~0.8 ns. See `CROSS-LANGUAGE-EVALUATION.md`. |
| Worker-local state | Actix | Tokio work-stealing migrates tasks across workers at await points; thread-local state is not stable within one request. |
| Scheduler sharding now | Actix/ntex | Lock serializes (6.16 M -> 2.61 M ops/s from 1 to 16 threads), but the engine's budget/queue/baseline are global invariants; needs a redesign, not a patch. |
| Tokio readiness in `classify()` | hamza NET-001 | `peek().await` is already readiness-based; the sleep only covers "partial prefix buffered, no new bytes", where readiness would spin. |
| WS `PreparedMessage` pre-compression | uWebSockets | It presupposes a negotiated compression extension and a broadcast layer; we now have compression, but Aether has no pub/sub to make prepared messages pay. |
| Tower middleware rewrite | Axum/ntex | Large breaking change with no measured need; the additive `route_service` adapter was taken instead. |
| Thread-per-connection | Oat++ | Wrong model for Tokio. |
| Macro-only routing | Rocket | Hides control flow; Aether keeps explicit registration. |

## 3. Remaining prioritized workstreams

### P1 - Correctness and contracts
1. **Request-id ownership (PERF-002/003)** - contract decision pending. Current
   decision: `request_id` stays mutable; `X-Request-ID` stays canonical
   (`tests/tests/request_id_contract.rs` pins it). A real dedupe needs an owner-approved
   API (setter + override tracking).
2. **Extension pricing (MEM-001)** - `insert()` prices 0 heap by design. Options:
   mandatory `owned_heap` (breaking) or an additive `insert_auto` with a `HeapSize`
   trait for common types. Choose with the owner.
3. **`Response::file()`** - blocking `std::fs::read` on an async path. Deprecate in
   favour of `static_dir` / `tokio::fs` + `Response::bytes`, or redesign.

### P2 - Architecture and maintainability
4. **ARCH-001 completion** - remaining helpers and tests in `app.rs`; the H1
   connection helpers can become `conn.rs`.
5. **ARCH-002 runtime crate** - owner decision: deprecate/remove (nothing uses it) or
   complete it. Evidence: `runtime/Cargo.toml` has no `aether-scheduler` dependency;
   `runtime/src/lib.rs` calls itself a legacy prototype.

### P3 - Capability, in value order
6. **WS over HTTP/2 (RFC 8441)** - largest genuine protocol gap after HTTP/3;
   needs an h2 stream adapter and extended CONNECT. High effort, high risk.
7. **HTTP/3/QUIC** - large; only via a mature Rust QUIC stack (quinn) and a separate
   transport, not a rewrite of the HTTP/1-2 core.
8. **Borrowed params with a wider contract** - blocked by `FromRequestParts`
   returning `Self` with no lifetime tied to the context (Xitca uses GATs) and by the
   public `HashMap` field. Requires an owner-approved breaking design.
9. **Middleware monomorphization** - Xitca-style unboxed middleware; big API change,
   only if profiling shows the `dyn` chain matters.

## 4. Cross-language policy (final for now)

- **Rust**: everything on the request path.
- **Python**: tooling, code generation, benchmark/report automation only.
- **C/C++**: only with a measured net win over Rust that pays for FFI, build,
  portability and debugging. The one measured kernel candidate lost. Revisit only
  after a Rust SIMD attempt shows a gap on a real workload.

## 5. Measurement plan

- Baselines recorded: parse ~975 ns, response write ~175 ns, router ~146/196 ns
  (single host, noisy; intervals matter).
- Before any performance claim: quiet host, pinned if possible, alternating A/B in
  one process for variants, or repeated comparator-arm runs with the null floor.
- Existing comparator harness: `framework/tools/compare_arms.ps1` (owner-run).
- First cross-framework run (1 rep, 8 conns, 1000 req/s, 4 s, uncalibrated): Aether p99
  1231 us / 355.5 us CPU per request; Actix 1201 / 386.7; Axum 1280 / 371.1; null floor
  1119 / 214.8. Parity within noise - no superiority claim. A calibrated rerun with
  `-SelfArm -Reps 3` is the next step.
- No claim is accepted from a single changed-code run when unchanged code also moved.

## 6. Owner decisions needed

1. Request-id API redesign (breaking?) - yes/no.
2. Extension pricing: breaking mandatory vs additive `insert_auto`.
3. `runtime/` crate: remove or complete.
4. Next capability: WS-over-h2, HTTP/3, or params-contract redesign.

## 7. Definition of "stronger"

Aether is stronger on an axis only when: (a) the mechanism is understood from the
reference source, (b) the Aether design is at least as correct under its own tests,
and (c) a reproducible measurement or a stated non-performance argument shows the
gain. Anything else is a hypothesis, and is labelled as one.
