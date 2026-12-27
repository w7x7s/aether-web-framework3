# Scope

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/README.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.3 KiB, 50 line(s), sha256 `5bb90bd1524d`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- This directory is the persistent research knowledge base for the Aether strategic engineering study. - `framework/docs/engineering-research/README.md:3`

## Headings

- ## Scope
- ## Source repositories (local)
- ### Aether
- ### Rust references
- ### C/C++ references
- ## How to resume
- ## Evidence labels
- ## Rules

## Key lines (verbatim)

- [decision] Continue from the last verified checkpoint; do not repeat completed inspections unless new evidence requires it. - `framework/docs/engineering-research/README.md:38`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/README.md:1`

﻿# Aether Engineering Research - `framework/docs/engineering-research/README.md:1`

This directory is the persistent research knowledge base for the Aether strategic engineering study. - `framework/docs/engineering-research/README.md:3`

### Scope - `framework/docs/engineering-research/README.md:5`

- Mission: source-code-driven research, analysis, weakness identification, and evidence-based recommendations. - `framework/docs/engineering-research/README.md:6`

- Mode: **read-only research**. No implementation, no source edits outside this directory. - `framework/docs/engineering-research/README.md:7`

- Primary project: `C:\Users\hamza\Desktop\nwfm\aether-web-framework\` - `framework/docs/engineering-research/README.md:8`

- Aether source workspace: `framework/` - `framework/docs/engineering-research/README.md:9`

### Aether - `framework/docs/engineering-research/README.md:12`

- Root: `C:\Users\hamza\Desktop\nwfm\aether-web-framework\` - `framework/docs/engineering-research/README.md:13`

- Workspace: `framework/` (Cargo workspace, Rust 2024) - `framework/docs/engineering-research/README.md:14`

### Rust references - `framework/docs/engineering-research/README.md:16`

- Axum: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\` - `framework/docs/engineering-research/README.md:17`

- Axum Core: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-core-0.5.6\` - `framework/docs/engineering-research/README.md:18`

- Actix Web: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-web-4.17.0\` - `framework/docs/engineering-research/README.md:19`

- Actix HTTP: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-http-3.19.0\` - `framework/docs/engineering-research/README.md:20`

- ntex: `C:\tmp\ntex-src\` - `framework/docs/engineering-research/README.md:21`

- Xitca-web: `C:\tmp\xitca-src\` - `framework/docs/engineering-research/README.md:22`

- Rocket: `C:\tmp\rocket-src\` - `framework/docs/engineering-research/README.md:23`

### C/C++ references - `framework/docs/engineering-research/README.md:25`

- Drogon (C++): `C:\tmp\drogon-src\` - `framework/docs/engineering-research/README.md:26`

- Cinatra (C++): `C:\tmp\cinatra-src\` - `framework/docs/engineering-research/README.md:27`

- Oat++ (C++): `C:\tmp\oatpp-src\` - `framework/docs/engineering-research/README.md:28`

- uWebSockets (C++): `C:\tmp\uwebsockets-src\` - `framework/docs/engineering-research/README.md:29`

- facil.io repo wrapper/docs: `C:\tmp\facil-io-src\` (master branch; no 0.8 library code) - `framework/docs/engineering-research/README.md:30`

- facil.io 0.7.x source (C): `C:\tmp\facil-io-0.7x-src\` - `framework/docs/engineering-research/README.md:31`

- facil.io CSTL 0.8.x source (C): `C:\tmp\facil-cstl-src\` - `framework/docs/engineering-research/README.md:32`

### How to resume - `framework/docs/engineering-research/README.md:34`

1. Read `RESEARCH_INDEX.md`. - `framework/docs/engineering-research/README.md:35`

2. Read `RESEARCH_PROGRESS.md`. - `framework/docs/engineering-research/README.md:36`

3. Read relevant `aether/*.md` and `findings/*.md`. - `framework/docs/engineering-research/README.md:37`

4. Continue from the last verified checkpoint; do not repeat completed inspections unless new evidence requires it. - `framework/docs/engineering-research/README.md:38`

### Evidence labels - `framework/docs/engineering-research/README.md:40`

- **VERIFIED**: confirmed by source inspection or reproducible measurement. - `framework/docs/engineering-research/README.md:41`

- **DOCUMENTED**: stated by docs but not independently verified in code/measurement. - `framework/docs/engineering-research/README.md:42`

- **INFERRED**: reasonable conclusion from observed implementation details. - `framework/docs/engineering-research/README.md:43`

- **HYPOTHESIS**: suspected issue/optimization requiring validation. - `framework/docs/engineering-research/README.md:44`

- **UNVERIFIED**: insufficient evidence. - `framework/docs/engineering-research/README.md:45`

### Rules - `framework/docs/engineering-research/README.md:47`

- No unsupported performance claims. - `framework/docs/engineering-research/README.md:48`

- No copying C/C++ unsafe patterns into Rust recommendations without safety analysis. - `framework/docs/engineering-research/README.md:49`

- Preserve prior findings; if contradicted, mark status and explain. - `framework/docs/engineering-research/README.md:50`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 2 |
| Scope | 5 | 4 |
| Source repositories (local) | 11 | 0 |
| Aether | 12 | 2 |
| Rust references | 16 | 7 |
| C/C++ references | 25 | 7 |
| How to resume | 34 | 4 |
| Evidence labels | 40 | 5 |
| Rules | 47 | 3 |

per-file cap: 577 quoted decision lines

