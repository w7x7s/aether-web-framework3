# AETHER — Strategic Redesign & Cross-Language Roadmap

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED from source code reads (Aether + 9 reference frameworks)
**Scope:** Documentation / planning only. No implementation on Aether source under current constraints.
**Allowed write path:** `framework/docs/engineering-research/**`

---

## 1. Cross-Language Principle (Engineering Mandate)

Aether is **not restricted to Rust**. The following languages are authorized where they provide measurable engineering value:

| Language | Authorized Use | Justification Criteria |
|----------|---------------|----------------------|
| **Rust** | Core framework, safety, ownership, concurrency, application architecture | Default choice; memory safety without GC; fearless concurrency |
| **C** | Low-level performance-critical operations, efficient native implementations | Only when FFI overhead < performance gain; must prove net benefit |
| **C++** | Advanced networking, optimized algorithms, high-performance components | Only when C++ library provides capability Rust lacks cost-effectively |
| **Python** | Development tooling, automation, code generation, testing | Never on the hot HTTP request path; justified for DX tasks only |

**Rule:** Do not introduce C/C++ merely for novelty. Every cross-language component must demonstrate:
1. Actual performance benefit over pure Rust (measured, not theoretical)
2. FFI overhead accounted for and acceptable
3. Memory ownership model clearly defined and safe
4. Portability maintained (target platforms supported)
5. Build complexity justified
6. Maintainability and debugging costs acceptable

Python's natural home is tooling/tests/codegen, **not** the critical HTTP request path.

---

## 2. Research Foundation

All proposals below are grounded in verified source-code evidence from:

**Aether source (deep-read):**
- `framework/aether/src/lib.rs`, `app.rs`, `serve.rs`, `transport.rs`, `handler.rs`, `scheduling.rs`, `body_pump.rs`, `request_body.rs`, `config.rs`
- `framework/http/src/parser.rs`, `response.rs`, `limits.rs`
- `framework/aether/src/http2.rs`, `tls.rs`, `extract.rs`, `extensions.rs`, `auth.rs`
- `framework/aether/src/websocket/src/lib.rs`, `connection.rs`
- `framework/aether/src/middleware/src/lib.rs`

**Reference frameworks (source reads):**
- **ntex-service** (`chain.rs`, `pipeline.rs`) — service chain composition, shared readiness
- **xitca-web/router** (`context.rs`, `path.rs`, `params.rs`, `router/src/params.rs`) — zero-copy params, context-first design
- **axum 0.8.9** (`handler/mod.rs`, `handler/service.rs`) — Handler→Service adapter, arity macros
- **actix-web 4.17.0** (`app.rs`, `extract.rs`) — generic App builder, FromRequest trait
- **drogon** (`HttpServer.h`) — event-loop + SSL wrapping at server level
- **uWebSockets** (`Loop.h`, `WebSocket.h`) — PreparedMessage pre-compression
- **rocket, cinatra, oatpp, facil.io, facil-cstl** — directory structure inspected only

**Verification status:** 21 findings confirmed with exact line numbers; zero benchmarks executed; all performance claims are INFERRED/HYPOTHESIS until measured.

---

## 3. Prioritized Redesign Roadmap

### Phase 1 — Developer Experience (DX) & Correctness (Quick Wins, Low Risk)

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification |
|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------|
| R1 | Handler arity macros (up to 16 args) | axum `handler/mod.rs:138-148` coherence workaround + blanket impls | Aether `handler.rs:67-173` limited to 4 args; handwritten impls only | No (pure Rust macro) | Low | Low | Compile test handlers with 5-16 args; unit test dispatch |
| R2 | Derive macros for extractors | axum `FromRequestParts`; actix-web `FromRequest` | Aether `extract.rs:46-628` handwritten only; no derive | No (pure Rust proc-macro) | Medium | Low | Derive `FromRequest` for custom struct; test extraction |
| R3 | Zero-copy request params (`Params<'req>` with `&str`) | xitca `router/src/params.rs:72-78` `get() -> Option<&str>`; `path.rs:8-26` `PathRef<'a>` | Aether `serve.rs:1230-1242` copies params to `HashMap<String,String>` per request | No (pure Rust lifetimes) | Medium | Low | Benchmark param lookup allocation count; compare before/after |
| R4 | Unify `ws_handlers` map with `handlers` map | Aether `serve.rs` separate `ws_handlers` (WS-003 finding) | Separate WebSocket handler registry duplicates routing logic | No | Low | Low | Route registration test covers both HTTP and WS paths |
| R5 | Extension pricing: make `owned_heap` mandatory | Aether `extensions.rs:124-173` `insert()` passes heap=0; under-reports | `insert()` invisible allocation budget; `insert_sized()` correct but opt-in | No | Low | Low | Test that large `insert()` values are charged correctly |

**Phase 1 total effort:** Low-Medium. **Risk:** Low. **Value:** High DX improvement, immediate correctness gains.

---

### Phase 2 — Middleware & Internal Architecture (Medium Risk, High Value)

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification |
|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------|
| R6 | Tower-compatible `Service` trait for middleware | ntex `chain.rs:302-329` `Service<St, Req>` trait; `Pipeline` shared readiness | Aether `MiddlewareEntry = Arc<dyn Fn>` type-erased; no `ready()` per middleware; no tower interop | No (pure Rust trait) | High | Medium | Tower middleware compatibility test; benchmark middleware chain throughput |
| R7 | Shared readiness pipeline (bind/call/ready/shutdown) | ntex `pipeline.rs:73-125` readiness shared across bindings | Aether `scheduling.rs` single `Mutex<SchedulerEngine>`; all requests serialize on one lock | No | Medium | Medium | Concurrent request test; measure lock contention reduction |
| R8 | Context-first handler design | xitca `context.rs` `WebContext` passed through chain | Aether threads individual extractors; no unified context object | No | Medium | Low | Handler receives context; test context state propagation |
| R9 | Handler→Service adapter | axum `handler/service.rs:22-26` `HandlerService<H,T,S>` | Aether `Handler` trait not tower-compatible; cannot reuse tower middleware ecosystem | No | Medium | Low | Wrap Aether handler in tower `Service`; test middleware composition |

**Phase 2 total effort:** Medium-High. **Risk:** Medium. **Value:** Architecture unlock; enables ecosystem interoperability.

---

### Phase 3 — Memory & Allocation (Medium Risk, Measurable Gains)

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification |
|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------|
| R10 | `SmallStr` for short param keys/values | xitca `router/src/params.rs:12-16` `SmallStr` inline storage | Aether `HashMap<String,String>` allocates on heap for every param | No (pure Rust `smallstr` crate or custom) | Medium | Low | Measure allocations per request with/without SmallStr |
| R11 | Lazy parameter deserialization | xitca `params.rs:34-59` `LazyParams<'a,T>` | Aether `extract.rs:476-486` deserializes all params eagerly from owned `HashMap` | No | Medium | Low | Benchmark request with unused params; measure CPU saved |
| R12 | Mandatory heap declaration for extensions | Aether `extensions.rs` best-effort pricing gap (MEM-001) | `insert()` invisible allocations break memory budgeting | No | Low | Low | Test budget enforcement on large extension values |

**Phase 3 total effort:** Medium. **Risk:** Low-Medium. **Value:** Reduced allocations per request; predictable memory behavior.

---

### Phase 4 — Networking & TLS (Medium Risk, Security Critical)

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification |
|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------|
| R13 | TLS accept deadline (timeout) | Aether `tls.rs:820-830` comment: "caller must bound this future with a timeout" — not implemented | No internal deadline on TLS handshake; Slowloris vulnerability | No | Low | Low | Test TLS handshake with slow ClientHello; verify timeout fires |
| R14 | Cert resolution: RwLock or Atomic instead of single Mutex | Aether `tls.rs:757-768` `Mutex<Arc<SharedCerts>>` serializes all SNI lookups | Single lock serializes all TLS handshakes on cert lookup | No | Medium | Low | Concurrent TLS handshake test; measure lock wait time |
| R15 | Event-loop + SSL wrapping at server level | drogon `HttpServer.h:49-52` `enableSSL(TLSPolicyPtr)` | Aether TLS config scattered; no unified server-level SSL policy | No | Medium | Low | SSL reload test; verify policy applies to new connections |

**Phase 4 total effort:** Medium. **Risk:** Low-Medium. **Value:** Security hardening; TLS DoS resistance.

---

### Phase 5 — WebSockets & HTTP/2 (Medium-High Risk, High Value for Real-time)

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification |
|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------|
| R16 | WebSocket `PreparedMessage` pre-compression | uWebSockets `Loop.h:30-35` `PreparedMessage`; `WebSocket.h:105` `sendPrepared()` | Aether `connection.rs:48-61` no pre-compression; every message compressed on send | No (pure Rust) | Medium | Medium | Broadcast test; measure CPU per message with/without pre-compression |
| R17 | HTTP/2 + HTTP/1 same core (preserve Aether strength) | Aether `http2.rs:1-24, 282-283`; `serve.rs:55-95` shared `ServiceCore` | This is an Aether **strength**, not weakness. Preserve in redesign. | N/A | N/A | N/A | Regression test: identical response for H1 and H2 |
| R18 | WebSocket strict frame parsing (preserve Aether strength) | Aether `websocket/src/lib.rs:51-126` RFC 6455 strict validation | Aether **strength**. Preserve. | N/A | N/A | N/A | Fuzz test invalid frames; verify rejection |

**Phase 5 total effort:** Medium. **Risk:** Medium. **Value:** Real-time throughput improvement; preserve existing strengths.

---

### Phase 6 — Cross-Language Integration (High Risk, Conditional Value)

| ID | Proposal | Source Evidence | Aether Weakness Addressed | Cross-Language? | Effort | Risk | Verification |
|----|----------|-----------------|--------------------------|-----------------|--------|------|--------------|
| R19 | C/C++ HTTP parser core (optional) | drogon `HttpRequestParser.h/.cc`, `HttpResponseParser.h/.cc` C++ parsers | Aether `http/src/parser.rs` Rust httparse-based; already fast | **Maybe** — only if C/C++ parser measurably faster AND FFI overhead < gain | High | High | Benchmark: C parser vs Rust parser per-request latency; FFI overhead measured |
| R20 | C/C++ body pump / zero-copy send | uWebSockets event-loop + buffer management | Aether `body_pump.rs` Rust one-slot lane; already has backpressure | **Maybe** — only if zero-copy send to socket measurably reduces syscalls | High | High | Syscall count per response; compare Rust vs C/C++ implementation |
| R21 | Python tooling: codegen, test scaffolding, benchmark harness | Python authorized for tooling only | No current codegen or benchmark infrastructure | **Yes** (Python for tooling) | Low | Low | Generated code compiles; benchmarks run reproducibly |

**Cross-language rule:** R19 and R20 are **conditional**. Implement only if Phase 1-5 benchmarks show Rust cannot meet targets, AND FFI overhead is measured and acceptable.

---

## 4. Evaluation Framework for Every Proposal

Before implementing any proposal, answer these five questions:

1. **Source:** Which framework and which file/line inspired this?
2. **Weakness:** Which exact Aether finding (with line number) does this address?
3. **Design:** What is the integration design? (Rust-only? FFI? Python tooling?)
4. **Evaluation:** Performance benefit estimate, complexity, risks, trade-offs.
5. **Verification:** How will correctness and performance be measured? (benchmarks, unit tests, fuzz tests)

**No proposal advances to implementation without answers to all five.**

---

## 5. Verification & Benchmarking Requirements

Since zero benchmarks have been executed to date, the following must precede implementation:

| Step | Action | Tool/Method | Output |
|------|--------|-------------|--------|
| V1 | Establish baseline benchmarks | 12 proposals from `hamza-benchmarks-benchmark-proposals.md` (BP-001 to BP-012) | Baseline numbers for all metrics |
| V2 | Define success criteria per proposal | % improvement threshold (e.g., 20% latency reduction, 30% allocation reduction) | Pass/fail criteria |
| V3 | Reproducible benchmark harness | Python tooling (authorized) or Rust criterion | Automated, version-controlled benchmarks |
| V4 | Fuzz testing for parser/WebSocket | `cargo-fuzz` or AFL++ | Crash/panic coverage on malformed input |
| V5 | Cross-language FFI overhead measurement | Benchmark Rust-only vs FFI variant | Decision data for R19/R20 |

---

## 6. Immediate Next Steps (Owner Review Required)

1. **Review this roadmap** — approve priorities and cross-language policy.
2. **Approve Phase 1 items** (R1-R5) for implementation — low risk, high DX value.
3. **Authorize benchmark infrastructure** — execute BP-001 to BP-012 to establish baselines.
4. **Decide on cross-language** — confirm that C/C++ is permitted conditionally (R19/R20) or rejected outright.
5. **Schedule implementation** — Phase 1 first, then Phase 2-4 based on measured results.

---

## 7. Constraints & Non-Negotiables

- **No blind copying:** Every idea must be understood, then adapted or redesigned for Aether.
- **No language for novelty:** C/C++/Python only when net engineering benefit is proven.
- **Preserve existing functionality:** HTTP/2 shared core, WebSocket strict parsing, bearer auth sizing — these are Aether strengths; do not regress them.
- **No complexity without benefit:** Every added abstraction must pay for itself in measured performance or DX.
- **Documentation only under current constraints:** Implementation requires owner approval and lifting of the read-only constraint on Aether source.

---

## 8. Related Documents

- `hamza-findings-aether-confirmed.md` — 21 verified findings with source line numbers
- `hamza-learning-cross-framework.md` — cross-framework patterns with line numbers
- `hamza-comparison-gaps.md` — framework strengths vs Aether gaps
- `hamza-benchmarks-benchmark-proposals.md` — 12 benchmark proposals (BP-001 to BP-012)
- `hamza-recommendations-improvement-roadmap.md` — 16 recommendations across 5 phases

---

**End of roadmap.** This document is ready for owner review. Implementation begins only after approval.