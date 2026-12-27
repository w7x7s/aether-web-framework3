# Research Progress

## Mission constraints (active)
- Research/analysis only. No implementation.
- Only allowed writes: `framework/docs/engineering-research/**`.
- No source/config/test/benchmark/git-history changes.

## Checkpoint
- Date: 2026-12-19
- Last completed checkpoint: follow-up tail audit completed for `aether/src/http2.rs` and `aether/src/tls.rs` (inventory now 191 deep, 0 partial, 0 pending). Added deeper source-pass notes for Xitca H1 dispatcher, ntex-http body model, Rocket router, Actix H1 dispatcher, and facil.io 0.7.x http1 parser. Findings updated (MEM-003, SEC-012). No measurements run.
- Follow-up completed (user-selected): added `comparisons/hotpath-deep-dive-rust.md`, recommendation design docs, and `recommendations/strategic-redesign-roadmap.md` (cross-language evaluation included). No code changes.

## Phase status

| Phase | Status | Evidence |
|---|---|---|
| 1. Aether baseline | COMPLETE | 191/191 files marked deep in `aether/file-inventory.md` (including http2/tls tail audit). |
| 2. Rust framework investigation | PARTIAL (prior notes) | Prior axis studies exist in `framework/docs/` (Axum/Actix/ntex/Xitca/Rocket). Needs migration/verification into this tree. |
| 3. C/C++ investigation | COMPLETE (evidence-based pass, no measurements) | Drogon/Cinatra/Oat++/uWebSockets/facil.io docs added; facil.io 0.7.x vs CSTL/0.8.x separated. Deeper internals remain optional follow-up. |
| 4. Underlying tech investigation | COMPLETE (initial+practical) | hyper-tokio-tower.md documents Tower contract, Tokio/h2/bytes role, and OS I/O portability note. |
| 5. Cross-framework comparison | COMPLETE | `comparisons/cross-framework-axis-comparison.md` added. |
| 6. Performance/architecture evaluation | COMPLETE (source/benchmark-source only) | Findings register + benchmark audit. No measurements run. |
| 7. Recommendations/roadmap | COMPLETE | `recommendations/roadmap.md` with adopt/adapt/redesign/reject and verification plan. |
| 8. Documentation consolidation | COMPLETE | Executive summary/progress/index/findings/comparisons/recommendations updated. |

## Inspected (this session)
- Governance: AGENTS + `.project-governance` SYSTEM_PROMPT/OWNER_VISION/WORKING_CONTEXT/CHECKLISTS/skills-recurring.
- Aether manifests: `framework/Cargo.toml`, `aether/Cargo.toml`, `http/Cargo.toml`, `router/Cargo.toml`, `runtime/Cargo.toml`.
- Aether source deep-read: `aether/src/{lib,app,serve,handler,config,transport,body_pump,request_body,scheduling,extensions,extract}.rs`; `http/src/{lib,parser,response,limits,header,method,multipart,url}.rs`; `router/src/{lib,trie,params,node}.rs`; `core/src/{lib,error,diagnostic,arena,bitset,ccb}.rs`; `runtime/src/{lib,worker}.rs`; `middleware/src/{lib,cors}.rs`.
- Reference repos confirmed present: axum/axum-core/actix-web/actix-http registry; ntex/xitca/rocket/drogon/cinatra/oatpp/uwebsockets/facil-io/facil-io-0.7x/facil-cstl in `C:\tmp`.

## Confirmed findings (initial)
- PERF-001 handler clone in dispatch.
- PERF-002 request-id alloc/copy per request.
- PERF-003 request-id dedupe blocked by mutable contract (test evidence).
- PERF-004 router params clone on match.
- HTTP-001 Allow header unconditional push/possible duplication.
- ARCH-001 large app/serve files.
- ARCH-002 runtime crate legacy prototype.
- SEC-001 positive: parser/limits smuggling/budget posture (structural evidence).
- HTTP-002 positive: streamed one-slot lane + repricing.
- MEM-001 extension pricing best-effort by design.
- CONC-001 scheduler integration present, real-path gain unproven.
- ROUTER-001 uncompressed segment trie by design.
- DX-001 handler/extractor arity limited (manual impls).

## Additional evidence notes (this pass)
- `http/header.rs`: `SmallVec<[HeaderView;16]>` keeps common headers inline (good for alloc reduction).
- `http/method.rs`: bitmask method representation supports O(1) method checks.
- `http/multipart.rs`: borrowed parsing, explicit limits (`MAX_PARTS`, header size/count), binary-safe delimiter scan.
- `core/arena.rs`: request-scoped bump arena exists but default path does not use it (per `aether/lib.rs`); reset requires `&mut` for safety.
- `core/ccb.rs`: compact connection control block exists but production integration needs verification.
- `middleware/cors.rs`: deny-by-default allow-list, Vary handling, credentials/wildcard rule enforced.

## Pending Aether files (not deep-read)
- (http2/tls read partially; need full read)
- `http/src/static_files.rs` + `http/tests/parser_property.rs`
- (compression read partially; need full read)
- `scheduler/src/*` + scheduler tests/examples
- `security/src/*` + test
- `websocket/src/*`
- `validation/src/*`, `dependency/src/*`, `openapi/src/*`
- `benchmarks/*`, `examples/*`, `tests/*`, `fuzz/*`, `tools/*`, `docs/*`

## Last updated
- 2026-12-19 (continued baseline pass)













