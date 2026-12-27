# Engineering status — 2026-12-19 (Windows / MSVC only)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-12-19-engineering-status.md`
- role: governance-notes / kind: markdown / status: live
- size: 11.0 KiB, 160 line(s), sha256 `d8586234aa45`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Labels: **VERIFIED** = inspected or executed here; **MEASURED** = produced by a recorded command; **HYPOTHESIS** = untested expectation; **BLOCKED** = requires an owner decision or an environment that is not available; **INCONCLUSIVE** = evidence does not decide the question. No performance superiority is claimed anywhere in this record. - `.project-governance/notes/2026-12-19-engineering-status.md:3`

## Headings

- # Engineering status — 2026-12-19 (Windows / MSVC only)
- ## A. Current state
- ## B. Priority backlog (dependency-aware)
- ## C. Active work
- ## D. Completed work (with actual results)
- ## E. Performance evidence
- ## F. Risks
- ## G. Next actions
- ## Addendum — owner A/B preparation (same date)
- ## Addendum — governance gate automation (same date)
- ## Addendum — measurement hygiene incident (same date)
- ## Addendum — accepted A/B result, no superiority claim (same date)

## Key lines (verbatim)

- [verdict] Labels: **VERIFIED** = inspected or executed here; **MEASURED** = produced by a recorded command; **HYPOTHESIS** = untested expectation; **BLOCKED** = requires an owner decision or an environment that is not available; **INCONCLUSIVE** = evidence does not decide the question. No performance superiority is claimed anywhere in this record. - `.project-governance/notes/2026-12-19-engineering-status.md:3`
- [decision] **VERIFIED** Aether is a library workspace under `framework/`; HTTP/1.1, JSON, routing, the runtime and the adaptive scheduler are always compiled. Optional components are Cargo features off by default: `tls`, `http2`, `websocket`, `security`, `compression`, `openapi`; `full` enables all of them. The default build is lean. - `.project-governance/notes/2026-12-19-engineering-status.md:10`
- [number] Re-derived every printed figure disturbed by that work (990→991 tests, 451→452 integration, 108→109 `http_e2e`, 1486→1491 bare names, 516→517 added-tests delta) and repaired a stale documentation citation that pointed at `write_http1_to_for_request_version` instead of the buffer-shrink block. - `.project-governance/notes/2026-12-19-engineering-status.md:65`
- [verdict] **BLOCKED:** any claim that Aether outperforms Actix Web requires fair, reproducible, owner-validated evidence on the current tree. - `.project-governance/notes/2026-12-19-engineering-status.md:76`
- [decision] Continue with read-only or isolated reversible investigations only; do not touch the scheduler or make performance claims before the acceptance evidence exists. - `.project-governance/notes/2026-12-19-engineering-status.md:94`
- [decision] **VERIFIED** `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md` was created from the actual parameter blocks of `compare_arms.ps1` and `check_arms_run.ps1`: quiet-host preconditions, tree identity capture, the exact `-Arms aether,aether_self,actix -Connections 8,64 -Rate 3000 -Duration 8 -Reps 5 -SelfArm` command, the acceptance command and its exit codes (0 certifiable, 1 rejected, 2 malformed), the self-band reading rule, and the decision tree. **MEASURED** the two documented failure paths by invoking the tools on invalid input: both exited 2 as documented. **BLOCKED** the actual run: it is owner-only and needs a quiet host. Adding the runbook grew the evidence corpus from 36 to 37, so the pinned corpus figure and the two citation-name exception counts were re-derived; cite, evidence and count gates are 0 findings. No measurement result, no commit. - `.project-governance/notes/2026-12-19-engineering-status.md:99`
- [verdict] **VERIFIED** `framework/tools/governance_gate.ps1` was added: it regenerates `target/gates/tests.log`, then runs cite/evidence/count gates and fails on the first non-zero exit. It ran locally with all four steps passing (`GOVERNANCE GATE PASS`, exit 0). The Windows CI draft now calls it after the feature-matrix gate; CI itself remains inert without a commit/push. The command is documented in the framework README. Re-check after the documentation edits: cite/evidence/count all 0 findings. - `.project-governance/notes/2026-12-19-engineering-status.md:111`
- [decision] **VERIFIED** A third run (`compare-arms-owner-2026-12-19-r3`) was started, but while it was still running this session launched `governance_gate.ps1`, whose full `cargo test --workspace` contends for the same host. That run is therefore **declared contaminated and will not be read or reported**; it must be repeated with no concurrent work. This is a process error by the agent, not an owner machine problem. The governance gate itself then failed only on a pinned name-exception count, which was re-derived; the final light re-check was cite/evidence/count = 0. - `.project-governance/notes/2026-12-19-engineering-status.md:127`
- [number] Medians, 8 connections: Aether p50 516 us, p99 1808 us, cpu/req 326.8 us, peak 6.6 MB; self p50 584 us, p99 2144 us, cpu/req 386.1 us; Actix p50 514 us, p99 1886 us, cpu/req 321.6 us. - `.project-governance/notes/2026-12-19-engineering-status.md:147`
- [number] Medians, 64 connections: Aether p50 812 us, p99 2017 us, cpu/req 490.2 us, peak 9.1 MB; self p50 741 us, p99 2166 us, cpu/req 434.9 us; Actix p50 793 us, p99 1933 us, cpu/req 479.2 us. - `.project-governance/notes/2026-12-19-engineering-status.md:149`

## Decision coverage (verbatim)

### Engineering status — 2026-12-19 (Windows / MSVC only) - `.project-governance/notes/2026-12-19-engineering-status.md:1`

Labels: **VERIFIED** = inspected or executed here; **MEASURED** = produced by a recorded command;
**HYPOTHESIS** = untested expectation; **BLOCKED** = requires an owner decision or an environment
that is not available; **INCONCLUSIVE** = evidence does not decide the question. No performance
superiority is claimed anywhere in this record. - `.project-governance/notes/2026-12-19-engineering-status.md:3`

### A. Current state - `.project-governance/notes/2026-12-19-engineering-status.md:8`

- **VERIFIED** Aether is a library workspace under `framework/`; HTTP/1.1, JSON, routing, the
  runtime and the adaptive scheduler are always compiled. Optional components are Cargo features
  off by default: `tls`, `http2`, `websocket`, `security`, `compression`, `openapi`; `full` enables
  all of them. The default build is lean. - `.project-governance/notes/2026-12-19-engineering-status.md:10`

- **VERIFIED** `framework/tools/build_features.ps1` reports the resolved dependency graph and its
  `-Gate` fails when a component appears without its gating feature. - `.project-governance/notes/2026-12-19-engineering-status.md:14`

- **VERIFIED** `framework/tools/feature_matrix_gate.ps1` runs lean+full check, clippy with
  `-D warnings`, tests and both graph gates; last run passed. - `.project-governance/notes/2026-12-19-engineering-status.md:16`

- **VERIFIED** One runnable example per optional feature exists under `framework/examples/`, each
  behind `required-features`. Runtime smoke (real requests) passed for all six on 2026-12-19:
  gzip round-trip, OpenAPI served at `/openapi.json`, signed-cookie login/profile with anon `401`,
  HTTPS `/health`, HTTP/2 prior knowledge (real `h2` client, `:status 200`) plus HTTP/1.1 on the
  same port, and WebSocket greeting/echo. - `.project-governance/notes/2026-12-19-engineering-status.md:18`

- **VERIFIED** `dev.ps1 -LiveReload` serves a local polling helper; it rotates the reload token
  only after a successful rebuild/restart. A failed build leaves no server and does not rotate the
  token; restoring the source recovers both (isolated copy at
  `C:/tmp/aether-livereload-safety-20261219`). This is build-and-restart plus browser refresh,
  **not** state-preserving Rust hot reload. - `.project-governance/notes/2026-12-19-engineering-status.md:23`

- **MEASURED** `cargo test --workspace` = 991 passed / 0 failed / 1 ignored over 64 suites;
  `cargo fmt --all -- --check` clean; `cite_check`, `evidence_check`, `count_check` all zero findings
  against freshly regenerated `target/gates/` logs. - `.project-governance/notes/2026-12-19-engineering-status.md:28`

- **VERIFIED** Worktree is dirty (119 changed paths at the start of these cycles). No commit, push,
  merge, history rewrite, or CI activation was performed. - `.project-governance/notes/2026-12-19-engineering-status.md:31`

### B. Priority backlog (dependency-aware) - `.project-governance/notes/2026-12-19-engineering-status.md:34`

| ID | Priority | Task | Dependency / blocker | Status | - `.project-governance/notes/2026-12-19-engineering-status.md:36`

|---|---|---|---|---| - `.project-governance/notes/2026-12-19-engineering-status.md:37`

| E-01 | P0 | Keep lean/full feature matrix green | none — local gate exists and passes | DONE locally; CI activation blocked | - `.project-governance/notes/2026-12-19-engineering-status.md:38`

| E-02 | P0 | Verify optional-feature examples actually serve | none | DONE (six smoke runs) | - `.project-governance/notes/2026-12-19-engineering-status.md:39`

| E-03 | P0 | Keep configuration reachable through `AetherApp` | none | DONE — Brotli gap fixed and pinned by a wire test | - `.project-governance/notes/2026-12-19-engineering-status.md:40`

| E-04 | P1 | Owner-run fair A/B against Actix on a quiet host | owner; `compare_arms.ps1` + `check_arms_run.ps1` | BLOCKED | - `.project-governance/notes/2026-12-19-engineering-status.md:41`

| E-05 | P1 | Criteria-compliant real-serve-path evidence for PROB-0037/0038 | owner-run measurements; pre-registered criteria | BLOCKED | - `.project-governance/notes/2026-12-19-engineering-status.md:42`

| E-06 | P1 | Windows CI workflow execution | commit/push + owner decision | BLOCKED (file exists, structurally checked) | - `.project-governance/notes/2026-12-19-engineering-status.md:43`

| E-07 | P2 | Linux parity | PROB-0012, owner deferred to phase 2 | BLOCKED | - `.project-governance/notes/2026-12-19-engineering-status.md:44`

| E-08 | P2 | State-preserving hot patching for arbitrary Rust code | ABI/lifetime/cross-platform proof; prior prototype only proved an explicit handler boundary | INCONCLUSIVE; not adopted | - `.project-governance/notes/2026-12-19-engineering-status.md:45`

### C. Active work - `.project-governance/notes/2026-12-19-engineering-status.md:47`

- Single orchestrator role executed sequentially in this session; no parallel subagents were
  spawned, so no independent parallel execution is claimed. - `.project-governance/notes/2026-12-19-engineering-status.md:49`

- Verification of the dev live-reload safety boundary completed and recorded above. No source
  experiment is currently running; no ports remain listening from the smoke runs. - `.project-governance/notes/2026-12-19-engineering-status.md:51`

### D. Completed work (with actual results) - `.project-governance/notes/2026-12-19-engineering-status.md:54`

- Feature-gated build kept lean; `build_features.ps1 -Gate` verified for defaults and `full`. - `.project-governance/notes/2026-12-19-engineering-status.md:56`

- Dependency Cleaner and `-AnalyzeDependencies` removed from `dev.ps1`, README and fixtures. - `.project-governance/notes/2026-12-19-engineering-status.md:57`

- Six optional-feature examples added with `required-features`, then exercised over real sockets. - `.project-governance/notes/2026-12-19-engineering-status.md:58`

- `feature_matrix_gate.ps1` added; a Windows CI workflow draft added under `.github/workflows/`. - `.project-governance/notes/2026-12-19-engineering-status.md:59`

- `dev.ps1 -Open` and `dev.ps1 -LiveReload` added and documented; the no-reload-on-failed-build
  boundary was verified in an isolated copy. - `.project-governance/notes/2026-12-19-engineering-status.md:60`

- Fixed a real API gap: `enable_compression()` could not enable Brotli despite the dependency
  being compiled. Added `enable_compression_with`, enabled Brotli explicitly in the example, and
  added the wire test `brotli_is_reachable_through_the_app_and_gzip_stays_the_default`. - `.project-governance/notes/2026-12-19-engineering-status.md:62`

- Re-derived every printed figure disturbed by that work (990→991 tests, 451→452 integration,
  108→109 `http_e2e`, 1486→1491 bare names, 516→517 added-tests delta) and repaired a stale
  documentation citation that pointed at `write_http1_to_for_request_version` instead of the
  buffer-shrink block. - `.project-governance/notes/2026-12-19-engineering-status.md:65`

### E. Performance evidence - `.project-governance/notes/2026-12-19-engineering-status.md:70`

- **MEASURED (this session):** none for request throughput. Feature gating changes the compiled
  surface, not measured response time. - `.project-governance/notes/2026-12-19-engineering-status.md:72`

- **INCONCLUSIVE (historical):** the accepted comparison run remains a pilot on a noisy box; it
  does not establish superiority over Actix Web. - `.project-governance/notes/2026-12-19-engineering-status.md:74`

- **BLOCKED:** any claim that Aether outperforms Actix Web requires fair, reproducible,
  owner-validated evidence on the current tree. - `.project-governance/notes/2026-12-19-engineering-status.md:76`

### F. Risks - `.project-governance/notes/2026-12-19-engineering-status.md:79`

- Dirty worktree mixes unrelated changes; regressions can enter through an uncommitted edit. - `.project-governance/notes/2026-12-19-engineering-status.md:81`

- Count/citation gates depend on fresh `target/gates/` logs; stale logs would make them vacuous. - `.project-governance/notes/2026-12-19-engineering-status.md:82`

- Runtime/scheduler changes without criteria-compliant evidence risk violating PROB-0037/0038. - `.project-governance/notes/2026-12-19-engineering-status.md:83`

- Windows/MSVC verification only; Linux behaviour is unproven by this record. - `.project-governance/notes/2026-12-19-engineering-status.md:84`

- Dev live reload is deliberately restart-based; users expecting Flutter-style state preservation
  would be misled if the distinction were dropped from documentation. - `.project-governance/notes/2026-12-19-engineering-status.md:85`

### G. Next actions - `.project-governance/notes/2026-12-19-engineering-status.md:88`

1. Owner decision on E-04/E-06: choose a quiet measurement window and/or authorize CI activation. - `.project-governance/notes/2026-12-19-engineering-status.md:90`

2. If authorized, run `compare_arms.ps1` and gate the result with `check_arms_run.ps1`; record the
   outcome before drawing any conclusion. - `.project-governance/notes/2026-12-19-engineering-status.md:91`

3. After Windows CI is live, schedule E-07 in phase 2 and re-run the same gates on Linux. - `.project-governance/notes/2026-12-19-engineering-status.md:93`

4. Continue with read-only or isolated reversible investigations only; do not touch the scheduler
   or make performance claims before the acceptance evidence exists. - `.project-governance/notes/2026-12-19-engineering-status.md:94`

### Addendum — owner A/B preparation (same date) - `.project-governance/notes/2026-12-19-engineering-status.md:97`

**VERIFIED** `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md` was created from the actual parameter
blocks of `compare_arms.ps1` and `check_arms_run.ps1`: quiet-host preconditions, tree identity
capture, the exact `-Arms aether,aether_self,actix -Connections 8,64 -Rate 3000 -Duration 8 -Reps 5
-SelfArm` command, the acceptance command and its exit codes (0 certifiable, 1 rejected, 2 malformed),
the self-band reading rule, and the decision tree. **MEASURED** the two documented failure paths by
invoking the tools on invalid input: both exited 2 as documented. **BLOCKED** the actual run: it is
owner-only and needs a quiet host. Adding the runbook grew the evidence corpus from 36 to 37, so the
pinned corpus figure and the two citation-name exception counts were re-derived; cite, evidence and
count gates are 0 findings. No measurement result, no commit. - `.project-governance/notes/2026-12-19-engineering-status.md:99`

### Addendum — governance gate automation (same date) - `.project-governance/notes/2026-12-19-engineering-status.md:109`

**VERIFIED** `framework/tools/governance_gate.ps1` was added: it regenerates
`target/gates/tests.log`, then runs cite/evidence/count gates and fails on the first non-zero exit.
It ran locally with all four steps passing (`GOVERNANCE GATE PASS`, exit 0). The Windows CI draft now
calls it after the feature-matrix gate; CI itself remains inert without a commit/push. The command is
documented in the framework README. Re-check after the documentation edits: cite/evidence/count all
0 findings. - `.project-governance/notes/2026-12-19-engineering-status.md:111`

### Addendum — measurement hygiene incident (same date) - `.project-governance/notes/2026-12-19-engineering-status.md:118`

**VERIFIED** The owner authorized a quiet-host A/B run. Two attempts failed before any metric was
produced: the first on the arm banner's address form (framework banner displays loopback for a
wildcard bind while the harness checks the bind identity), the second on a borrow error introduced
while adding that identity line to the header-cell arm. Both were fixed at the harness/arm layer;
the checker was not weakened and no product banner changed. `cargo check` on all comparator arms
and `cargo fmt --all -- --check` passed afterwards. - `.project-governance/notes/2026-12-19-engineering-status.md:120`

**VERIFIED** A third run (`compare-arms-owner-2026-12-19-r3`) was started, but while it was still
running this session launched `governance_gate.ps1`, whose full `cargo test --workspace` contends
for the same host. That run is therefore **declared contaminated and will not be read or reported**;
it must be repeated with no concurrent work. This is a process error by the agent, not an owner
machine problem. The governance gate itself then failed only on a pinned name-exception count,
which was re-derived; the final light re-check was cite/evidence/count = 0. - `.project-governance/notes/2026-12-19-engineering-status.md:127`

**VERIFIED** The runbook now pre-declares a lower-load fallback of 2550/s (15% below 3000) for a
possible re-run, chosen before reading any result and applied to every arm, shape and rep equally.
Rate reduction changes the workload; it does not replace the `aether_self` zero band. The checker
reports `HostCpu` only as context and never rejects a run merely because the host was busy. - `.project-governance/notes/2026-12-19-engineering-status.md:134`

### Addendum — accepted A/B result, no superiority claim (same date) - `.project-governance/notes/2026-12-19-engineering-status.md:139`

**MEASURED** (owner-delegated run on this host, `framework/target/compare-arms-owner-2026-12-19-r5`,
fixed 3000/s x 8s, 8 and 64 connections, 5 reps, arms `aether,aether_self,actix`, `-SelfArm`).
`compare_arms.ps1` exited 0; `check_arms_run.ps1` exited **0 (certifiable)** with 30 rows, 5/5 usable
in every arm x shape, 0 rejected rows, 4 binaries fingerprinted and still matching `binaries.txt`.
Box CPU was a context column only (median 42.3% at 8 connections, 48% at 64). - `.project-governance/notes/2026-12-19-engineering-status.md:141`

- Medians, 8 connections: Aether p50 516 us, p99 1808 us, cpu/req 326.8 us, peak 6.6 MB; self
  p50 584 us, p99 2144 us, cpu/req 386.1 us; Actix p50 514 us, p99 1886 us, cpu/req 321.6 us. - `.project-governance/notes/2026-12-19-engineering-status.md:147`

- Medians, 64 connections: Aether p50 812 us, p99 2017 us, cpu/req 490.2 us, peak 9.1 MB; self
  p50 741 us, p99 2166 us, cpu/req 434.9 us; Actix p50 793 us, p99 1933 us, cpu/req 479.2 us. - `.project-governance/notes/2026-12-19-engineering-status.md:149`

- Self bands: p50 0.13x/0.09x, p99 0.19x/0.07x, cpu/req 0.18x/0.11x (c8/c64). Actix deltas were
  +0.00x/-0.02x p50, +0.04x/-0.04x p99, -0.02x/-0.02x cpu/req — **no difference measurable in this
  round**. Peak memory cleared the band (+0.08x/-0.14x) but changed sign, so it is not a candidate. - `.project-governance/notes/2026-12-19-engineering-status.md:151`

- Decision: **INCONCLUSIVE for superiority**. This is a fixed-rate workload, not a throughput
  ranking; it says nothing about a ceiling. The header asymmetry (Aether emits
  `Content-Type: application/json; charset=utf-8` and `X-Request-ID`) was deliberately left as each
  framework ships it. Windows/MSVC only. The band is advisory, not a statistical test. - `.project-governance/notes/2026-12-19-engineering-status.md:154`

- r3 and r4 are excluded: r3 was contaminated by concurrent agent work and r4 was cancelled by a
  server restart. Neither row set is used in this result. No product or scheduler change was made
  from it; PROB-0037/0038 remain blocked on their own criteria. - `.project-governance/notes/2026-12-19-engineering-status.md:158`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Engineering status — 2026-12-19 (Windows / MSVC only) | 1 | 4 |
| A. Current state | 8 | 23 |
| B. Priority backlog (dependency-aware) | 34 | 10 |
| C. Active work | 47 | 4 |
| D. Completed work (with actual results) | 54 | 13 |
| E. Performance evidence | 70 | 6 |
| F. Risks | 79 | 6 |
| G. Next actions | 88 | 6 |
| Addendum — owner A/B preparation (same date) | 97 | 9 |
| Addendum — governance gate automation (same date) | 109 | 6 |
| Addendum — measurement hygiene incident (same date) | 118 | 16 |
| Addendum — accepted A/B result, no superiority claim (same date) | 139 | 19 |

per-file cap: 577 quoted decision lines

