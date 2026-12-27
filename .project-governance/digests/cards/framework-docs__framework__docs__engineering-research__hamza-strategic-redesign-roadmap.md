# AETHER — Strategic Redesign & Cross-Language Roadmap

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md`
- role: framework-docs / kind: markdown / status: live
- size: 14.6 KiB, 193 line(s), sha256 `dd79e7e37850`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED from source code reads (Aether + 9 reference frameworks) **Scope:** Documentation / planning only. No implementation on Aether source under current constraints. **Allowed write path:** `framework/docs/engineering-research/**` - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:3`

## Headings

- ## 1. Cross-Language Principle (Engineering Mandate)
- ## 2. Research Foundation
- ## 3. Prioritized Redesign Roadmap
- ### Phase 1 — Developer Experience (DX) & Correctness (Quick Wins, Low Risk)
- ### Phase 2 — Middleware & Internal Architecture (Medium Risk, High Value)
- ### Phase 3 — Memory & Allocation (Medium Risk, Measurable Gains)
- ### Phase 4 — Networking & TLS (Medium Risk, Security Critical)
- ### Phase 5 — WebSockets & HTTP/2 (Medium-High Risk, High Value for Real-time)
- ### Phase 6 — Cross-Language Integration (High Risk, Conditional Value)
- ## 4. Evaluation Framework for Every Proposal
- ## 5. Verification & Benchmarking Requirements
- ## 6. Immediate Next Steps (Owner Review Required)
- ## 7. Constraints & Non-Negotiables
- ## 8. Related Documents

## Key lines (verbatim)

- [decision] **Rule:** Do not introduce C/C++ merely for novelty. Every cross-language component must demonstrate: - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:22`
- [decision] Since zero benchmarks have been executed to date, the following must precede implementation: - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:151`
- [decision] **Review this roadmap** — approve priorities and cross-language policy. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:165`
- [decision] **Decide on cross-language** — confirm that C/C++ is permitted conditionally (R19/R20) or rejected outright. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:168`

## Decision coverage (verbatim)

### AETHER — Strategic Redesign & Cross-Language Roadmap - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED from source code reads (Aether + 9 reference frameworks)
**Scope:** Documentation / planning only. No implementation on Aether source under current constraints.
**Allowed write path:** `framework/docs/engineering-research/**` - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:3`

### 1. Cross-Language Principle (Engineering Mandate) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:11`

Aether is **not restricted to Rust**. The following languages are authorized where they provide measurable engineering value: - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:13`

| Language | Authorized Use | Justification Criteria | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:15`

|----------|---------------|----------------------| - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:16`

| **Rust** | Core framework, safety, ownership, concurrency, application architecture | Default choice; memory safety without GC; fearless concurrency | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:17`

| **C** | Low-level performance-critical operations, efficient native implementations | Only when FFI overhead < performance gain; must prove net benefit | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:18`

| **C++** | Advanced networking, optimized algorithms, high-performance components | Only when C++ library provides capability Rust lacks cost-effectively | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:19`

| **Python** | Development tooling, automation, code generation, testing | Never on the hot HTTP request path; justified for DX tasks only | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:20`

**Rule:** Do not introduce C/C++ merely for novelty. Every cross-language component must demonstrate: - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:22`

1. Actual performance benefit over pure Rust (measured, not theoretical) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:23`

2. FFI overhead accounted for and acceptable - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:24`

3. Memory ownership model clearly defined and safe - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:25`

4. Portability maintained (target platforms supported) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:26`

5. Build complexity justified - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:27`

6. Maintainability and debugging costs acceptable - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:28`

Python's natural home is tooling/tests/codegen, **not** the critical HTTP request path. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:30`

### 2. Research Foundation - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:34`

- `framework/aether/src/lib.rs`, `app.rs`, `serve.rs`, `transport.rs`, `handler.rs`, `scheduling.rs`, `body_pump.rs`, `request_body.rs`, `config.rs` - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:39`

- `framework/http/src/parser.rs`, `response.rs`, `limits.rs` - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:40`

- `framework/aether/src/http2.rs`, `tls.rs`, `extract.rs`, `extensions.rs`, `auth.rs` - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:41`

- `framework/aether/src/websocket/src/lib.rs`, `connection.rs` - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:42`

- `framework/aether/src/middleware/src/lib.rs` - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:43`

- **ntex-service** (`chain.rs`, `pipeline.rs`) — service chain composition, shared readiness - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:46`

- **xitca-web/router** (`context.rs`, `path.rs`, `params.rs`, `router/src/params.rs`) — zero-copy params, context-first design - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:47`

- **axum 0.8.9** (`handler/mod.rs`, `handler/service.rs`) — Handler→Service adapter, arity macros - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:48`

- **actix-web 4.17.0** (`app.rs`, `extract.rs`) — generic App builder, FromRequest trait - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:49`

- **drogon** (`HttpServer.h`) — event-loop + SSL wrapping at server level - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:50`

- **uWebSockets** (`Loop.h`, `WebSocket.h`) — PreparedMessage pre-compression - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:51`

- **rocket, cinatra, oatpp, facil.io, facil-cstl** — directory structure inspected only - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:52`

**Verification status:** 21 findings confirmed with exact line numbers; zero benchmarks executed; all performance claims are INFERRED/HYPOTHESIS until measured. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:54`

### Phase 1 — Developer Experience (DX) & Correctness (Quick Wins, Low Risk) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:60`

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:62`

|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------| - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:63`

| R1 | Handler arity macros (up to 16 args) | axum `handler/mod.rs:138-148` coherence workaround + blanket impls | Aether `handler.rs:67-173` limited to 4 args; handwritten impls only | No (pure Rust macro) | Low | Low | Compile test handlers with 5-16 args; unit test dispatch | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:64`

| R2 | Derive macros for extractors | axum `FromRequestParts`; actix-web `FromRequest` | Aether `extract.rs:46-628` handwritten only; no derive | No (pure Rust proc-macro) | Medium | Low | Derive `FromRequest` for custom struct; test extraction | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:65`

| R3 | Zero-copy request params (`Params<'req>` with `&str`) | xitca `router/src/params.rs:72-78` `get() -> Option<&str>`; `path.rs:8-26` `PathRef<'a>` | Aether `serve.rs:1230-1242` copies params to `HashMap<String,String>` per request | No (pure Rust lifetimes) | Medium | Low | Benchmark param lookup allocation count; compare before/after | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:66`

| R4 | Unify `ws_handlers` map with `handlers` map | Aether `serve.rs` separate `ws_handlers` (WS-003 finding) | Separate WebSocket handler registry duplicates routing logic | No | Low | Low | Route registration test covers both HTTP and WS paths | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:67`

| R5 | Extension pricing: make `owned_heap` mandatory | Aether `extensions.rs:124-173` `insert()` passes heap=0; under-reports | `insert()` invisible allocation budget; `insert_sized()` correct but opt-in | No | Low | Low | Test that large `insert()` values are charged correctly | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:68`

**Phase 1 total effort:** Low-Medium. **Risk:** Low. **Value:** High DX improvement, immediate correctness gains. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:70`

### Phase 2 — Middleware & Internal Architecture (Medium Risk, High Value) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:74`

**Phase 2 total effort:** Medium-High. **Risk:** Medium. **Value:** Architecture unlock; enables ecosystem interoperability. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:83`

### Phase 3 — Memory & Allocation (Medium Risk, Measurable Gains) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:87`

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:89`

|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------| - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:90`

| R10 | `SmallStr` for short param keys/values | xitca `router/src/params.rs:12-16` `SmallStr` inline storage | Aether `HashMap<String,String>` allocates on heap for every param | No (pure Rust `smallstr` crate or custom) | Medium | Low | Measure allocations per request with/without SmallStr | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:91`

| R11 | Lazy parameter deserialization | xitca `params.rs:34-59` `LazyParams<'a,T>` | Aether `extract.rs:476-486` deserializes all params eagerly from owned `HashMap` | No | Medium | Low | Benchmark request with unused params; measure CPU saved | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:92`

| R12 | Mandatory heap declaration for extensions | Aether `extensions.rs` best-effort pricing gap (MEM-001) | `insert()` invisible allocations break memory budgeting | No | Low | Low | Test budget enforcement on large extension values | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:93`

**Phase 3 total effort:** Medium. **Risk:** Low-Medium. **Value:** Reduced allocations per request; predictable memory behavior. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:95`

### Phase 4 — Networking & TLS (Medium Risk, Security Critical) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:99`

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:101`

|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------| - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:102`

| R13 | TLS accept deadline (timeout) | Aether `tls.rs:820-830` comment: "caller must bound this future with a timeout" — not implemented | No internal deadline on TLS handshake; Slowloris vulnerability | No | Low | Low | Test TLS handshake with slow ClientHello; verify timeout fires | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:103`

| R14 | Cert resolution: RwLock or Atomic instead of single Mutex | Aether `tls.rs:757-768` `Mutex<Arc<SharedCerts>>` serializes all SNI lookups | Single lock serializes all TLS handshakes on cert lookup | No | Medium | Low | Concurrent TLS handshake test; measure lock wait time | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:104`

| R15 | Event-loop + SSL wrapping at server level | drogon `HttpServer.h:49-52` `enableSSL(TLSPolicyPtr)` | Aether TLS config scattered; no unified server-level SSL policy | No | Medium | Low | SSL reload test; verify policy applies to new connections | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:105`

**Phase 4 total effort:** Medium. **Risk:** Low-Medium. **Value:** Security hardening; TLS DoS resistance. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:107`

### Phase 5 — WebSockets & HTTP/2 (Medium-High Risk, High Value for Real-time) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:111`

**Phase 5 total effort:** Medium. **Risk:** Medium. **Value:** Real-time throughput improvement; preserve existing strengths. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:119`

### Phase 6 — Cross-Language Integration (High Risk, Conditional Value) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:123`

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:125`

|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------| - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:126`

| R19 | C/C++ HTTP parser core (optional) | drogon `HttpRequestParser.h/.cc`, `HttpResponseParser.h/.cc` C++ parsers | Aether `http/src/parser.rs` Rust httparse-based; already fast | **Maybe** — only if C/C++ parser measurably faster AND FFI overhead < gain | High | High | Benchmark: C parser vs Rust parser per-request latency; FFI overhead measured | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:127`

| R20 | C/C++ body pump / zero-copy send | uWebSockets event-loop + buffer management | Aether `body_pump.rs` Rust one-slot lane; already has backpressure | **Maybe** — only if zero-copy send to socket measurably reduces syscalls | High | High | Syscall count per response; compare Rust vs C/C++ implementation | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:128`

| R21 | Python tooling: codegen, test scaffolding, benchmark harness | Python authorized for tooling only | No current codegen or benchmark infrastructure | **Yes** (Python for tooling) | Low | Low | Generated code compiles; benchmarks run reproducibly | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:129`

**Cross-language rule:** R19 and R20 are **conditional**. Implement only if Phase 1-5 benchmarks show Rust cannot meet targets, AND FFI overhead is measured and acceptable. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:131`

### 4. Evaluation Framework for Every Proposal - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:135`

1. **Source:** Which framework and which file/line inspired this? - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:139`

2. **Weakness:** Which exact Aether finding (with line number) does this address? - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:140`

3. **Design:** What is the integration design? (Rust-only? FFI? Python tooling?) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:141`

4. **Evaluation:** Performance benefit estimate, complexity, risks, trade-offs. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:142`

5. **Verification:** How will correctness and performance be measured? (benchmarks, unit tests, fuzz tests) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:143`

**No proposal advances to implementation without answers to all five.** - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:145`

## 5. Verification & Benchmarking Requirements - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:149`

Since zero benchmarks have been executed to date, the following must precede implementation: - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:151`

| Step | Action | Tool/Method | Output | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:153`

|------|--------|-------------|--------| - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:154`

| V1 | Establish baseline benchmarks | 12 proposals from `hamza-benchmarks-benchmark-proposals.md` (BP-001 to BP-012) | Baseline numbers for all metrics | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:155`

| V2 | Define success criteria per proposal | % improvement threshold (e.g., 20% latency reduction, 30% allocation reduction) | Pass/fail criteria | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:156`

| V3 | Reproducible benchmark harness | Python tooling (authorized) or Rust criterion | Automated, version-controlled benchmarks | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:157`

| V4 | Fuzz testing for parser/WebSocket | `cargo-fuzz` or AFL++ | Crash/panic coverage on malformed input | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:158`

| V5 | Cross-language FFI overhead measurement | Benchmark Rust-only vs FFI variant | Decision data for R19/R20 | - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:159`

## 6. Immediate Next Steps (Owner Review Required) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:163`

1. **Review this roadmap** — approve priorities and cross-language policy. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:165`

2. **Approve Phase 1 items** (R1-R5) for implementation — low risk, high DX value. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:166`

3. **Authorize benchmark infrastructure** — execute BP-001 to BP-012 to establish baselines. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:167`

4. **Decide on cross-language** — confirm that C/C++ is permitted conditionally (R19/R20) or rejected outright. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:168`

5. **Schedule implementation** — Phase 1 first, then Phase 2-4 based on measured results. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:169`

## 7. Constraints & Non-Negotiables - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:173`

- **No blind copying:** Every idea must be understood, then adapted or redesigned for Aether. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:175`

- **No language for novelty:** C/C++/Python only when net engineering benefit is proven. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:176`

- **Preserve existing functionality:** HTTP/2 shared core, WebSocket strict parsing, bearer auth sizing — these are Aether strengths; do not regress them. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:177`

- **No complexity without benefit:** Every added abstraction must pay for itself in measured performance or DX. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:178`

- **Documentation only under current constraints:** Implementation requires owner approval and lifting of the read-only constraint on Aether source. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:179`

### 8. Related Documents - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:183`

- `hamza-findings-aether-confirmed.md` — 21 verified findings with source line numbers - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:185`

- `hamza-learning-cross-framework.md` — cross-framework patterns with line numbers - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:186`

- `hamza-comparison-gaps.md` — framework strengths vs Aether gaps - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:187`

- `hamza-benchmarks-benchmark-proposals.md` — 12 benchmark proposals (BP-001 to BP-012) - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:188`

- `hamza-recommendations-improvement-roadmap.md` — 16 recommendations across 5 phases - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:189`

**End of roadmap.** This document is ready for owner review. Implementation begins only after approval. - `framework/docs/engineering-research/hamza-strategic-redesign-roadmap.md:193`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| AETHER — Strategic Redesign & Cross-Language Roadmap | 1 | 5 |
| 1. Cross-Language Principle (Engineering Mandate) | 11 | 15 |
| 2. Research Foundation | 34 | 13 |
| 3. Prioritized Redesign Roadmap | 58 | 0 |
| Phase 1 — Developer Experience (DX) & Correctness (Quick Wins, Low Risk) | 60 | 8 |
| Phase 2 — Middleware & Internal Architecture (Medium Risk, High Value) | 74 | 1 |
| Phase 3 — Memory & Allocation (Medium Risk, Measurable Gains) | 87 | 6 |
| Phase 4 — Networking & TLS (Medium Risk, Security Critical) | 99 | 6 |
| Phase 5 — WebSockets & HTTP/2 (Medium-High Risk, High Value for Real-time) | 111 | 1 |
| Phase 6 — Cross-Language Integration (High Risk, Conditional Value) | 123 | 6 |
| 4. Evaluation Framework for Every Proposal | 135 | 6 |
| 5. Verification & Benchmarking Requirements | 149 | 8 |
| 6. Immediate Next Steps (Owner Review Required) | 163 | 5 |
| 7. Constraints & Non-Negotiables | 173 | 5 |
| 8. Related Documents | 183 | 6 |

per-file cap: 577 quoted decision lines

