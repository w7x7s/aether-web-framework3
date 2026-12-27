# facil.io (source study, no measurements)

## Sources inspected
- `C:\tmp\facil-io-0.7x-src\lib\facil\http\http.h` (0.7.x line)
- `C:\tmp\facil-cstl-src\fio-stl\004 sock.h` (C STL / 0.8.x-related source tree)
- `C:\tmp\facil-io-src` exists but HTTP header path differs from 0.7.x (`lib/http/http.h` not present at same location).

## Version boundary (VERIFIED)
- Treat as separate implementations/families:
  - facil.io 0.7.x (`facil-io-0.7x-src`) with `lib/facil/http/*` API style (`http_listen`, FIOBJ-based request object).
  - facil.io 0.8.x/CSTL line (`facil-cstl-src`, also `facil-io-src` repo layout differs) with FIOBJ/STL-style modules.

## 0.7.x HTTP notes (VERIFIED)
- Request/response object carries method/path/status/headers/cookies/params/body as FIOBJ fields.
- Compile-time limits/defaults exposed (`HTTP_DEFAULT_BODY_LIMIT`, header count/length, busy-unless-has-fds).

## C STL sock layer note (VERIFIED)
- `fio-stl/004 sock.h` provides portable socket helpers and explicit WinSock function-table abstraction.

## Takeaways
- ADAPT: explicit compile-time operational limits and simple C-observable invariants as design reference.
- REJECT: conflating 0.7.x and 0.8.x behavior/APIs.
- NEEDS DEEPER STUDY: 0.8.x HTTP server path, parser/event loop integration, memory ownership model.


## Deeper source pass (facil.io 0.7.x parser)

### http1_parser (VERIFIED)
- Source: `C:\tmp\facil-io-0.7x-src\lib\facil\http\parsers\http1_parser.h`.
- Callback-based parser skeleton: caller implements hooks (`on_request/on_response/on_method/on_path/on_query/on_header/on_body_chunk/on_error`).
- Parser state tracks `content_length` (negative values indicate chunked state), `read`, `next` pointer and internal flags.
- Compile-time options: `HTTP_HEADERS_LOWERCASE` (default 1), `HTTP_ADD_CONTENT_LENGTH_HEADER_IF_MISSING`, parser EOL/NUL conversion toggles.
- Design pushes validation/semantics to callbacks; parser focuses on byte scanning and state transitions.

### Comparison vs Aether
- Aether parser (`http/src/parser.rs`) is self-contained and enforces semantic/safety rules directly (limits, smuggling checks, RFC forms) returning typed structures.
- facil 0.7.x parser is minimal skeleton + callbacks (more embedding-friendly, more responsibility on integrator).
- Takeaway: Aether's stricter integrated parser is safer for framework default; facil style is useful reference for minimal C embedding only.
