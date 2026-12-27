# Cross-Language Evaluation - byte scanning (measured)

Date: 2026-12-19
Status: indicative microbenchmark, one host, one run. Not a framework benchmark.

## Question

The strongest remaining case for a C/C++ kernel was ASCII/header byte scanning
(`validation/src/simd.rs` is a word scan, and the research notes list native SIMD as
the main Rust+C candidate). Before adding FFI, measure the ceiling: how much can a
native SIMD kernel actually win, and at which sizes?

## Method

A standalone Rust program (rustc -O, no LTO) compared four operations over
all-ASCII buffers of 16 B to 64 KiB:

1. `naive` - byte-by-byte `iter().all(|b| b < 128)`.
2. `word` - 8 bytes per 64-bit mask (the approach in `validation/src/simd.rs`).
3. `sse2` - 16 bytes per `_mm_loadu_si128` + `_mm_movemask_epi8` (the instruction
   mix a C compiler would emit for this loop on x86_64).
4. `call` - an `#[inline(never)]` Rust function reading only `len`, as a lower bound
   for the cost of a non-inlined call (an `extern "C"` call cannot be cheaper).

Iterations were sized to move about 100 MB per cell after warmup.

## Results (ns per call)

| buffer | naive | word | sse2 | call |
|---:|---:|---:|---:|---:|
| 16 B | 8.39 | 1.67 | 1.73 | 0.76 |
| 64 B | 28.47 | 3.74 | 3.18 | 0.81 |
| 256 B | 118.56 | 10.03 | 9.75 | 1.17 |
| 1 KiB | 444.20 | 68.37 | 36.25 | 0.73 |
| 8 KiB | 3491.05 | 364.87 | 206.21 | 0.75 |
| 64 KiB | 27545.75 | 2555.84 | 2161.25 | 0.74 |

## Interpretation

- At HTTP field/token sizes (16-256 B) SSE2 and the existing word scan are within
  noise of each other (best case 0.56 ns at 64 B), while a single non-inlined call
  already costs ~0.8 ns. A C function behind FFI would pay that call cost and gain
  nothing measurable at these sizes - a net loss.
- The SIMD advantage becomes real only around 1 KiB and grows with size
  (32 ns at 1 KiB, 158 ns at 8 KiB). Nothing in Aether's hot path scans attacker
  input at those lengths with this kernel: the HTTP parser is `httparse` (Rust),
  and header values are stored, not scanned, in bulk.
- Comparing languages here would also compare implementations, but the measurement
  answers the decision question directly: the achievable kernel gain at the sizes
  Aether actually scans is smaller than the cheapest possible FFI call.

## Decision

REJECT Rust+C/Rust+C++ for byte scanning. No measured headroom at the sizes that
matter, and FFI overhead exceeds any gain. Revisit only if a future workload scans
multi-KiB buffers per request and a Rust SIMD attempt (`core::arch`) has first been
measured to leave a gap.

## Reproducibility notes

- Host: the owner's Windows x64 machine; rustc -O; single run, no pinning.
- The program is a standalone file (no Aether dependency) and the functions are the
  ones described above; re-run on a quiet host before treating small deltas at
  16-256 B as meaningful.
- This is not a claim about Aether's throughput: no server or parser benchmark was
  run.
