# Index

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-implementation/README.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.1 KiB, 25 line(s), sha256 `bf3ae39f373e`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- This directory records what was actually implemented, validated, and left open. It is deliberately separate from `framework/docs/engineering-research/`, which holds the source-driven study and its evidence labels. - `framework/docs/engineering-implementation/README.md:3`

## Headings

- ## Index

## Key lines (verbatim)

- [decision] [CROSS-LANGUAGE-EVALUATION.md](CROSS-LANGUAGE-EVALUATION.md) - measured byte-scan comparison; C/C++ rejected on evidence. - `framework/docs/engineering-implementation/README.md:21`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-implementation/README.md:9`

- the research finding it came from, - `framework/docs/engineering-implementation/README.md:9`

- the files changed, - `framework/docs/engineering-implementation/README.md:10`

- the tests that were run and their result, - `framework/docs/engineering-implementation/README.md:11`

- what was **not** verified (for example, no performance measurement), - `framework/docs/engineering-implementation/README.md:12`

- risks and the next safe step. - `framework/docs/engineering-implementation/README.md:13`

No performance claim appears here without a reproducible measurement attached
to it. "Fewer clones" is a code fact; "faster" is not claimed until measured. - `framework/docs/engineering-implementation/README.md:15`

### Index - `framework/docs/engineering-implementation/README.md:18`

- [PROGRESS.md](PROGRESS.md) - implemented changes, validation, open items. - `framework/docs/engineering-implementation/README.md:20`

- [CROSS-LANGUAGE-EVALUATION.md](CROSS-LANGUAGE-EVALUATION.md) - measured byte-scan comparison; C/C++ rejected on evidence. - `framework/docs/engineering-implementation/README.md:21`

- [DESIGN-ws-permessage-deflate.md](DESIGN-ws-permessage-deflate.md) - RFC 7692 design, bounded inflation, uWS-inspired. - `framework/docs/engineering-implementation/README.md:22`

- [BENCHMARKS.md](BENCHMARKS.md) - Criterion baseline recorded 2026-12-19 (no cross-framework run). - `framework/docs/engineering-implementation/README.md:23`

- [FN-PROFILE.md](FN-PROFILE.md) - per-function timing: what is instrumented, overhead, how to run. - `framework/docs/engineering-implementation/README.md:24`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 9 | 7 |
| Index | 18 | 5 |

per-file cap: 577 quoted decision lines

