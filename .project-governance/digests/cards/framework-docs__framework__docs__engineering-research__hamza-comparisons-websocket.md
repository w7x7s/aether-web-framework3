# hamza-comparisons-websocket — WebSocket Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-websocket.md`
- role: framework-docs / kind: markdown / status: dated
- size: 2.1 KiB, 44 line(s), sha256 `80a04f21deb2`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / VERIFIED (source inspection) **Sources:** hamza-aether-websocket.md, hamza-cpp-frameworks-uwebsockets.md - `framework/docs/engineering-research/hamza-comparisons-websocket.md:3`

## Headings

- # hamza-comparisons-websocket — WebSocket Comparison
- ## 1. WebSocket support
- ## 2. Upgrade flow
- ## 3. WebSocket memory
- ## Related findings

## Decision coverage (verbatim)

### hamza-comparisons-websocket — WebSocket Comparison - `framework/docs/engineering-research/hamza-comparisons-websocket.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-websocket.md, hamza-cpp-frameworks-uwebsockets.md - `framework/docs/engineering-research/hamza-comparisons-websocket.md:3`

### 2. Upgrade flow - `framework/docs/engineering-research/hamza-comparisons-websocket.md:19`

1. Router matches WebSocket route (`ws_handlers`) - `framework/docs/engineering-research/hamza-comparisons-websocket.md:22`

2. Non-GET → 405; `!allows_upgrade` (h2) → 400 - `framework/docs/engineering-research/hamza-comparisons-websocket.md:23`

3. Route middleware runs via `wrap_with_middleware()` with 101 sentinel terminal - `framework/docs/engineering-research/hamza-comparisons-websocket.md:24`

4. `Arc<Mutex<Option<RequestContext>>>` captures context from terminal - `framework/docs/engineering-research/hamza-comparisons-websocket.md:25`

5. `validate_handshake()` checks upgrade/connection/version/key headers - `framework/docs/engineering-research/hamza-comparisons-websocket.md:26`

6. `select_subprotocol()` matches offered/declared subprotocols - `framework/docs/engineering-research/hamza-comparisons-websocket.md:27`

7. Returns `ServeOutcome::WebSocketUpgrade` with `ws_memory` for re-pricing - `framework/docs/engineering-research/hamza-comparisons-websocket.md:28`

**Aether weakness:** The `Arc<Mutex<Option<RequestContext>>>` sentinel is an indirection for a simple state transfer. uWebSockets handles upgrades directly in the event loop without such indirection. - `framework/docs/engineering-research/hamza-comparisons-websocket.md:30`

### 3. WebSocket memory - `framework/docs/engineering-research/hamza-comparisons-websocket.md:32`

**Aether strength:** `ws_memory` is charged to connection registration before writing 101 — budget-aware upgrades. - `framework/docs/engineering-research/hamza-comparisons-websocket.md:39`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-websocket.md:41`

- WS-001: WebSocket upgrade sentinel indirection - `framework/docs/engineering-research/hamza-comparisons-websocket.md:43`

- MEM: prepared messages vs separate buffers - `framework/docs/engineering-research/hamza-comparisons-websocket.md:44`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-websocket — WebSocket Comparison | 1 | 4 |
| 1. WebSocket support | 8 | 0 |
| 2. Upgrade flow | 19 | 8 |
| 3. WebSocket memory | 32 | 1 |
| Related findings | 41 | 2 |

per-file cap: 577 quoted decision lines

