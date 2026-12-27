# facil.io (source study, no measurements)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/c-libraries/facil-io.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.4 KiB, 38 line(s), sha256 `e17c74302e4f`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `C:\tmp\facil-io-0.7x-src\lib\facil\http\http.h` (0.7.x line) - `framework/docs/engineering-research/c-libraries/facil-io.md:4`

## Headings

- # facil.io (source study, no measurements)
- ## Sources inspected
- ## Version boundary (VERIFIED)
- ## 0.7.x HTTP notes (VERIFIED)
- ## C STL sock layer note (VERIFIED)
- ## Takeaways
- ## Deeper source pass (facil.io 0.7.x parser)
- ### http1_parser (VERIFIED)
- ### Comparison vs Aether

## Decision coverage (verbatim)

### Sources inspected - `framework/docs/engineering-research/c-libraries/facil-io.md:3`

- `C:\tmp\facil-io-0.7x-src\lib\facil\http\http.h` (0.7.x line) - `framework/docs/engineering-research/c-libraries/facil-io.md:4`

- `C:\tmp\facil-cstl-src\fio-stl\004 sock.h` (C STL / 0.8.x-related source tree) - `framework/docs/engineering-research/c-libraries/facil-io.md:5`

- `C:\tmp\facil-io-src` exists but HTTP header path differs from 0.7.x (`lib/http/http.h` not present at same location). - `framework/docs/engineering-research/c-libraries/facil-io.md:6`

### Version boundary (VERIFIED) - `framework/docs/engineering-research/c-libraries/facil-io.md:8`

- Treat as separate implementations/families: - `framework/docs/engineering-research/c-libraries/facil-io.md:9`

  - facil.io 0.7.x (`facil-io-0.7x-src`) with `lib/facil/http/*` API style (`http_listen`, FIOBJ-based request object). - `framework/docs/engineering-research/c-libraries/facil-io.md:10`

  - facil.io 0.8.x/CSTL line (`facil-cstl-src`, also `facil-io-src` repo layout differs) with FIOBJ/STL-style modules. - `framework/docs/engineering-research/c-libraries/facil-io.md:11`

### 0.7.x HTTP notes (VERIFIED) - `framework/docs/engineering-research/c-libraries/facil-io.md:13`

- Request/response object carries method/path/status/headers/cookies/params/body as FIOBJ fields. - `framework/docs/engineering-research/c-libraries/facil-io.md:14`

- Compile-time limits/defaults exposed (`HTTP_DEFAULT_BODY_LIMIT`, header count/length, busy-unless-has-fds). - `framework/docs/engineering-research/c-libraries/facil-io.md:15`

### C STL sock layer note (VERIFIED) - `framework/docs/engineering-research/c-libraries/facil-io.md:17`

- `fio-stl/004 sock.h` provides portable socket helpers and explicit WinSock function-table abstraction. - `framework/docs/engineering-research/c-libraries/facil-io.md:18`

### Takeaways - `framework/docs/engineering-research/c-libraries/facil-io.md:20`

- ADAPT: explicit compile-time operational limits and simple C-observable invariants as design reference. - `framework/docs/engineering-research/c-libraries/facil-io.md:21`

- REJECT: conflating 0.7.x and 0.8.x behavior/APIs. - `framework/docs/engineering-research/c-libraries/facil-io.md:22`

- NEEDS DEEPER STUDY: 0.8.x HTTP server path, parser/event loop integration, memory ownership model. - `framework/docs/engineering-research/c-libraries/facil-io.md:23`

### http1_parser (VERIFIED) - `framework/docs/engineering-research/c-libraries/facil-io.md:28`

- Source: `C:\tmp\facil-io-0.7x-src\lib\facil\http\parsers\http1_parser.h`. - `framework/docs/engineering-research/c-libraries/facil-io.md:29`

- Callback-based parser skeleton: caller implements hooks (`on_request/on_response/on_method/on_path/on_query/on_header/on_body_chunk/on_error`). - `framework/docs/engineering-research/c-libraries/facil-io.md:30`

- Parser state tracks `content_length` (negative values indicate chunked state), `read`, `next` pointer and internal flags. - `framework/docs/engineering-research/c-libraries/facil-io.md:31`

- Compile-time options: `HTTP_HEADERS_LOWERCASE` (default 1), `HTTP_ADD_CONTENT_LENGTH_HEADER_IF_MISSING`, parser EOL/NUL conversion toggles. - `framework/docs/engineering-research/c-libraries/facil-io.md:32`

- Design pushes validation/semantics to callbacks; parser focuses on byte scanning and state transitions. - `framework/docs/engineering-research/c-libraries/facil-io.md:33`

### Comparison vs Aether - `framework/docs/engineering-research/c-libraries/facil-io.md:35`

- Aether parser (`http/src/parser.rs`) is self-contained and enforces semantic/safety rules directly (limits, smuggling checks, RFC forms) returning typed structures. - `framework/docs/engineering-research/c-libraries/facil-io.md:36`

- facil 0.7.x parser is minimal skeleton + callbacks (more embedding-friendly, more responsibility on integrator). - `framework/docs/engineering-research/c-libraries/facil-io.md:37`

- Takeaway: Aether's stricter integrated parser is safer for framework default; facil style is useful reference for minimal C embedding only. - `framework/docs/engineering-research/c-libraries/facil-io.md:38`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| facil.io (source study, no measurements) | 1 | 0 |
| Sources inspected | 3 | 3 |
| Version boundary (VERIFIED) | 8 | 3 |
| 0.7.x HTTP notes (VERIFIED) | 13 | 2 |
| C STL sock layer note (VERIFIED) | 17 | 1 |
| Takeaways | 20 | 3 |
| Deeper source pass (facil.io 0.7.x parser) | 26 | 0 |
| http1_parser (VERIFIED) | 28 | 5 |
| Comparison vs Aether | 35 | 3 |

per-file cap: 577 quoted decision lines

