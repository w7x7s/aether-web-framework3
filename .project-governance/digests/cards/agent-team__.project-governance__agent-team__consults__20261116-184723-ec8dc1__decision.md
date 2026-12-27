# Decision: 20261116-184723-ec8dc1

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md`
- role: agent-team / kind: markdown / status: live
- size: 3.4 KiB, 28 line(s), sha256 `6c2613e455b6`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- READ-ONLY DIAGNOSIS: no edits, no builds, no servers, no benchmarks. Project: C:/Users/hamza/Desktop/nwfm/aether-web-framework (Rust web framework, Windows 10, 8-core box). A certified comparison (Track 211 in .project-governance/notes/2026-10-21-improvement-register.md) measured at a fixed offered 3000 req/s, 5 rotated reps, medians: Aether p50 491 us vs Actix 421 us at 8 connections, and 500 vs 427 us at 64 connections; both arms delivered ~2999/s; p99, cpu/req and peak RSS were inside the harness self-noise band (same Aether binary measured twice). So the latency gap is shape-invariant, about 70-73 us, at equal load. Separately, a rehearsal (.project-governance/notes/2026-11-14-cpu-sampling-protocol.md) claimed about +102 us/req of server CPU only at 8 connections and about zero at 64; but the paired-round artifacts in C:/tmp/profgen (pair/report_pair_n15.txt, pair_noise/report_noise.txt, unitcost/PROVENANCE.md) report the CPU deltas as NOT RESOLVED, quantised at 15.625 ms, while the p50 deltas are resolved at both shapes. Question: which mechanism can produce a constant 70-73 us p50 excess at both connection shapes without a resolved server-CPU excess, and what single experiment should the owner run FIRST to settle it, given that only the owner may run performance rounds and production code may not change yet? Read framework/aether/src/app.rs, framework/aether/src/serve.rs, framework/http/src and the named records. Do not invent numbers. Label every claim as established, probable or hypothesis, with a path:line or record coordinate. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:5`

## Headings

- # Decision: 20261116-184723-ec8dc1
- ## Question
- ## Decision
- ## Why
- ## Dissent recorded
- ## First step
- ## Record

## Key lines (verbatim)

- [decision] READ-ONLY DIAGNOSIS: no edits, no builds, no servers, no benchmarks. Project: C:/Users/hamza/Desktop/nwfm/aether-web-framework (Rust web framework, Windows 10, 8-core box). A certified comparison (Track 211 in .project-governance/notes/2026-10-21-improvement-register.md) measured at a fixed offered 3000 req/s, 5 rotated reps, medians: Aether p50 491 us vs Actix 421 us at 8 connections, and 500 vs 427 us at 64 connections; both arms delivered ~2999/s; p99, cpu/req and peak RSS were inside the harness self-noise band (same Aether binary measured twice). So the latency gap is shape-invariant, about 70-73 us, at equal load. Separately, a rehearsal (.project-governance/notes/2026-11-14-cpu-sampling-protocol.md) claimed about +102 us/req of server CPU only at 8 connections and about zero at 64; but the paired-round artifacts in C:/tmp/profgen (pair/report_pair_n15.txt, pair_noise/report_noise.txt, unitcost/PROVENANCE.md) report the CPU deltas as NOT RESOLVED, quantised at 15.625 ms, while the p50 deltas are resolved at both shapes. Question: which mechanism can produce a constant 70-73 us p50 excess at both connection shapes without a resolved server-CPU excess, and what single experiment should the owner run FIRST to settle it, given that only the owner may run performance rounds and production code may not change yet? Read framework/aether/src/app.rs, framework/aether/src/serve.rs, framework/http/src and the named records. Do not invent numbers. Label every claim as established, probable or hypothesis, with a path:line or record coordinate. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:5`
- [number] No code change this cycle: the certified gap is diagnosed only to a mechanism class (wait/wake handoff), and the next spend is the owner-run three-rung ladder in its corrected form - 7 reps, arms aether,aether_self,actix, per-rung sigma <= 30 us gate on the paired p50 delta, c8 primary - pending owner approval and one further independent reviewer. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:9`
- [number] No shape-consistent CPU excess exists (cpu/req +28.6/-16.3 us while the column itself moves 42.3 us between shapes); the only resolved per-request counter is a declared lower-bound switch count that cannot place a wait; Nagle/delayed-ACK, timer granularity, headers, admission/scheduling and hot handler functions are dead on evidence; the surviving class is wake/handoff latency, which the ladder manipulates with zero build cost. The adversarial cross-review 20261116-185837-6ff415 returned SURVIVES-WITH-FIXES for the position and BLOCKED for the round as written; its six adoptable defects are applied and four sub-charges refuted on the tree (section X). - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:13`
- [decision] Statistician ranked boundary timing first (ladder MDE near zero on the noisy session); the critic's boundary-timing-first rejected because the server span cannot be mirrored in Actix; the cross-review's -Duration 64 and axum/null-in-every-rung refused with the reasons recorded in section X (per-rung gate instead; the manipulation is inside Aether). - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:17`
- [decision] decided: 2026-11-16T16:15:59+00:00 - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:25`

## Decision coverage (verbatim)

# Decision: 20261116-184723-ec8dc1 - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:1`

### Question - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:3`

READ-ONLY DIAGNOSIS: no edits, no builds, no servers, no benchmarks. Project: C:/Users/hamza/Desktop/nwfm/aether-web-framework (Rust web framework, Windows 10, 8-core box). A certified comparison (Track 211 in .project-governance/notes/2026-10-21-improvement-register.md) measured at a fixed offered 3000 req/s, 5 rotated reps, medians: Aether p50 491 us vs Actix 421 us at 8 connections, and 500 vs 427 us at 64 connections; both arms delivered ~2999/s; p99, cpu/req and peak RSS were inside the harness self-noise band (same Aether binary measured twice). So the latency gap is shape-invariant, about 70-73 us, at equal load. Separately, a rehearsal (.project-governance/notes/2026-11-14-cpu-sampling-protocol.md) claimed about +102 us/req of server CPU only at 8 connections and about zero at 64; but the paired-round artifacts in C:/tmp/profgen (pair/report_pair_n15.txt, pair_noise/report_noise.txt, unitcost/PROVENANCE.md) report the CPU deltas as NOT RESOLVED, quantised at 15.625 ms, while the p50 deltas are resolved at both shapes. Question: which mechanism can produce a constant 70-73 us p50 excess at both connection shapes without a resolved server-CPU excess, and what single experiment should the owner run FIRST to settle it, given that only the owner may run performance rounds and production code may not change yet? Read framework/aether/src/app.rs, framework/aether/src/serve.rs, framework/http/src and the named records. Do not invent numbers. Label every claim as established, probable or hypothesis, with a path:line or record coordinate. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:5`

## Decision - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:7`

No code change this cycle: the certified gap is diagnosed only to a mechanism class (wait/wake handoff), and the next spend is the owner-run three-rung ladder in its corrected form - 7 reps, arms aether,aether_self,actix, per-rung sigma <= 30 us gate on the paired p50 delta, c8 primary - pending owner approval and one further independent reviewer. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:9`

### Why - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:11`

No shape-consistent CPU excess exists (cpu/req +28.6/-16.3 us while the column itself moves 42.3 us between shapes); the only resolved per-request counter is a declared lower-bound switch count that cannot place a wait; Nagle/delayed-ACK, timer granularity, headers, admission/scheduling and hot handler functions are dead on evidence; the surviving class is wake/handoff latency, which the ladder manipulates with zero build cost. The adversarial cross-review 20261116-185837-6ff415 returned SURVIVES-WITH-FIXES for the position and BLOCKED for the round as written; its six adoptable defects are applied and four sub-charges refuted on the tree (section X). - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:13`

### Dissent recorded - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:15`

Statistician ranked boundary timing first (ladder MDE near zero on the noisy session); the critic's boundary-timing-first rejected because the server span cannot be mirrored in Actix; the cross-review's -Duration 64 and axum/null-in-every-rung refused with the reasons recorded in section X (per-rung gate instead; the manipulation is inside Aether). - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:17`

### First step - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:19`

Owner reads C:/tmp/aether-audit/CONSULTATION_2026-11-16.md and approves V-C; a second independent reviewer signs the pre-registration; only then does the owner run R1 (8 workers @ 3000/s, 7 reps, duration 8) and the anchor gate decides whether R2/R3 are spent. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:21`

### Record - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:23`

- decided: 2026-11-16T16:15:59+00:00 - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:25`

- opinions weighed: architect, critic, pragmatist - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:26`

- chair synthesis: synthesis.md - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:27`

- implementation job: not started - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/decision.md:28`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Decision: 20261116-184723-ec8dc1 | 1 | 0 |
| Question | 3 | 1 |
| Decision | 7 | 1 |
| Why | 11 | 1 |
| Dissent recorded | 15 | 1 |
| First step | 19 | 1 |
| Record | 23 | 4 |

per-file cap: 577 quoted decision lines

