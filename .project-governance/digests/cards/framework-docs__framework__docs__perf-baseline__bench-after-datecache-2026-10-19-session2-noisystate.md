# framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt`
- role: framework-docs / kind: text / status: dated
- size: 1.7 KiB, 22 line(s), sha256 `5148d52109ff`
- modified: 2026-10-18

## Gist (first paragraph, verbatim)

- run1 Aether /plaintext rps=   18200 p50=1.253 p99=8.084 fail=0 cpu=247.4% ram=7MB run1 Actix  /plaintext rps=   25415 p50=0.692 p99=5.749 fail=0 cpu=265.7% ram=7MB run1 Aether /json      rps=   20182 p50=1.148 p99=7.010 fail=0 cpu=244.1% ram=7MB run1 Actix  /json      rps=   23912 p50=0.715 p99=6.580 fail=0 cpu=266.8% ram=8MB run2 Aether /plaintext rps=   36805 p50=0.720 p99=2.803 fail=0 cpu=347.9% ram=7MB run2 Actix  /plaintext rps=   22482 p50=0.738 p99=6.850 fail=0 cpu=247.0% ram=8MB run2 Aether /json      rps=   18727 p50=1.234 p99=8.099 fail=0 cpu=231.2% ram=7MB run2 Actix  /json      rps=   29335 p50=0.560 p99=6.278 fail=0 cpu=275.5% ram=8MB run3 Aether /plaintext rps=   29630 p50=0.920 p99=3.348 fail=0 cpu=350.5% ram=7MB run3 Actix  /plaintext rps=   31059 p50=0.557 p99=5.220 fail=0 cpu=298.9% ram=8MB run3 Aether /json      rps=   33650 p50=0.746 p99=3.342 fail=0 cpu=363.8% ram=7MB run3 Actix  /json      rps=   35207 p50=0.590 p99=3.170 fail=0 cpu=314.1% ram=8MB run4 Aether /plaintext rps=   29994 p50=0.920 p99=3.242 fail=0 cpu=339.8% ram=7MB run4 Actix  /plaintext rps=   28702 p50=0.617 p99=4.581 fail=0 cpu=287.0% ram=8MB run4 Aether /json      rps=   32796 p50=0.810 p99=3.022 fail=0 cpu=356.7% ram=7MB run4 Actix  /json      rps=   34185 p50=0.723 p99=3.057 fail=0 cpu=364.3% ram=8MB - `framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt:1`

## Key lines (verbatim)

- [number] run1 Aether /plaintext rps=   18200 p50=1.253 p99=8.084 fail=0 cpu=247.4% ram=7MB run1 Actix  /plaintext rps=   25415 p50=0.692 p99=5.749 fail=0 cpu=265.7% ram=7MB run1 Aether /json      rps=   20182 p50=1.148 p99=7.010 fail=0 cpu=244.1% ram=7MB run1 Actix  /json      rps=   23912 p50=0.715 p99=6.580 fail=0 cpu=266.8% ram=8MB run2 Aether /plaintext rps=   36805 p50=0.720 p99=2.803 fail=0 cpu=347.9% ram=7MB run2 Actix  /plaintext rps=   22482 p50=0.738 p99=6.850 fail=0 cpu=247.0% ram=8MB run2 Aether /json      rps=   18727 p50=1.234 p99=8.099 fail=0 cpu=231.2% ram=7MB run2 Actix  /json      rps=   29335 p50=0.560 p99=6.278 fail=0 cpu=275.5% ram=8MB run3 Aether /plaintext rps=   29630 p50=0.920 p99=3.348 fail=0 cpu=350.5% ram=7MB run3 Actix  /plaintext rps=   31059 p50=0.557 p99=5.220 fail=0 cpu=298.9% ram=8MB run3 Aether /json      rps=   33650 p50=0.746 p99=3.342 fail=0 cpu=363.8% ram=7MB run3 Actix  /json      rps=   35207 p50=0.590 p99=3.170 fail=0 cpu=314.1% ram=8MB run4 Aether /plaintext rps=   29994 p50=0.920 p99=3.242 fail=0 cpu=339.8% ram=7MB run4 Actix  /plaintext rps=   28702 p50=0.617 p99=4.581 fail=0 cpu=287.0% ram=8MB run4 Aether /json      rps=   32796 p50=0.810 p99=3.022 fail=0 cpu=356.7% ram=7MB run4 Actix  /json      rps=   34185 p50=0.723 p99=3.057 fail=0 cpu=364.3% ram=8MB - `framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt:1`
- [number] === SUMMARY (mean of 4 runs) === Aether /plaintext rps=   28657�7713   p50=0.953ms p99=4.369ms cpu=321.4% ram=     7MB fail=0 Actix  /plaintext rps=   26915�3753   p50=0.651ms p99=5.600ms cpu=274.6% ram=     8MB fail=0 Aether /json      rps=   26339�7979   p50=0.984ms p99=5.368ms cpu=298.9% ram=     7MB fail=0 Actix  /json      rps=   30660�5177   p50=0.647ms p99=4.771ms cpu=305.2% ram=     8MB fail=0 - `framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt:18`

## Decision coverage (verbatim)

### preamble - `framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt:1`

run1 Aether /plaintext rps=   18200 p50=1.253 p99=8.084 fail=0 cpu=247.4% ram=7MB
run1 Actix  /plaintext rps=   25415 p50=0.692 p99=5.749 fail=0 cpu=265.7% ram=7MB
run1 Aether /json      rps=   20182 p50=1.148 p99=7.010 fail=0 cpu=244.1% ram=7MB
run1 Actix  /json      rps=   23912 p50=0.715 p99=6.580 fail=0 cpu=266.8% ram=8MB
run2 Aether /plaintext rps=   36805 p50=0.720 p99=2.803 fail=0 cpu=347.9% ram=7MB
run2 Actix  /plaintext rps=   22482 p50=0.738 p99=6.850 fail=0 cpu=247.0% ram=8MB
run2 Aether /json      rps=   18727 p50=1.234 p99=8.099 fail=0 cpu=231.2% ram=7MB
run2 Actix  /json      rps=   29335 p50=0.560 p99=6.278 fail=0 cpu=275.5% ram=8MB
run3 Aether /plaintext rps=   29630 p50=0.920 p99=3.348 fail=0 cpu=350.5% ram=7MB
run3 Actix  /plaintext rps=   31059 p50=0.557 p99=5.220 fail=0 cpu=298.9% ram=8MB
run3 Aether /json      rps=   33650 p50=0.746 p99=3.342 fail=0 cpu=363.8% ram=7MB
run3 Actix  /json      rps=   35207 p50=0.590 p99=3.170 fail=0 cpu=314.1% ram=8MB
run4 Aether /plaintext rps=   29994 p50=0.920 p99=3.242 fail=0 cpu=339.8% ram=7MB
run4 Actix  /plaintext rps=   28702 p50=0.617 p99=4.581 fail=0 cpu=287.0% ram=8MB
run4 Aether /json      rps=   32796 p50=0.810 p99=3.022 fail=0 cpu=356.7% ram=7MB
run4 Actix  /json      rps=   34185 p50=0.723 p99=3.057 fail=0 cpu=364.3% ram=8MB - `framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt:1`

=== SUMMARY (mean of 4 runs) ===
Aether /plaintext rps=   28657�7713   p50=0.953ms p99=4.369ms cpu=321.4% ram=     7MB fail=0
Actix  /plaintext rps=   26915�3753   p50=0.651ms p99=5.600ms cpu=274.6% ram=     8MB fail=0
Aether /json      rps=   26339�7979   p50=0.984ms p99=5.368ms cpu=298.9% ram=     7MB fail=0
Actix  /json      rps=   30660�5177   p50=0.647ms p99=4.771ms cpu=305.2% ram=     8MB fail=0 - `framework/docs/perf-baseline/bench-after-datecache-2026-10-19-session2-noisystate.txt:18`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 21 |

per-file cap: 577 quoted decision lines

