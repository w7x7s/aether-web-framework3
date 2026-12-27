# Sources inspected

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/rust-frameworks/xitca-web.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.3 KiB, 33 line(s), sha256 `a00345fe6abc`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Xitca-web / xitca-http / xitca-router (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:1`

## Headings

- ## Sources inspected
- ## Architecture (VERIFIED)
- ## Comparison vs Aether
- ## Takeaways
- ## Deeper source pass (dispatcher/body)
- ### Xitca H1 dispatcher (VERIFIED)
- ### Comparison vs Aether

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:1`

﻿# Xitca-web / xitca-http / xitca-router (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:1`

### Sources inspected - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:3`

- `C:\tmp\xitca-src\http\src\service.rs` - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:4`

- `C:\tmp\xitca-src\router\src\router.rs` - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:5`

- (deeper modules pending: router tree impl, http h1/h2 dispatcher, web handler extraction) - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:6`

### Architecture (VERIFIED) - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:8`

- `xitca-http::HttpService` is generic over protocol/IO/service/tls acceptor with compile-time buffer/header const limits (`service.rs`). Uses service trait composition and explicit date/timer/config fields. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:9`

- `xitca-router::Router` uses a tree (`Node`) with insert/at/remove/merge and mutable visitor (`router.rs`); returns `Match { value, params }`. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:10`

### Comparison vs Aether - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:12`

- Similar: explicit protocol/service composition and performance-oriented low-level control. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:13`

- Aether difference: Aether router is a custom segment trie specialized to HTTP method bitmasks and allow-header behavior (`framework/router/src/trie.rs`); Xitca router is generic value router. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:14`

- Potential adaptation: Xitca's const-generic config style is conceptually similar to Aether `AetherConfig<const MAX_HEADERS...>`. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:15`

### Takeaways - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:17`

- ADAPT: keep borrowing lessons from generic service composition boundaries (for testability), but not at cost of Aether's simpler runtime path. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:18`

- NEEDS DEEPER STUDY: xitca-http dispatcher/h1/h2 body handling, allocation patterns, error model. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:19`

### Xitca H1 dispatcher (VERIFIED) - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:24`

- Source: `C:\tmp\xitca-src\http\src\h1\dispatcher.rs`. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:25`

- `Dispatcher::run` drives read/decode service call/encode/write loop with explicit timer (`KeepAlive`), read/write buffers (`BytesMut`), and shutdown handling. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:26`

- Decodes head, constructs request body (`RequestBody` or default), calls service, encodes head, then polls body frames (`Frame::Data`/`Trailers`) while interleaving writes when buffer threshold exceeded. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:27`

- Uses `SelectOutput` to multiplex body frame readiness vs writable buffer pressure; maps body/service/io errors into dispatcher error type. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:28`

### Comparison vs Aether - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:30`

- Similar goal: explicit H1 state driving and bounded buffers/timeouts. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:31`

- Difference: Xitca is generic over IO/service/body types and heavily type-composed; Aether is concrete and purpose-built for framework serve path. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:32`

- Takeaway: Xitca confirms value of explicit timer+buffer+frame loop; Aether already has this but can benefit from clearer lifecycle/state audit docs. - `framework/docs/engineering-research/rust-frameworks/xitca-web.md:33`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Sources inspected | 3 | 3 |
| Architecture (VERIFIED) | 8 | 2 |
| Comparison vs Aether | 12 | 3 |
| Takeaways | 17 | 2 |
| Deeper source pass (dispatcher/body) | 22 | 0 |
| Xitca H1 dispatcher (VERIFIED) | 24 | 4 |
| Comparison vs Aether | 30 | 3 |

per-file cap: 577 quoted decision lines

