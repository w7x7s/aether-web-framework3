# capture at 2026-10-19 03:25:45 local, idle machine, both Release

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/perf-baseline/wire-diff-2026-10-19-session5.txt`
- role: framework-docs / kind: text / status: dated
- size: 3.4 KiB, 47 line(s), sha256 `19664034c724`
- modified: 2026-10-19

## Gist (first paragraph, verbatim)

- -- Aether (: 3101) total=162B head=149B body=13B recv_chunks=[162] close_on_idle=False raw repr: b'HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nX-Request-ID: req_000000000001\r\nDate: Mon, 19 Oct 2026 00:25:45 GMT\r\nContent-Length: 13\r\n\r\nHello, World!' - `framework/docs/perf-baseline/wire-diff-2026-10-19-session5.txt:5`

## Headings

- # capture at 2026-10-19 03:25:45 local, idle machine, both Release
- # consistency issues: none beyond listed header/value diffs

## Decision coverage (verbatim)

### capture at 2026-10-19 03:25:45 local, idle machine, both Release - `framework/docs/perf-baseline/wire-diff-2026-10-19-session5.txt:1`

-- body equal: True
-- status line: A=b'HTTP/1.1 404 Not Found\r\nX-Request-ID: req_000000000003\r\nDate: Mon, 19 Oct 2026 00:25:49 GMT\r\nContent-Length: 0\r\n\r\n' Actix=b'HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\ndate: Mon, 19 Oct 2026 00:25:49 GMT\r\n\r\n'
-- header NAMES A:     ['content-length', 'date', 'x-request-id']
-- header NAMES Actix: ['content-length', 'date']
-- name-set diff A-only=['x-request-id'] Actix-only=[] - `framework/docs/perf-baseline/wire-diff-2026-10-19-session5.txt:41`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| capture at 2026-10-19 03:25:45 local, idle machine, both Release | 1 | 5 |
| consistency issues: none beyond listed header/value diffs | 47 | 0 |

per-file cap: 577 quoted decision lines

