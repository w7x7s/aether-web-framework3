# Aether — Deep Engineering Learning, Innovation, and Competitive Development

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/OWNER_VISION.md`
- role: governance / kind: markdown / status: live
- size: 16.9 KiB, 271 line(s), sha256 `bc2d41bbf60a`
- modified: 2026-12-20

## Gist (first paragraph, verbatim)

- Study and learn deeply from the 10 reference frameworks and libraries, extracting maximum engineering value from their architectures, actual source code, algorithms, data structures, and engineering decisions. - `.project-governance/OWNER_VISION.md:5`

## Headings

- ## Appendix A: Implementation Status and Decisions (2026-12-20)
- ### A.1 Scheduler — Optional, Off by Default (Completed)
- ### A.2 Allocation Measurement — Zero-Copy Parser and Writer Confirmed (Completed)
- ### A.3 Feature Matrix Gate (Completed)
- ### A.4 Binary Size — `basic_api` Example (Measured)
- ### A.5 Known Open Items (Not Blocking Trial Use)
- ### A.6 How to Validate
- ### A.7 User Guide
- ## Appendix B: Owner Constraints (Non-Negotiable)
- ## Appendix C: Reference Framework Studies — Decisions Applied and Rejected (2026-12-20)
- ### C.1 Applied (safe, no API break, zero measurements needed)
- ### C.2 Rejected (would break public API or require unsafe)
- ### C.3 Measurement baseline (from studies-informed probes)
- ### C.4 How the studies shaped the current architecture

## Key lines (verbatim)

- [decision] Never reject an excellent solution because it comes from another framework or language. Reuse mature implementations when licensing and compatibility permit. Never preserve weak implementations merely because they already exist. - `.project-governance/OWNER_VISION.md:43`
- [decision] Fix existing problems before introducing additional functionality. Prioritize improvements using evidence and measurements. Never hide existing problems behind new features. - `.project-governance/OWNER_VISION.md:57`
- [decision] Do not blindly follow existing approaches or optimize techniques without proving their benefits. - `.project-governance/OWNER_VISION.md:67`
- [decision] Prefer proven solutions when they are already sufficient. Innovation must demonstrate measurable value. - `.project-governance/OWNER_VISION.md:82`

## Decision coverage (verbatim)

### 1. Deep Learning from Reference Frameworks - `.project-governance/OWNER_VISION.md:3`

Study and learn deeply from the 10 reference frameworks and libraries, extracting maximum engineering value from their architectures, actual source code, algorithms, data structures, and engineering decisions. - `.project-governance/OWNER_VISION.md:5`

### Reference Source Code Directories - `.project-governance/OWNER_VISION.md:7`

1. Axum 0.8.9: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\` - `.project-governance/OWNER_VISION.md:10`

2. Axum Core 0.5.6: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-core-0.5.6\` - `.project-governance/OWNER_VISION.md:11`

3. Actix Web 4.17.0: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-web-4.17.0\` - `.project-governance/OWNER_VISION.md:12`

4. Actix HTTP 3.19.0: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-http-3.19.0\` - `.project-governance/OWNER_VISION.md:13`

5. ntex: `C:\tmp\ntex-src\` - `.project-governance/OWNER_VISION.md:14`

6. Xitca-web: `C:\tmp\xitca-src\` - `.project-governance/OWNER_VISION.md:15`

7. Rocket: `C:\tmp\rocket-src\` - `.project-governance/OWNER_VISION.md:16`

**C / C++:**
8. Drogon: `C:\tmp\drogon-src\`
9. Cinatra: `C:\tmp\cinatra-src\`
10. Oat++: `C:\tmp\oatpp-src\`
11. uWebSockets: `C:\tmp\uwebsockets-src\`
12. facil.io: `C:\tmp\facil-io-src\`
13. facil.io 0.7.x: `C:\tmp\facil-io-0.7x-src\`
14. facil-cstl: `C:\tmp\facil-cstl-src\` - `.project-governance/OWNER_VISION.md:18`

### Research Documentation - `.project-governance/OWNER_VISION.md:27`

`C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework\docs\` - `.project-governance/OWNER_VISION.md:29`

Read and inspect actual source code and previous research whenever deeper learning, verification, or additional investigation is needed. Keep all references accessible throughout development and continuously document new verified findings without losing valuable previous research. - `.project-governance/OWNER_VISION.md:31`

### 2. Maximum Engineering Benefit - `.project-governance/OWNER_VISION.md:33`

For every valuable implementation, algorithm, data structure, or architectural decision, determine whether to: - `.project-governance/OWNER_VISION.md:35`

- **Adopt:** Use it as-is when excellent and suitable. - `.project-governance/OWNER_VISION.md:37`

- **Adapt:** Modify it to fit Aether's architecture. - `.project-governance/OWNER_VISION.md:38`

- **Improve:** Enhance it when meaningful improvements are possible. - `.project-governance/OWNER_VISION.md:39`

- **Combine:** Integrate the strongest ideas from multiple implementations. - `.project-governance/OWNER_VISION.md:40`

- **Redesign:** Create a better solution when existing approaches are insufficient. - `.project-governance/OWNER_VISION.md:41`

Never reject an excellent solution because it comes from another framework or language. Reuse mature implementations when licensing and compatibility permit. Never preserve weak implementations merely because they already exist. - `.project-governance/OWNER_VISION.md:43`

### 3. Multi-Language Engineering Freedom - `.project-governance/OWNER_VISION.md:45`

Rust remains Aether's primary foundation, not a restriction. Freely combine Rust, C, and C++ within the same framework whenever technically justified. - `.project-governance/OWNER_VISION.md:47`

Choose the best language for each component, using carefully designed FFI interfaces while preserving memory safety, ownership correctness, ABI compatibility, portability, security, and maintainability. - `.project-governance/OWNER_VISION.md:49`

Compare mixed-language implementations against pure-Rust alternatives and adopt them only when they provide measurable advantages. - `.project-governance/OWNER_VISION.md:51`

### 4. Fix Existing Problems Before Expanding - `.project-governance/OWNER_VISION.md:53`

Audit the existing codebase and identify bugs, bottlenecks, architectural weaknesses, unnecessary allocations, copying, locking, and CPU work. - `.project-governance/OWNER_VISION.md:55`

Fix existing problems before introducing additional functionality. Prioritize improvements using evidence and measurements. Never hide existing problems behind new features. - `.project-governance/OWNER_VISION.md:57`

### 5. Deep Optimization and First-Principles Thinking - `.project-governance/OWNER_VISION.md:59`

Do not blindly follow existing approaches or optimize techniques without proving their benefits. - `.project-governance/OWNER_VISION.md:67`

### 6. Radical Innovation and Experimental Freedom - `.project-governance/OWNER_VISION.md:69`

Give engineering agents broad intellectual and technical freedom to: - `.project-governance/OWNER_VISION.md:71`

- Invent entirely new algorithms and data structures. - `.project-governance/OWNER_VISION.md:73`

- Combine and improve existing techniques. - `.project-governance/OWNER_VISION.md:74`

- Redesign inefficient internal architectures. - `.project-governance/OWNER_VISION.md:75`

- Refactor or replace substantial amounts of code when justified. - `.project-governance/OWNER_VISION.md:76`

- Explore hardware-aware optimizations and innovative runtime mechanisms. - `.project-governance/OWNER_VISION.md:77`

- Develop new compilation and execution strategies. - `.project-governance/OWNER_VISION.md:78`

No arbitrary restrictions on creativity or code volume, provided changes solve genuine problems and respect project governance. - `.project-governance/OWNER_VISION.md:80`

Prefer proven solutions when they are already sufficient. Innovation must demonstrate measurable value. - `.project-governance/OWNER_VISION.md:82`

### 7. Rigorous Experimentation and Validation - `.project-governance/OWNER_VISION.md:84`

1. Identify the problem and establish a measurable baseline. - `.project-governance/OWNER_VISION.md:88`

2. Research existing alternatives and formulate a testable hypothesis. - `.project-governance/OWNER_VISION.md:89`

3. Implement experiments in an isolated workspace under `C:\tmp`. - `.project-governance/OWNER_VISION.md:90`

4. Test correctness, security, compatibility, and regression behavior. - `.project-governance/OWNER_VISION.md:91`

5. Compare against the strongest relevant alternatives. - `.project-governance/OWNER_VISION.md:92`

6. Repeat controlled experiments to ensure reproducibility. - `.project-governance/OWNER_VISION.md:93`

7. Test under realistic, high-concurrency, resource-limited, and adversarial workloads. - `.project-governance/OWNER_VISION.md:94`

8. Obtain independent technical review of the implementation and evidence. - `.project-governance/OWNER_VISION.md:95`

9. Retain successful improvements, reject ineffective ones, and document inconclusive experiments. - `.project-governance/OWNER_VISION.md:96`

A 10× theoretical improvement means nothing without experimental proof. A 2× measured improvement is more valuable than an unverified 100× claim. Smaller improvements are also valuable when reproducible and justified. - `.project-governance/OWNER_VISION.md:100`

### 8. Evidence-Based Performance and Competitive Goals - `.project-governance/OWNER_VISION.md:102`

Build Aether to compete with and surpass mature frameworks, particularly AAxum 0.8.9، Axum Core 0.5.6، Actix Web 4.17.0، Actix HTTP 3.19.0، ntex، Xitca-web، Rocket، Drogon، Cinatra، Oat++، uWebSockets، facil.io، facil.io 0.7.x، facil-cstl., under fair and reproducible workloads. - `.project-governance/OWNER_VISION.md:104`

Measure throughput, P50/P95/P99 latency, CPU, RAM, allocations per request, scalability, startup time, compilation time, incremental rebuild latency, and executable size. - `.project-governance/OWNER_VISION.md:106`

Compare equivalent applications under identical conditions. Never claim superiority without evidence. The owner performs authoritative throughput, latency, CPU, and RAM measurements. - `.project-governance/OWNER_VISION.md:108`

### 9. Independent Review and Multi-Agent Engineering - `.project-governance/OWNER_VISION.md:110`

Establish coordinated specialized AI agents for architecture, source-code research, bug discovery, performance optimization, algorithm design, implementation, testing, security, and independent review. - `.project-governance/OWNER_VISION.md:112`

Agents should collaborate, challenge assumptions, verify one another's findings, and document results and remaining problems. - `.project-governance/OWNER_VISION.md:114`

The multi-agent engineering system must not introduce runtime overhead into production applications. - `.project-governance/OWNER_VISION.md:116`

### 10. Preserve Quality and Developer Experience - `.project-governance/OWNER_VISION.md:118`

Preserve essential functionality, correctness, security, reliability, compatibility, and maintainability throughout development. - `.project-governance/OWNER_VISION.md:120`

Never sacrifice correctness or security for performance. - `.project-governance/OWNER_VISION.md:122`

Keep developer workflows simple through familiar commands such as `dev`, `run`, `build`, `test`, and `check`, intelligent defaults, natural Cargo integration, clear diagnostics, and consistent Windows/Linux behavior, with macOS support where feasible. - `.project-governance/OWNER_VISION.md:124`

Advanced internal engineering must not create unnecessary complexity for framework users. - `.project-governance/OWNER_VISION.md:126`

### 11. Final Engineering Principle - `.project-governance/OWNER_VISION.md:128`

**Ultimate objective: Build Aether into an exceptionally capable, fast, resource-efficient, reliable, secure, and developer-friendly framework capable of competing with and surpassing its references.** - `.project-governance/OWNER_VISION.md:136`

## Appendix A: Implementation Status and Decisions (2026-12-20) - `.project-governance/OWNER_VISION.md:140`

### A.1 Scheduler — Optional, Off by Default (Completed) - `.project-governance/OWNER_VISION.md:142`

**Decision:** The adaptive scheduler is now optional and disabled by default (`default = []` in `aether/Cargo.toml`). A standalone stub module (`scheduling_stub.rs`) provides all types and constants when the feature is off, so every call site compiles without linking `aether-scheduler`. Only real scheduler call sites are gated with `#[cfg(feature = "scheduler")]`. - `.project-governance/OWNER_VISION.md:144`

**Files changed:** - `.project-governance/OWNER_VISION.md:146`

- `framework/aether/Cargo.toml` — added `scheduler = ["dep:aether-scheduler"]` feature; `full` includes `"scheduler"`. - `.project-governance/OWNER_VISION.md:147`

- `framework/aether/src/lib.rs` — `#[cfg(feature="scheduler")] pub mod scheduling;` / `#[cfg(not(...))] pub mod scheduling_stub;`. - `.project-governance/OWNER_VISION.md:148`

- `framework/aether/src/scheduling_stub.rs` (new) — `JobId`, `NewJob`, `SchedulingConfig`, `ResourceConfig`, `ResourceSnapshot`, constants = 0, `AdmitFailure`, `QueueDiag`, `SchedulingLayer`, `AdmissionGuard`. - `.project-governance/OWNER_VISION.md:149`

- `framework/aether/src/app.rs`, `app_impl.rs`, `conn.rs`, `server.rs`, `body_pump.rs`, `request.rs`, `extensions.rs`, `http2.rs`, `serve/dispatch.rs`, `serve/mod.rs` — all scheduler references use `crate::scheduling` unconditionally; gated only where real scheduler behavior is needed. - `.project-governance/OWNER_VISION.md:150`

**Validation:** `cargo check -p aether` (default), `--features scheduler`, `--features full` all pass. `cargo test -p aether` default: 58 unit + 12 doctest passed; `--features scheduler`: 67 unit + 12 doctest passed. - `.project-governance/OWNER_VISION.md:152`

### A.2 Allocation Measurement — Zero-Copy Parser and Writer Confirmed (Completed) - `.project-governance/OWNER_VISION.md:154`

**Finding:** `parse_request` and `write_http1_to` into pre-sized `BytesMut` are **0 allocations/op** (verified with counting allocator and instrument check `string_push = 1.00`). - `.project-governance/OWNER_VISION.md:156`

**Remaining cost:** `parts_from_view` builds owned `RequestParts` at **4 allocations/op**: - `.project-governance/OWNER_VISION.md:158`

- `raw_uri`: 1.00 - `.project-governance/OWNER_VISION.md:159`

- `path`: 1.00 - `.project-governance/OWNER_VISION.md:160`

- `header_store`: 1.00 (private) - `.project-governance/OWNER_VISION.md:161`

- `request_id`: 1.00 (public) - `.project-governance/OWNER_VISION.md:162`

**Decision:** PERF-006 zero-copy request path is **parked**. Three of the four allocations are inherent to public `String` fields (`raw_uri`, `path`, `request_id`); removing them requires an API-breaking change or unsafe sharing. The private header buffer could be inlined (4→3) but needs a new type and has no measured end-to-end benefit. Under the rule not to trade memory safety or API compatibility for one allocation, it awaits an owner-approved API decision or a profile showing header-store dominance. - `.project-governance/OWNER_VISION.md:164`

**Bench:** `framework/aether/benches/parts_bench.rs` (harness=false, counting allocator) remains the baseline harness. - `.project-governance/OWNER_VISION.md:166`

### A.3 Feature Matrix Gate (Completed) - `.project-governance/OWNER_VISION.md:168`

**Result:** All green except one pre-existing failure unrelated to this work: - `.project-governance/OWNER_VISION.md:174`

- `connection::tests::compression::prepared_message_respects_sliding_window_when_takeover_enabled` under `cargo test -p aether-websocket --all-features` (verified it fails identically on unmodified code). - `.project-governance/OWNER_VISION.md:175`

### A.4 Binary Size — `basic_api` Example (Measured) - `.project-governance/OWNER_VISION.md:177`

Both builds smoke-tested successfully against `GET /`, `/health`, `/api/users`, `/users/{id}`, and `POST /api/items`. - `.project-governance/OWNER_VISION.md:184`

### A.5 Known Open Items (Not Blocking Trial Use) - `.project-governance/OWNER_VISION.md:186`

| Item | Why not done | - `.project-governance/OWNER_VISION.md:188`

|------|--------------| - `.project-governance/OWNER_VISION.md:189`

| PERF-006 zero-copy request path | Requires public API change or unsafe; no measured end-to-end benefit yet | - `.project-governance/OWNER_VISION.md:190`

| PERF-002/003 request-id copy | Mutable public `request_id` contract pinned by `tests/tests/request_id_contract.rs` | - `.project-governance/OWNER_VISION.md:191`

| CONC-002 scheduler lock sharding | Needs profiling first | - `.project-governance/OWNER_VISION.md:192`

| CONC-003 worker-local state | Needs contention evidence | - `.project-governance/OWNER_VISION.md:193`

| ARCH-001 split app.rs/serve.rs | Large pure refactor, dedicated reviewable step | - `.project-governance/OWNER_VISION.md:194`

| ARCH-002 runtime crate fate | Owner decision: deprecate/remove or complete | - `.project-governance/OWNER_VISION.md:195`

| Rust+C SIMD prototype | Only after Rust-only wins are exhausted and a measured gap exists | - `.project-governance/OWNER_VISION.md:196`

### A.6 How to Validate - `.project-governance/OWNER_VISION.md:198`

From `framework/`: - `.project-governance/OWNER_VISION.md:200`

### A.7 User Guide - `.project-governance/OWNER_VISION.md:210`

Complete usage documentation for building real sites with Aether is at:
`C:\Users\hamza\Desktop\nwfm\aether-web-framework\docs\USAGE_GUIDE_AR.md` - `.project-governance/OWNER_VISION.md:212`

Includes: quick start, routing, request extraction, middleware, app state, TLS/HTTPS, HTTP/2, WebSocket, compression, OpenAPI, environment config, release build optimization, full production example, known issues, and pre-release checklist. - `.project-governance/OWNER_VISION.md:215`

## Appendix B: Owner Constraints (Non-Negotiable) - `.project-governance/OWNER_VISION.md:219`

1. **No throughput/latency claims without measurement.** Evidence = verified-by-test or "not measured." - `.project-governance/OWNER_VISION.md:221`

2. **No memory-safety or API-compatibility sacrifices for a single allocation.** - `.project-governance/OWNER_VISION.md:222`

3. **No `unsafe` introduced solely to reduce allocation count.** - `.project-governance/OWNER_VISION.md:223`

4. **API decisions require owner approval.** Public type/lifetime changes are not implementation details. - `.project-governance/OWNER_VISION.md:224`

5. **Fix before expanding.** Existing problems must be resolved before new features. - `.project-governance/OWNER_VISION.md:225`

6. **No commit/push/publish without owner approval.** - `.project-governance/OWNER_VISION.md:226`

## Appendix C: Reference Framework Studies — Decisions Applied and Rejected (2026-12-20) - `.project-governance/OWNER_VISION.md:230`

All studies are in `framework/docs/`. Sources were read locally (`C:\tmp\*` and cargo registry). Each axis was judged adopt/adapt/improve/combine/redesign/reject per OWNER_VISION §2. - `.project-governance/OWNER_VISION.md:232`

### C.2 Rejected (would break public API or require unsafe) - `.project-governance/OWNER_VISION.md:245`

| Study | Axis | Idea | Reason rejected | - `.project-governance/OWNER_VISION.md:247`

|-------|------|------|-----------------| - `.project-governance/OWNER_VISION.md:248`

| PERF-006 analysis | Request path | Zero-copy `raw_uri`/`path`/`request_id` in `parts_from_view` | 3 of 4 allocations are public `String` fields; changing them breaks `RequestParts` API. Parked pending owner-approved API decision. | - `.project-governance/OWNER_VISION.md:249`

| Xitca-web | Config | Const-generic header/read/write limits | API break; runtime config is more flexible. Rejected now, optional fixed-profile build later. | - `.project-governance/OWNER_VISION.md:250`

| Xitca-web | Extractors | GAT-based `FromRequest<'a, Req>` for borrowed extraction | Large rewrite of extractor system; simpler concrete context is safe and auditable. Deferred. | - `.project-governance/OWNER_VISION.md:251`

| Xitca-web | Response | Response built from request heap allocation | Requires ownership/lifetime redesign of response/request boundary. Deferred. | - `.project-governance/OWNER_VISION.md:252`

| Actix-web | Body | `Body` trait abstraction (`BodyStream`, `BoxBody`) | High churn; current two-mode model (Bytes or stream) is simple and correct. Deferred. | - `.project-governance/OWNER_VISION.md:253`

### C.4 How the studies shaped the current architecture - `.project-governance/OWNER_VISION.md:264`

- **Concrete dispatch kept** (not Xitca's generic service composition) — clearer to audit, matches Aether's "single framework" goal. - `.project-governance/OWNER_VISION.md:266`

- **Handler clone removed** — Actix pattern adapted safely. - `.project-governance/OWNER_VISION.md:267`

- **Allow-header dedup** — Actix pattern applied narrowly. - `.project-governance/OWNER_VISION.md:268`

- **Write buffer reuse** — Actix/Xitca pattern applied per-connection. - `.project-governance/OWNER_VISION.md:269`

- **Zero-copy body** — Xitca pattern applied (MVP10). - `.project-governance/OWNER_VISION.md:270`

- **Scheduler optional** — New design, not copied from any reference; stub module avoids `#[cfg]` on struct fields (invalid Rust). - `.project-governance/OWNER_VISION.md:271`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether — Deep Engineering Learning, Innovation, and Competitive Development | 1 | 0 |
| 1. Deep Learning from Reference Frameworks | 3 | 1 |
| Reference Source Code Directories | 7 | 15 |
| Research Documentation | 27 | 2 |
| 2. Maximum Engineering Benefit | 33 | 7 |
| 3. Multi-Language Engineering Freedom | 45 | 3 |
| 4. Fix Existing Problems Before Expanding | 53 | 2 |
| 5. Deep Optimization and First-Principles Thinking | 59 | 1 |
| 6. Radical Innovation and Experimental Freedom | 69 | 9 |
| 7. Rigorous Experimentation and Validation | 84 | 10 |
| 8. Evidence-Based Performance and Competitive Goals | 102 | 3 |
| 9. Independent Review and Multi-Agent Engineering | 110 | 3 |
| 10. Preserve Quality and Developer Experience | 118 | 4 |
| 11. Final Engineering Principle | 128 | 1 |
| Appendix A: Implementation Status and Decisions (2026-12-20) | 140 | 0 |
| A.1 Scheduler — Optional, Off by Default (Completed) | 142 | 7 |
| A.2 Allocation Measurement — Zero-Copy Parser and Writer Confirmed (Completed) | 154 | 8 |
| A.3 Feature Matrix Gate (Completed) | 168 | 2 |
| A.4 Binary Size — `basic_api` Example (Measured) | 177 | 1 |
| A.5 Known Open Items (Not Blocking Trial Use) | 186 | 9 |
| A.6 How to Validate | 198 | 1 |
| A.7 User Guide | 210 | 3 |
| Appendix B: Owner Constraints (Non-Negotiable) | 219 | 6 |
| Appendix C: Reference Framework Studies — Decisions Applied and Rejected (2026-12-20) | 230 | 1 |
| C.1 Applied (safe, no API break, zero measurements needed) | 234 | 0 |
| C.2 Rejected (would break public API or require unsafe) | 245 | 7 |
| C.3 Measurement baseline (from studies-informed probes) | 255 | 0 |
| C.4 How the studies shaped the current architecture | 264 | 6 |

per-file cap: 577 quoted decision lines

