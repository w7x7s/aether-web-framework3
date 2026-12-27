# C:/tmp/profgen/report_final_part1.txt

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/report_final_part1.txt`
- role: external-profgen / kind: text / status: external
- size: 1.6 KiB, 29 line(s), sha256 `c200c10fa1d8`
- modified: 2026-11-14

## Gist (first paragraph, verbatim)

- === A. blocks from runs.jsonl (median of 3 reps) === cell conns  cpu_ujreq  p50us  p99us  host%  achieved A    c8       511.7    879    1694   40.6   2998.3 A    c64      499.4   1355    4949   42.5   2998.7 T    c8       475.3    850    1749   43.2   2997.1 T    c64      483.7   1414    4875   38.6   2998.0 U    c8       206.4    328    1865   51.7   2999.3 U    c64      223.3    327    2368   49.1   2999.6 D    c8       600.3    967    1785   43.9   2996.8 D    c64      611.3   1253    5425   44.9   2998.4 B    c8       594.4    933    1749   42.6   2997.9 B    c64      569.0   1244    5690   42.6   2999.3 F    c8       545.6    882    1768   40.7   2998.8 F    c64      516.9   1294    4799   40.8   2999.2 E    c8       582.0    943    1799   44.7   2995.9 E    c64      608.1   1230    5515   42.5   2999.2 - `C:/tmp/profgen/report_final_part1.txt:1`

## Decision coverage (verbatim)

### preamble - `C:/tmp/profgen/report_final_part1.txt:1`

=== A. blocks from runs.jsonl (median of 3 reps) ===
cell conns  cpu_ujreq  p50us  p99us  host%  achieved
A    c8       511.7    879    1694   40.6   2998.3
A    c64      499.4   1355    4949   42.5   2998.7
T    c8       475.3    850    1749   43.2   2997.1
T    c64      483.7   1414    4875   38.6   2998.0
U    c8       206.4    328    1865   51.7   2999.3
U    c64      223.3    327    2368   49.1   2999.6
D    c8       600.3    967    1785   43.9   2996.8
D    c64      611.3   1253    5425   44.9   2998.4
B    c8       594.4    933    1749   42.6   2997.9
B    c64      569.0   1244    5690   42.6   2999.3
F    c8       545.6    882    1768   40.7   2998.8
F    c64      516.9   1294    4799   40.8   2999.2
E    c8       582.0    943    1799   44.7   2995.9
E    c64      608.1   1230    5515   42.5   2999.2 - `C:/tmp/profgen/report_final_part1.txt:1`

=== B. U cell: guard incl/self/cpu per call (us), median of 3 reps ===
idx  fn            conns  calls/req   incl      self      cpu     self-cpu
479  poll_write    c8      1.000    86.40    86.40        -        -
479  poll_write    c64     1.000    87.32    87.32        -        -
478  poll_read     c8      3.001     8.24     8.24        -        -
478  poll_read     c64     3.003    10.14    10.14        -        -
543  parse         c8      1.000     8.47     6.69     6.60     0.09
543  parse         c64     1.000     8.52     6.83     6.45     0.25
597  response      c8      1.000     7.88     5.68     6.71    -0.91
597  response      c64     1.000     8.11     5.96     6.48    -0.86
710  trie          c8      1.000     4.82     3.83     4.07    -0.24
710  trie          c64     1.000     4.99     3.95     3.92    -0.20 - `C:/tmp/profgen/report_final_part1.txt:18`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 28 |

per-file cap: 577 quoted decision lines

