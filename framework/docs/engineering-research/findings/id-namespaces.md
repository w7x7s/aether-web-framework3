# Finding ID namespaces

Two independent research registers were produced for this project (this session's and
hamza's). Both used the same `<AREA>-<NNN>` shape, so some IDs mean different things in
each. This file is the mapping; it changes no finding.

## Rule

When citing a finding from a `hamza-*.md` document outside that document, write it as
`H-<ID>` (for example `H-CONC-002`). IDs in this session's register
(`findings/findings-register.md`) keep the bare form.

## Collisions (same ID, different meaning)

| ID | This register | hamza's register |
|---|---|---|
| CONC-002 | Positive: scheduler engine is protocol-independent and virtual-clock friendly | `Mutex<SchedulerEngine>` is one lock for all admission |
| CONC-003 | Positive: deterministic policy-comparison simulator | No worker-local state sharding |
| CONC-004 | - | Handler inline on the connection task blocks keep-alive |
| DX-002 | Positive: in-process TCP test client | No derive macro for custom extractors |
| DX-003 | Positive: deterministic, conservative OpenAPI generation | Middleware is type-erased (`Arc<dyn Fn>`) |
| WS-001 | Positive: strict handshake and frame parsing | WebSocket upgrade sentinel indirection |
| WS-002 | Positive: bounded timeouts and clean shutdown | `WsHandlerFn` returns `()` |
| WS-003 | - | WebSocket handlers stored separately from HTTP handlers |
| MEM-002 | Positive: static files stream in 64 KiB chunks | `ChunkedBodyDecoder` `Vec` doubling |
| MEM-003 | HTTP/2 body pricing is best-effort by ownership shape | `AppStateContainer` downcast overhead |
| NET-001 | - | `classify()` uses a 25 ms sleep between peeks |
| NET-002 | - | TLS shutdown deadline audit |

## Agreeing IDs

`ARCH-001`, `ARCH-002`, `PERF-001`..`PERF-004`, `HTTP-001`, `HTTP-002`,
`ROUTER-001`, `SEC-001` mean the same thing in both registers (`ROUTER-002` is
hamza's alias for `PERF-004`).

## Current status of the shared IDs

| ID | Status now |
|---|---|
| PERF-001 | FIXED (handler clone removed) |
| HTTP-001 | FIXED (`Allow` set-if-absent) |
| PERF-004 | FIXED (router hands its buffer over) |
| DX-001 (arity) | FIXED (5..16 via macro) |
| H-NET-001 | REJECTED (the premise is wrong: `peek().await` is already readiness-based) |
| H-CONC-003 | REJECTED for now (Tokio work-stealing makes thread-local worker state unsafe) |
| H-CONC-002 | MEASURED, deferred (lock serializes, but sharding needs an engine redesign) |
