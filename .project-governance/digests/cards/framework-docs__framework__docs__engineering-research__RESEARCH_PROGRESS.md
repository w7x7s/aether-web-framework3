# Mission constraints (active)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/RESEARCH_PROGRESS.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.7 KiB, 79 line(s), sha256 `21ed665dda63`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Research/analysis only. No implementation. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:4`

## Headings

- ## Mission constraints (active)
- ## Checkpoint
- ## Phase status
- ## Inspected (this session)
- ## Confirmed findings (initial)
- ## Additional evidence notes (this pass)
- ## Pending Aether files (not deep-read)
- ## Last updated

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:1`

﻿# Research Progress - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:1`

## Mission constraints (active) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:3`

- Research/analysis only. No implementation. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:4`

- Only allowed writes: `framework/docs/engineering-research/**`. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:5`

- No source/config/test/benchmark/git-history changes. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:6`

### Checkpoint - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:8`

- Date: 2026-12-19 - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:9`

- Last completed checkpoint: follow-up tail audit completed for `aether/src/http2.rs` and `aether/src/tls.rs` (inventory now 191 deep, 0 partial, 0 pending). Added deeper source-pass notes for Xitca H1 dispatcher, ntex-http body model, Rocket router, Actix H1 dispatcher, and facil.io 0.7.x http1 parser. Findings updated (MEM-003, SEC-012). No measurements run. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:10`

- Follow-up completed (user-selected): added `comparisons/hotpath-deep-dive-rust.md`, recommendation design docs, and `recommendations/strategic-redesign-roadmap.md` (cross-language evaluation included). No code changes. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:11`

### Inspected (this session) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:26`

- Governance: AGENTS + `.project-governance` SYSTEM_PROMPT/OWNER_VISION/WORKING_CONTEXT/CHECKLISTS/skills-recurring. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:27`

- Aether manifests: `framework/Cargo.toml`, `aether/Cargo.toml`, `http/Cargo.toml`, `router/Cargo.toml`, `runtime/Cargo.toml`. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:28`

- Aether source deep-read: `aether/src/{lib,app,serve,handler,config,transport,body_pump,request_body,scheduling,extensions,extract}.rs`; `http/src/{lib,parser,response,limits,header,method,multipart,url}.rs`; `router/src/{lib,trie,params,node}.rs`; `core/src/{lib,error,diagnostic,arena,bitset,ccb}.rs`; `runtime/src/{lib,worker}.rs`; `middleware/src/{lib,cors}.rs`. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:29`

- Reference repos confirmed present: axum/axum-core/actix-web/actix-http registry; ntex/xitca/rocket/drogon/cinatra/oatpp/uwebsockets/facil-io/facil-io-0.7x/facil-cstl in `C:\tmp`. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:30`

### Confirmed findings (initial) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:32`

- PERF-001 handler clone in dispatch. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:33`

- PERF-002 request-id alloc/copy per request. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:34`

- PERF-003 request-id dedupe blocked by mutable contract (test evidence). - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:35`

- PERF-004 router params clone on match. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:36`

- HTTP-001 Allow header unconditional push/possible duplication. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:37`

- ARCH-001 large app/serve files. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:38`

- ARCH-002 runtime crate legacy prototype. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:39`

- SEC-001 positive: parser/limits smuggling/budget posture (structural evidence). - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:40`

- HTTP-002 positive: streamed one-slot lane + repricing. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:41`

- MEM-001 extension pricing best-effort by design. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:42`

- CONC-001 scheduler integration present, real-path gain unproven. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:43`

- ROUTER-001 uncompressed segment trie by design. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:44`

- DX-001 handler/extractor arity limited (manual impls). - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:45`

### Additional evidence notes (this pass) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:47`

- `http/header.rs`: `SmallVec<[HeaderView;16]>` keeps common headers inline (good for alloc reduction). - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:48`

- `http/method.rs`: bitmask method representation supports O(1) method checks. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:49`

- `http/multipart.rs`: borrowed parsing, explicit limits (`MAX_PARTS`, header size/count), binary-safe delimiter scan. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:50`

- `core/arena.rs`: request-scoped bump arena exists but default path does not use it (per `aether/lib.rs`); reset requires `&mut` for safety. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:51`

- `core/ccb.rs`: compact connection control block exists but production integration needs verification. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:52`

- `middleware/cors.rs`: deny-by-default allow-list, Vary handling, credentials/wildcard rule enforced. - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:53`

### Pending Aether files (not deep-read) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:55`

- (http2/tls read partially; need full read) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:56`

- `http/src/static_files.rs` + `http/tests/parser_property.rs` - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:57`

- (compression read partially; need full read) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:58`

- `scheduler/src/*` + scheduler tests/examples - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:59`

- `security/src/*` + test - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:60`

- `websocket/src/*` - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:61`

- `validation/src/*`, `dependency/src/*`, `openapi/src/*` - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:62`

- `benchmarks/*`, `examples/*`, `tests/*`, `fuzz/*`, `tools/*`, `docs/*` - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:63`

### Last updated - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:65`

- 2026-12-19 (continued baseline pass) - `framework/docs/engineering-research/RESEARCH_PROGRESS.md:66`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Mission constraints (active) | 3 | 3 |
| Checkpoint | 8 | 3 |
| Phase status | 13 | 0 |
| Inspected (this session) | 26 | 4 |
| Confirmed findings (initial) | 32 | 13 |
| Additional evidence notes (this pass) | 47 | 6 |
| Pending Aether files (not deep-read) | 55 | 8 |
| Last updated | 65 | 1 |

per-file cap: 577 quoted decision lines

