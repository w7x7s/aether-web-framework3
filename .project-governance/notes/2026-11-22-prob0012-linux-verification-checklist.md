# PROB-0012 Linux verification checklist (prepared 2026-11-22)

Purpose: make the Linux/macOS parity gap actionable when a Linux environment is available. This note
does **not** close `PROB-0012`; it records what must be executed and captured.

## Problem

`PROB-0012` (open): every green result has been Windows/MSVC; no Linux run of `cargo test` or
`cargo build --release` has been executed here. No document may claim Linux/macOS parity without
actual execution evidence.

## Known local facts (Windows host)

- `cargo check -p <crate> --target x86_64-unknown-linux-gnu` previously exited 0 for 11/13 library
  crates; `security` and `websocket` failed in `ring v0.17.14` build script for want of
  `x86_64-linux-gnu-gcc` (cross toolchain, not repo code). Re-verify on the Linux host natively.
- This host has no WSL/docker/podman for Linux execution.

## Required Linux verification (owner/CI on actual Linux)

Record: host distro/kernel, CPU, rustc/cargo versions, git rev, git status.

```bash
git rev-parse HEAD
git status --short
uname -a
rustc -Vv
cargo -V
```

Minimum evidence to advance PROB-0012:

1. **Native Linux build/check**
   ```bash
   cargo check --workspace --all-targets
   cargo build --workspace
   cargo build --workspace --release
   ```
2. **Native Linux tests**
   ```bash
   cargo test --workspace
   ```
3. **Clippy (same scope used on Windows)**
   ```bash
   cargo clippy --workspace --all-targets
   ```
4. **Gates** (if bash/gates.sh is the canonical ladder on that host):
   ```bash
   bash gates.sh
   ```
   Capture full logs; if a gate fails, record as failed.

## Evidence capture

- Save raw command output/logs with timestamps.
- Record pass/fail counts exactly as produced; do not round or reinterpret.
- Note any platform-specific failures separately from known Windows-only behavior.
- If Linux passes, update PROB-0012 with actual evidence through normal governance flow; only then
  change parity claims in docs.

## Evidence update 2026-11-24 (Windows host, cross-check only)

- Host: Windows, `rustup target list --installed` includes `x86_64-unknown-linux-gnu`; `wsl --status` reports WSL not installed; no docker/podman; no `.github/workflows`.
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` (framework/) **failed** at `ring v0.17.14` build script: missing `x86_64-linux-gnu-gcc` (same environment blocker class previously recorded). Not a repo-code parity proof.
- Selected ring-free crates passed cross-check: `cargo check -p aether-core -p aether-http -p aether-router -p aether-runtime -p aether-middleware -p aether-validation -p aether-dependency -p aether-openapi -p aether-scheduler --target x86_64-unknown-linux-gnu` → `Finished dev profile [unoptimized + debuginfo] target(s) in 11.72s`.
- Platform-conditioned code still unverified by Windows/Linux cross-check: `framework/aether/src/app.rs:4786` (`#[cfg(unix)]` SIGTERM arm), `framework/http/src/static_files.rs` (`#[cfg(windows)]`), test/example-only cfg(windows/unix) in `framework/tests/examples/openloop_loadgen.rs` and `framework/tests/tests/http_e2e.rs`. These require actual Linux execution/behavior verification.

## Non-actions

- Do not claim Linux/macOS parity from Windows-only or cross-check-only evidence.
- Do not close PROB-0012 until actual Linux execution is recorded.
- macOS remains separately unverified.