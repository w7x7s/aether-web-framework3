# Aether WebSocket (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/websocket.md`
- role: framework-docs / kind: markdown / status: live
- size: 0.5 KiB, 13 line(s), sha256 `647f594efb41`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Feature-gated `websocket` crate (`aether-websocket`) and `aether/src` integration. - `framework/docs/engineering-research/aether/websocket.md:4`

## Headings

- # Aether WebSocket (Baseline)
- ## Integration (VERIFIED by source/docs)
- ## Crate files
- ## Status

## Decision coverage (verbatim)

### Integration (VERIFIED by source/docs) - `framework/docs/engineering-research/aether/websocket.md:3`

- Feature-gated `websocket` crate (`aether-websocket`) and `aether/src` integration. - `framework/docs/engineering-research/aether/websocket.md:4`

- WS upgrade is HTTP/1-only mechanism; HTTP/2 WS route answers 400. - `framework/docs/engineering-research/aether/websocket.md:5`

- `serve.rs` tracks WS handlers/middleware/subprotocols. - `framework/docs/engineering-research/aether/websocket.md:6`

- Shutdown grace (`WS_SHUTDOWN_GRACE`) exists in `app.rs`. - `framework/docs/engineering-research/aether/websocket.md:7`

### Crate files - `framework/docs/engineering-research/aether/websocket.md:9`

- `framework/websocket/src/lib.rs`, `handshake.rs`, `connection.rs`. - `framework/docs/engineering-research/aether/websocket.md:10`

### Status - `framework/docs/engineering-research/aether/websocket.md:12`

- Needs deep per-file read for frame/masking/fragmentation/close/limits behavior and memory/perf profile. - `framework/docs/engineering-research/aether/websocket.md:13`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether WebSocket (Baseline) | 1 | 0 |
| Integration (VERIFIED by source/docs) | 3 | 4 |
| Crate files | 9 | 1 |
| Status | 12 | 1 |

per-file cap: 577 quoted decision lines

