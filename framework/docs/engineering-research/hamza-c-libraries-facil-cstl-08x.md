# hamza-c-libraries-facil-cstl-08x — facil.io CSTL 0.8.x (C)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — lib/fio.c, lib/fio.h, fio-stl/)
**Source:** `C:\tmp\facil-cstl-src\` (lib/fio.c, lib/fio.h, fio-stl/, benchmarks/, examples/, extras/)

## 1. Architecture philosophy

facil.io CSTL (C Standard Template Library) 0.8.x is a separate C library — a collection of headers and a single compilation unit (`fio.c`/`fio.h` with `FIO_EVERYTHING`). Provides data structures, networking, and utilities as a C STL.

## 2. Key patterns

### Single-header + single-compilation-unit (`lib/fio.h`, `lib/fio.c`)
```c
#define FIO_EVERYTHING
#define FIO_EXTERN 99
#include "fio-stl/include.h"
```
- `FIO_EVERYTHING` — include all functionality
- `FIO_EXTERN` — controls extern vs static linkage (99 = "non single-use")
- Compiled as a static library

### fio-stl (`fio-stl/`)
- C STL headers — data structures, algorithms, networking primitives
- `fio-stl.h` — unified API
- `fio-stl.md`, `fio-stl.unified-API.md` — documentation

### Version validation (`fio.h`)
```c
FIO_SFUNC void fio_version_validate(void) {
    FIO_ASSERT(fio_version_major() == FIO_VERSION_MAJOR &&
                   FIO_VERSION_MINOR >= fio_version_minor(),
               "facil.io C STL library version mismatch!");
}
```
- Compile-time/runtime version validation
- `FIO_VERSION_MAJOR`, `FIO_VERSION_MINOR`, `FIO_VERSION_STRING` macros

## 3. Differences from 0.7.x

| Aspect | facil.io 0.7.x | CSTL 0.8.x |
|---|---|---|
| Structure | `lib/facil/{fio.c, http/, fiobj/, ...}` | `lib/{fio.c, fio.h}` + `fio-stl/` |
| Packaging | Multiple subdirectories | Single `fio.c`/`fio.h` compilation unit |
| HTTP | Built-in (`lib/facil/http/`) | Not in CSTL (C STL is data structures + networking primitives) |
| Objects | `fiobj` reference-counted | `fio-stl` data structures |
| Versioning | Not seen in inspected files | `fio_version_validate()` with semantic versioning |

## 4. Comparison with Aether

| Aspect | CSTL 0.8.x | Aether |
|---|---|---|
| Language | C | Rust |
| Data structures | `fio-stl` (C templates via macros) | `Vec`, `HashMap`, `SmallVec`, `Bytes` |
| Networking | C socket primitives | Tokio + own transport |
| Versioning | Semantic version validation | Cargo semver |
| Memory | Manual | Ownership-based |

## 5. Lessons for Aether

- **Adopt**: Version validation — Aether could add runtime version compatibility checks between crates
- **Adopt**: Single-compilation-unit option — Aether's crate separation is idiomatic Rust; a "everything" feature flag could simplify embedding
- **Combine**: CSTL's macro-based generic data structures with Rust's monomorphization — Rust already does this better via generics

## 6. Open questions

- CSTL networking primitives (event loop, socket handling) not deeply inspected
- CSTL data structure performance characteristics not measured
- No HTTP server in CSTL (it's a C STL, not a web framework)

## Related findings

- facil.io-07x: separate implementation, different architecture
- Memory management comparison (manual C vs Rust ownership)
