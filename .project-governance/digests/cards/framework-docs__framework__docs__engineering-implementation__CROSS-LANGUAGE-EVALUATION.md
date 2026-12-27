# Cross-Language Evaluation - byte scanning (measured)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.9 KiB, 66 line(s), sha256 `86f6300aff84`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19 Status: indicative microbenchmark, one host, one run. Not a framework benchmark. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:3`

## Headings

- # Cross-Language Evaluation - byte scanning (measured)
- ## Question
- ## Method
- ## Results (ns per call)
- ## Interpretation
- ## Decision
- ## Reproducibility notes

## Key lines (verbatim)

- [decision] `call` - an `#[inline(never)]` Rust function reading only `len`, as a lower bound for the cost of a non-inlined call (an `extern "C"` call cannot be cheaper). - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:22`

## Decision coverage (verbatim)

### Cross-Language Evaluation - byte scanning (measured) - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:1`

Date: 2026-12-19
Status: indicative microbenchmark, one host, one run. Not a framework benchmark. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:3`

### Question - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:6`

The strongest remaining case for a C/C++ kernel was ASCII/header byte scanning
(`validation/src/simd.rs` is a word scan, and the research notes list native SIMD as
the main Rust+C candidate). Before adding FFI, measure the ceiling: how much can a
native SIMD kernel actually win, and at which sizes? - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:8`

### Method - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:13`

1. `naive` - byte-by-byte `iter().all(|b| b < 128)`. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:18`

2. `word` - 8 bytes per 64-bit mask (the approach in `validation/src/simd.rs`). - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:19`

3. `sse2` - 16 bytes per `_mm_loadu_si128` + `_mm_movemask_epi8` (the instruction
   mix a C compiler would emit for this loop on x86_64). - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:20`

4. `call` - an `#[inline(never)]` Rust function reading only `len`, as a lower bound
   for the cost of a non-inlined call (an `extern "C"` call cannot be cheaper). - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:22`

Iterations were sized to move about 100 MB per cell after warmup. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:25`

### Interpretation - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:38`

- At HTTP field/token sizes (16-256 B) SSE2 and the existing word scan are within
  noise of each other (best case 0.56 ns at 64 B), while a single non-inlined call
  already costs ~0.8 ns. A C function behind FFI would pay that call cost and gain
  nothing measurable at these sizes - a net loss. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:40`

- The SIMD advantage becomes real only around 1 KiB and grows with size
  (32 ns at 1 KiB, 158 ns at 8 KiB). Nothing in Aether's hot path scans attacker
  input at those lengths with this kernel: the HTTP parser is `httparse` (Rust),
  and header values are stored, not scanned, in bulk. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:44`

- Comparing languages here would also compare implementations, but the measurement
  answers the decision question directly: the achievable kernel gain at the sizes
  Aether actually scans is smaller than the cheapest possible FFI call. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:48`

## Decision - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:52`

REJECT Rust+C/Rust+C++ for byte scanning. No measured headroom at the sizes that
matter, and FFI overhead exceeds any gain. Revisit only if a future workload scans
multi-KiB buffers per request and a Rust SIMD attempt (`core::arch`) has first been
measured to leave a gap. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:54`

### Reproducibility notes - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:59`

- Host: the owner's Windows x64 machine; rustc -O; single run, no pinning. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:61`

- The program is a standalone file (no Aether dependency) and the functions are the
  ones described above; re-run on a quiet host before treating small deltas at
  16-256 B as meaningful. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:62`

- This is not a claim about Aether's throughput: no server or parser benchmark was
  run. - `framework/docs/engineering-implementation/CROSS-LANGUAGE-EVALUATION.md:65`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Cross-Language Evaluation - byte scanning (measured) | 1 | 2 |
| Question | 6 | 4 |
| Method | 13 | 7 |
| Results (ns per call) | 27 | 0 |
| Interpretation | 38 | 11 |
| Decision | 52 | 4 |
| Reproducibility notes | 59 | 6 |

per-file cap: 577 quoted decision lines

