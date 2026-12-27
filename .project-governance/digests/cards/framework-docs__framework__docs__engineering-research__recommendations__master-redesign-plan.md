# Aether Master Redesign Plan (consolidated)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/recommendations/master-redesign-plan.md`
- role: framework-docs / kind: markdown / status: live
- size: 6.3 KiB, 106 line(s), sha256 `973258e08128`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19/20 Basis: `engineering-research/` (both research registers: this session's and hamza's; see `findings/id-namespaces.md` for the ID mapping), `engineering-implementation/PROGRESS.md`, and direct source reads of Aether and the 10 reference frameworks. Rule: a proposal is adopted only when it survives the five-question gate (source -> weakness -> design -> trade-offs -> verification). Nothing here is a performance claim; measurements live in `engineering-implementation/BENCHMARKS.md`. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:3`

## Headings

- # Aether Master Redesign Plan (consolidated)
- ## 1. What has been proven and built (27 changes, all tested)
- ## 2. Rejected with evidence (do not re-litigate without new data)
- ## 3. Remaining prioritized workstreams
- ### P1 - Correctness and contracts
- ### P2 - Architecture and maintainability
- ### P3 - Capability, in value order
- ## 4. Cross-language policy (final for now)
- ## 5. Measurement plan
- ## 6. Owner decisions needed
- ## 7. Definition of "stronger"

## Key lines (verbatim)

- [number] First cross-framework run (1 rep, 8 conns, 1000 req/s, 4 s, uncalibrated): Aether p99 1231 us / 355.5 us CPU per request; Actix 1201 / 386.7; Axum 1280 / 371.1; null floor 1119 / 214.8. Parity within noise - no superiority claim. A calibrated rerun with `-SelfArm -Reps 3` is the next step. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:88`

## Decision coverage (verbatim)

### Aether Master Redesign Plan (consolidated) - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:1`

Date: 2026-12-19/20
Basis: `engineering-research/` (both research registers: this session's and hamza's; see
`findings/id-namespaces.md` for the ID mapping),
`engineering-implementation/PROGRESS.md`, and direct source reads of Aether and the
10 reference frameworks.
Rule: a proposal is adopted only when it survives the five-question gate
(source -> weakness -> design -> trade-offs -> verification). Nothing here is a
performance claim; measurements live in `engineering-implementation/BENCHMARKS.md`. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:3`

### P1 - Correctness and contracts - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:44`

1. **Request-id ownership (PERF-002/003)** - contract decision pending. Current
   decision: `request_id` stays mutable; `X-Request-ID` stays canonical
   (`tests/tests/request_id_contract.rs` pins it). A real dedupe needs an owner-approved
   API (setter + override tracking). - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:45`

2. **Extension pricing (MEM-001)** - `insert()` prices 0 heap by design. Options:
   mandatory `owned_heap` (breaking) or an additive `insert_auto` with a `HeapSize`
   trait for common types. Choose with the owner. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:49`

3. **`Response::file()`** - blocking `std::fs::read` on an async path. Deprecate in
   favour of `static_dir` / `tokio::fs` + `Response::bytes`, or redesign. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:52`

### P2 - Architecture and maintainability - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:55`

4. **ARCH-001 completion** - remaining helpers and tests in `app.rs`; the H1
   connection helpers can become `conn.rs`. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:56`

5. **ARCH-002 runtime crate** - owner decision: deprecate/remove (nothing uses it) or
   complete it. Evidence: `runtime/Cargo.toml` has no `aether-scheduler` dependency;
   `runtime/src/lib.rs` calls itself a legacy prototype. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:58`

### P3 - Capability, in value order - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:62`

6. **WS over HTTP/2 (RFC 8441)** - largest genuine protocol gap after HTTP/3;
   needs an h2 stream adapter and extended CONNECT. High effort, high risk. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:63`

7. **HTTP/3/QUIC** - large; only via a mature Rust QUIC stack (quinn) and a separate
   transport, not a rewrite of the HTTP/1-2 core. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:65`

8. **Borrowed params with a wider contract** - blocked by `FromRequestParts`
   returning `Self` with no lifetime tied to the context (Xitca uses GATs) and by the
   public `HashMap` field. Requires an owner-approved breaking design. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:67`

9. **Middleware monomorphization** - Xitca-style unboxed middleware; big API change,
   only if profiling shows the `dyn` chain matters. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:70`

### 4. Cross-language policy (final for now) - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:73`

- **Rust**: everything on the request path. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:75`

- **Python**: tooling, code generation, benchmark/report automation only. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:76`

- **C/C++**: only with a measured net win over Rust that pays for FFI, build,
  portability and debugging. The one measured kernel candidate lost. Revisit only
  after a Rust SIMD attempt shows a gap on a real workload. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:77`

### 5. Measurement plan - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:81`

- Baselines recorded: parse ~975 ns, response write ~175 ns, router ~146/196 ns
  (single host, noisy; intervals matter). - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:83`

- Before any performance claim: quiet host, pinned if possible, alternating A/B in
  one process for variants, or repeated comparator-arm runs with the null floor. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:85`

- Existing comparator harness: `framework/tools/compare_arms.ps1` (owner-run). - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:87`

- First cross-framework run (1 rep, 8 conns, 1000 req/s, 4 s, uncalibrated): Aether p99
  1231 us / 355.5 us CPU per request; Actix 1201 / 386.7; Axum 1280 / 371.1; null floor
  1119 / 214.8. Parity within noise - no superiority claim. A calibrated rerun with
  `-SelfArm -Reps 3` is the next step. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:88`

- No claim is accepted from a single changed-code run when unchanged code also moved. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:92`

## 6. Owner decisions needed - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:94`

1. Request-id API redesign (breaking?) - yes/no. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:96`

2. Extension pricing: breaking mandatory vs additive `insert_auto`. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:97`

3. `runtime/` crate: remove or complete. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:98`

4. Next capability: WS-over-h2, HTTP/3, or params-contract redesign. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:99`

### 7. Definition of "stronger" - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:101`

Aether is stronger on an axis only when: (a) the mechanism is understood from the
reference source, (b) the Aether design is at least as correct under its own tests,
and (c) a reproducible measurement or a stated non-performance argument shows the
gain. Anything else is a hypothesis, and is labelled as one. - `framework/docs/engineering-research/recommendations/master-redesign-plan.md:103`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Master Redesign Plan (consolidated) | 1 | 8 |
| 1. What has been proven and built (27 changes, all tested) | 12 | 0 |
| 2. Rejected with evidence (do not re-litigate without new data) | 29 | 0 |
| 3. Remaining prioritized workstreams | 42 | 0 |
| P1 - Correctness and contracts | 44 | 9 |
| P2 - Architecture and maintainability | 55 | 5 |
| P3 - Capability, in value order | 62 | 9 |
| 4. Cross-language policy (final for now) | 73 | 5 |
| 5. Measurement plan | 81 | 10 |
| 6. Owner decisions needed | 94 | 4 |
| 7. Definition of "stronger" | 101 | 4 |

per-file cap: 577 quoted decision lines

