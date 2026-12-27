# Aether Engineering Research

This directory is the persistent research knowledge base for the Aether strategic engineering study.

## Scope
- Mission: source-code-driven research, analysis, weakness identification, and evidence-based recommendations.
- Mode: **read-only research**. No implementation, no source edits outside this directory.
- Primary project: `C:\Users\hamza\Desktop\nwfm\aether-web-framework\`
- Aether source workspace: `framework/`

## Source repositories (local)
### Aether
- Root: `C:\Users\hamza\Desktop\nwfm\aether-web-framework\`
- Workspace: `framework/` (Cargo workspace, Rust 2024)

### Rust references
- Axum: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\`
- Axum Core: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-core-0.5.6\`
- Actix Web: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-web-4.17.0\`
- Actix HTTP: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\actix-http-3.19.0\`
- ntex: `C:\tmp\ntex-src\`
- Xitca-web: `C:\tmp\xitca-src\`
- Rocket: `C:\tmp\rocket-src\`

### C/C++ references
- Drogon (C++): `C:\tmp\drogon-src\`
- Cinatra (C++): `C:\tmp\cinatra-src\`
- Oat++ (C++): `C:\tmp\oatpp-src\`
- uWebSockets (C++): `C:\tmp\uwebsockets-src\`
- facil.io repo wrapper/docs: `C:\tmp\facil-io-src\` (master branch; no 0.8 library code)
- facil.io 0.7.x source (C): `C:\tmp\facil-io-0.7x-src\`
- facil.io CSTL 0.8.x source (C): `C:\tmp\facil-cstl-src\`

## How to resume
1. Read `RESEARCH_INDEX.md`.
2. Read `RESEARCH_PROGRESS.md`.
3. Read relevant `aether/*.md` and `findings/*.md`.
4. Continue from the last verified checkpoint; do not repeat completed inspections unless new evidence requires it.

## Evidence labels
- **VERIFIED**: confirmed by source inspection or reproducible measurement.
- **DOCUMENTED**: stated by docs but not independently verified in code/measurement.
- **INFERRED**: reasonable conclusion from observed implementation details.
- **HYPOTHESIS**: suspected issue/optimization requiring validation.
- **UNVERIFIED**: insufficient evidence.

## Rules
- No unsupported performance claims.
- No copying C/C++ unsafe patterns into Rust recommendations without safety analysis.
- Preserve prior findings; if contradicted, mark status and explain.
