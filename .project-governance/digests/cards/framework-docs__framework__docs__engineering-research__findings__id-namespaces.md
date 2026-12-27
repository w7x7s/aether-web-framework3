# Finding ID namespaces

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/findings/id-namespaces.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.4 KiB, 46 line(s), sha256 `922cb09b85f6`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Two independent research registers were produced for this project (this session's and hamza's). Both used the same `<AREA>-<NNN>` shape, so some IDs mean different things in each. This file is the mapping; it changes no finding. - `framework/docs/engineering-research/findings/id-namespaces.md:3`

## Headings

- # Finding ID namespaces
- ## Rule
- ## Collisions (same ID, different meaning)
- ## Agreeing IDs
- ## Current status of the shared IDs

## Decision coverage (verbatim)

### Finding ID namespaces - `framework/docs/engineering-research/findings/id-namespaces.md:1`

Two independent research registers were produced for this project (this session's and
hamza's). Both used the same `<AREA>-<NNN>` shape, so some IDs mean different things in
each. This file is the mapping; it changes no finding. - `framework/docs/engineering-research/findings/id-namespaces.md:3`

### Rule - `framework/docs/engineering-research/findings/id-namespaces.md:7`

When citing a finding from a `hamza-*.md` document outside that document, write it as
`H-<ID>` (for example `H-CONC-002`). IDs in this session's register
(`findings/findings-register.md`) keep the bare form. - `framework/docs/engineering-research/findings/id-namespaces.md:9`

### Agreeing IDs - `framework/docs/engineering-research/findings/id-namespaces.md:30`

`ARCH-001`, `ARCH-002`, `PERF-001`..`PERF-004`, `HTTP-001`, `HTTP-002`,
`ROUTER-001`, `SEC-001` mean the same thing in both registers (`ROUTER-002` is
hamza's alias for `PERF-004`). - `framework/docs/engineering-research/findings/id-namespaces.md:32`

### Current status of the shared IDs - `framework/docs/engineering-research/findings/id-namespaces.md:36`

| ID | Status now | - `framework/docs/engineering-research/findings/id-namespaces.md:38`

|---|---| - `framework/docs/engineering-research/findings/id-namespaces.md:39`

| PERF-001 | FIXED (handler clone removed) | - `framework/docs/engineering-research/findings/id-namespaces.md:40`

| HTTP-001 | FIXED (`Allow` set-if-absent) | - `framework/docs/engineering-research/findings/id-namespaces.md:41`

| PERF-004 | FIXED (router hands its buffer over) | - `framework/docs/engineering-research/findings/id-namespaces.md:42`

| DX-001 (arity) | FIXED (5..16 via macro) | - `framework/docs/engineering-research/findings/id-namespaces.md:43`

| H-NET-001 | REJECTED (the premise is wrong: `peek().await` is already readiness-based) | - `framework/docs/engineering-research/findings/id-namespaces.md:44`

| H-CONC-003 | REJECTED for now (Tokio work-stealing makes thread-local worker state unsafe) | - `framework/docs/engineering-research/findings/id-namespaces.md:45`

| H-CONC-002 | MEASURED, deferred (lock serializes, but sharding needs an engine redesign) | - `framework/docs/engineering-research/findings/id-namespaces.md:46`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Finding ID namespaces | 1 | 3 |
| Rule | 7 | 3 |
| Collisions (same ID, different meaning) | 13 | 0 |
| Agreeing IDs | 30 | 3 |
| Current status of the shared IDs | 36 | 9 |

per-file cap: 577 quoted decision lines

