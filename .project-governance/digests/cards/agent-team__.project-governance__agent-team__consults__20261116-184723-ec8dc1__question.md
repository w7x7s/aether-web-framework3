# Question

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/agent-team/consults/20261116-184723-ec8dc1/question.md`
- role: agent-team / kind: markdown / status: live
- size: 1.5 KiB, 3 line(s), sha256 `848ede3e6006`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- READ-ONLY DIAGNOSIS: no edits, no builds, no servers, no benchmarks. Project: C:/Users/hamza/Desktop/nwfm/aether-web-framework (Rust web framework, Windows 10, 8-core box). A certified comparison (Track 211 in .project-governance/notes/2026-10-21-improvement-register.md) measured at a fixed offered 3000 req/s, 5 rotated reps, medians: Aether p50 491 us vs Actix 421 us at 8 connections, and 500 vs 427 us at 64 connections; both arms delivered ~2999/s; p99, cpu/req and peak RSS were inside the harness self-noise band (same Aether binary measured twice). So the latency gap is shape-invariant, about 70-73 us, at equal load. Separately, a rehearsal (.project-governance/notes/2026-11-14-cpu-sampling-protocol.md) claimed about +102 us/req of server CPU only at 8 connections and about zero at 64; but the paired-round artifacts in C:/tmp/profgen (pair/report_pair_n15.txt, pair_noise/report_noise.txt, unitcost/PROVENANCE.md) report the CPU deltas as NOT RESOLVED, quantised at 15.625 ms, while the p50 deltas are resolved at both shapes. Question: which mechanism can produce a constant 70-73 us p50 excess at both connection shapes without a resolved server-CPU excess, and what single experiment should the owner run FIRST to settle it, given that only the owner may run performance rounds and production code may not change yet? Read framework/aether/src/app.rs, framework/aether/src/serve.rs, framework/http/src and the named records. Do not invent numbers. Label every claim as established, probable or hypothesis, with a path:line or record coordinate. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/question.md:3`

## Headings

- # Question

## Key lines (verbatim)

- [decision] READ-ONLY DIAGNOSIS: no edits, no builds, no servers, no benchmarks. Project: C:/Users/hamza/Desktop/nwfm/aether-web-framework (Rust web framework, Windows 10, 8-core box). A certified comparison (Track 211 in .project-governance/notes/2026-10-21-improvement-register.md) measured at a fixed offered 3000 req/s, 5 rotated reps, medians: Aether p50 491 us vs Actix 421 us at 8 connections, and 500 vs 427 us at 64 connections; both arms delivered ~2999/s; p99, cpu/req and peak RSS were inside the harness self-noise band (same Aether binary measured twice). So the latency gap is shape-invariant, about 70-73 us, at equal load. Separately, a rehearsal (.project-governance/notes/2026-11-14-cpu-sampling-protocol.md) claimed about +102 us/req of server CPU only at 8 connections and about zero at 64; but the paired-round artifacts in C:/tmp/profgen (pair/report_pair_n15.txt, pair_noise/report_noise.txt, unitcost/PROVENANCE.md) report the CPU deltas as NOT RESOLVED, quantised at 15.625 ms, while the p50 deltas are resolved at both shapes. Question: which mechanism can produce a constant 70-73 us p50 excess at both connection shapes without a resolved server-CPU excess, and what single experiment should the owner run FIRST to settle it, given that only the owner may run performance rounds and production code may not change yet? Read framework/aether/src/app.rs, framework/aether/src/serve.rs, framework/http/src and the named records. Do not invent numbers. Label every claim as established, probable or hypothesis, with a path:line or record coordinate. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/question.md:3`

## Decision coverage (verbatim)

### Question - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/question.md:1`

READ-ONLY DIAGNOSIS: no edits, no builds, no servers, no benchmarks. Project: C:/Users/hamza/Desktop/nwfm/aether-web-framework (Rust web framework, Windows 10, 8-core box). A certified comparison (Track 211 in .project-governance/notes/2026-10-21-improvement-register.md) measured at a fixed offered 3000 req/s, 5 rotated reps, medians: Aether p50 491 us vs Actix 421 us at 8 connections, and 500 vs 427 us at 64 connections; both arms delivered ~2999/s; p99, cpu/req and peak RSS were inside the harness self-noise band (same Aether binary measured twice). So the latency gap is shape-invariant, about 70-73 us, at equal load. Separately, a rehearsal (.project-governance/notes/2026-11-14-cpu-sampling-protocol.md) claimed about +102 us/req of server CPU only at 8 connections and about zero at 64; but the paired-round artifacts in C:/tmp/profgen (pair/report_pair_n15.txt, pair_noise/report_noise.txt, unitcost/PROVENANCE.md) report the CPU deltas as NOT RESOLVED, quantised at 15.625 ms, while the p50 deltas are resolved at both shapes. Question: which mechanism can produce a constant 70-73 us p50 excess at both connection shapes without a resolved server-CPU excess, and what single experiment should the owner run FIRST to settle it, given that only the owner may run performance rounds and production code may not change yet? Read framework/aether/src/app.rs, framework/aether/src/serve.rs, framework/http/src and the named records. Do not invent numbers. Label every claim as established, probable or hypothesis, with a path:line or record coordinate. - `.project-governance/agent-team/consults/20261116-184723-ec8dc1/question.md:3`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Question | 1 | 1 |

per-file cap: 577 quoted decision lines

