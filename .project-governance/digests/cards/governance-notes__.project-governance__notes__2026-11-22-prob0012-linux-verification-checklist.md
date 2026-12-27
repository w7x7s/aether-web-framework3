# PROB-0012 Linux verification checklist (prepared 2026-11-22)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md`
- role: governance-notes / kind: markdown / status: dated
- size: 3.3 KiB, 72 line(s), sha256 `cb1bb117641a`
- modified: 2026-11-24

## Gist (first paragraph, verbatim)

- Purpose: make the Linux/macOS parity gap actionable when a Linux environment is available. This note does **not** close `PROB-0012`; it records what must be executed and captured. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:3`

## Headings

- # PROB-0012 Linux verification checklist (prepared 2026-11-22)
- ## Problem
- ## Known local facts (Windows host)
- ## Required Linux verification (owner/CI on actual Linux)
- ## Evidence capture
- ## Evidence update 2026-11-24 (Windows host, cross-check only)
- ## Non-actions

## Key lines (verbatim)

- [decision] Purpose: make the Linux/macOS parity gap actionable when a Linux environment is available. This note does **not** close `PROB-0012`; it records what must be executed and captured. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:3`
- [decision] Record pass/fail counts exactly as produced; do not round or reinterpret. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:56`
- [decision] Do not claim Linux/macOS parity from Windows-only or cross-check-only evidence. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:70`
- [decision] Do not close PROB-0012 until actual Linux execution is recorded. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:71`

## Decision coverage (verbatim)

### PROB-0012 Linux verification checklist (prepared 2026-11-22) - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:1`

Purpose: make the Linux/macOS parity gap actionable when a Linux environment is available. This note
does **not** close `PROB-0012`; it records what must be executed and captured. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:3`

### Problem - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:6`

`PROB-0012` (open): every green result has been Windows/MSVC; no Linux run of `cargo test` or
`cargo build --release` has been executed here. No document may claim Linux/macOS parity without
actual execution evidence. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:8`

### Known local facts (Windows host) - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:12`

- `cargo check -p <crate> --target x86_64-unknown-linux-gnu` previously exited 0 for 11/13 library
  crates; `security` and `websocket` failed in `ring v0.17.14` build script for want of
  `x86_64-linux-gnu-gcc` (cross toolchain, not repo code). Re-verify on the Linux host natively. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:14`

- This host has no WSL/docker/podman for Linux execution. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:17`

## Required Linux verification (owner/CI on actual Linux) - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:19`

Record: host distro/kernel, CPU, rustc/cargo versions, git rev, git status. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:21`

Minimum evidence to advance PROB-0012: - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:31`

1. **Native Linux build/check** - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:33`

2. **Native Linux tests** - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:39`

3. **Clippy (same scope used on Windows)** - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:43`

4. **Gates** (if bash/gates.sh is the canonical ladder on that host): - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:47`

   Capture full logs; if a gate fails, record as failed. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:51`

### Evidence capture - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:53`

- Save raw command output/logs with timestamps. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:55`

- Record pass/fail counts exactly as produced; do not round or reinterpret. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:56`

- Note any platform-specific failures separately from known Windows-only behavior. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:57`

- If Linux passes, update PROB-0012 with actual evidence through normal governance flow; only then
  change parity claims in docs. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:58`

### Evidence update 2026-11-24 (Windows host, cross-check only) - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:61`

- Host: Windows, `rustup target list --installed` includes `x86_64-unknown-linux-gnu`; `wsl --status` reports WSL not installed; no docker/podman; no `.github/workflows`. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:63`

- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` (framework/) **failed** at `ring v0.17.14` build script: missing `x86_64-linux-gnu-gcc` (same environment blocker class previously recorded). Not a repo-code parity proof. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:64`

- Selected ring-free crates passed cross-check: `cargo check -p aether-core -p aether-http -p aether-router -p aether-runtime -p aether-middleware -p aether-validation -p aether-dependency -p aether-openapi -p aether-scheduler --target x86_64-unknown-linux-gnu` → `Finished dev profile [unoptimized + debuginfo] target(s) in 11.72s`. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:65`

- Platform-conditioned code still unverified by Windows/Linux cross-check: `framework/aether/src/app.rs:4786` (`#[cfg(unix)]` SIGTERM arm), `framework/http/src/static_files.rs` (`#[cfg(windows)]`), test/example-only cfg(windows/unix) in `framework/tests/examples/openloop_loadgen.rs` and `framework/tests/tests/http_e2e.rs`. These require actual Linux execution/behavior verification. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:66`

### Non-actions - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:68`

- Do not claim Linux/macOS parity from Windows-only or cross-check-only evidence. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:70`

- Do not close PROB-0012 until actual Linux execution is recorded. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:71`

- macOS remains separately unverified. - `.project-governance/notes/2026-11-22-prob0012-linux-verification-checklist.md:72`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| PROB-0012 Linux verification checklist (prepared 2026-11-22) | 1 | 2 |
| Problem | 6 | 3 |
| Known local facts (Windows host) | 12 | 4 |
| Required Linux verification (owner/CI on actual Linux) | 19 | 7 |
| Evidence capture | 53 | 5 |
| Evidence update 2026-11-24 (Windows host, cross-check only) | 61 | 4 |
| Non-actions | 68 | 3 |

per-file cap: 577 quoted decision lines

