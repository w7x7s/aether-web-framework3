# Engineering Implementation Log

This directory records what was actually implemented, validated, and left open.
It is deliberately separate from `framework/docs/engineering-research/`, which holds
the source-driven study and its evidence labels.

Every entry states:

- the research finding it came from,
- the files changed,
- the tests that were run and their result,
- what was **not** verified (for example, no performance measurement),
- risks and the next safe step.

No performance claim appears here without a reproducible measurement attached
to it. "Fewer clones" is a code fact; "faster" is not claimed until measured.

## Index

- [PROGRESS.md](PROGRESS.md) - implemented changes, validation, open items.
- [CROSS-LANGUAGE-EVALUATION.md](CROSS-LANGUAGE-EVALUATION.md) - measured byte-scan comparison; C/C++ rejected on evidence.
- [DESIGN-ws-permessage-deflate.md](DESIGN-ws-permessage-deflate.md) - RFC 7692 design, bounded inflation, uWS-inspired.
- [BENCHMARKS.md](BENCHMARKS.md) - Criterion baseline recorded 2026-12-19 (no cross-framework run).
- [FN-PROFILE.md](FN-PROFILE.md) - per-function timing: what is instrumented, overhead, how to run.

