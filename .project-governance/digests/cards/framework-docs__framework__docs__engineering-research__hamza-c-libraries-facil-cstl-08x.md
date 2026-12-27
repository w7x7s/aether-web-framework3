# hamza-c-libraries-facil-cstl-08x — facil.io CSTL 0.8.x (C)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.1 KiB, 75 line(s), sha256 `233cefed792b`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source partially inspected — lib/fio.c, lib/fio.h, fio-stl/) **Source:** `C:\tmp\facil-cstl-src\` (lib/fio.c, lib/fio.h, fio-stl/, benchmarks/, examples/, extras/) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:3`

## Headings

- # hamza-c-libraries-facil-cstl-08x — facil.io CSTL 0.8.x (C)
- ## 1. Architecture philosophy
- ## 2. Key patterns
- ### Single-header + single-compilation-unit (`lib/fio.h`, `lib/fio.c`)
- ### fio-stl (`fio-stl/`)
- ### Version validation (`fio.h`)
- ## 3. Differences from 0.7.x
- ## 4. Comparison with Aether
- ## 5. Lessons for Aether
- ## 6. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-c-libraries-facil-cstl-08x — facil.io CSTL 0.8.x (C) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — lib/fio.c, lib/fio.h, fio-stl/)
**Source:** `C:\tmp\facil-cstl-src\` (lib/fio.c, lib/fio.h, fio-stl/, benchmarks/, examples/, extras/) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:8`

facil.io CSTL (C Standard Template Library) 0.8.x is a separate C library — a collection of headers and a single compilation unit (`fio.c`/`fio.h` with `FIO_EVERYTHING`). Provides data structures, networking, and utilities as a C STL. - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:10`

### Single-header + single-compilation-unit (`lib/fio.h`, `lib/fio.c`) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:14`

- `FIO_EVERYTHING` — include all functionality - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:20`

- `FIO_EXTERN` — controls extern vs static linkage (99 = "non single-use") - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:21`

- Compiled as a static library - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:22`

### fio-stl (`fio-stl/`) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:24`

- C STL headers — data structures, algorithms, networking primitives - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:25`

- `fio-stl.h` — unified API - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:26`

- `fio-stl.md`, `fio-stl.unified-API.md` — documentation - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:27`

### Version validation (`fio.h`) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:29`

- Compile-time/runtime version validation - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:37`

- `FIO_VERSION_MAJOR`, `FIO_VERSION_MINOR`, `FIO_VERSION_STRING` macros - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:38`

### 5. Lessons for Aether - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:60`

- **Adopt**: Version validation — Aether could add runtime version compatibility checks between crates - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:62`

- **Adopt**: Single-compilation-unit option — Aether's crate separation is idiomatic Rust; a "everything" feature flag could simplify embedding - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:63`

- **Combine**: CSTL's macro-based generic data structures with Rust's monomorphization — Rust already does this better via generics - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:64`

### 6. Open questions - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:66`

- CSTL networking primitives (event loop, socket handling) not deeply inspected - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:68`

- CSTL data structure performance characteristics not measured - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:69`

- No HTTP server in CSTL (it's a C STL, not a web framework) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:70`

### Related findings - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:72`

- facil.io-07x: separate implementation, different architecture - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:74`

- Memory management comparison (manual C vs Rust ownership) - `framework/docs/engineering-research/hamza-c-libraries-facil-cstl-08x.md:75`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-c-libraries-facil-cstl-08x — facil.io CSTL 0.8.x (C) | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key patterns | 12 | 0 |
| Single-header + single-compilation-unit (`lib/fio.h`, `lib/fio.c`) | 14 | 3 |
| fio-stl (`fio-stl/`) | 24 | 3 |
| Version validation (`fio.h`) | 29 | 2 |
| 3. Differences from 0.7.x | 40 | 0 |
| 4. Comparison with Aether | 50 | 0 |
| 5. Lessons for Aether | 60 | 3 |
| 6. Open questions | 66 | 3 |
| Related findings | 72 | 2 |

per-file cap: 577 quoted decision lines

