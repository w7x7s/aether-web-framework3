# C:/tmp/profgen/report_final.txt

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/report_final.txt`
- role: external-profgen / kind: text / status: external
- size: 10.6 KiB, 180 line(s), sha256 `7dd6e9a16eb8`
- modified: 2026-11-14

## Gist (first paragraph, verbatim)

- === A. blocks from runs.jsonl (median of 3 reps) === cell conns  cpu_ujreq  p50us  p99us  host%  achieved A    c8       511.7    879    1694   40.6   2998.3 A    c64      499.4   1355    4949   42.5   2998.7 T    c8       475.3    850    1749   43.2   2997.1 T    c64      483.7   1414    4875   38.6   2998.0 U    c8       206.4    328    1865   51.7   2999.3 U    c64      223.3    327    2368   49.1   2999.6 V    c8       221.3    345    1977   51.5   2999.5 V    c64      212.9    346    2417   53.4   2998.3 D    c8       600.3    967    1785   43.9   2996.8 D    c64      611.3   1253    5425   44.9   2998.4 B    c8       594.4    933    1749   42.6   2997.9 B    c64      569.0   1244    5690   42.6   2999.3 F    c8       545.6    882    1768   40.7   2998.8 F    c64      516.9   1294    4799   40.8   2999.2 E    c8       582.0    943    1799   44.7   2995.9 E    c64      608.1   1230    5515   42.5   2999.2 - `C:/tmp/profgen/report_final.txt:1`

## Key lines (verbatim)

- [number] === D. c8 vs c64 per-request self per function, block U (median of 3) === guard set total self: c8 154.0 us/req  c64 160.8 us/req  (process cpu/req 206.4 / 223.3) top by c8 self/req: idx  c8     c64    c8-c64 479    86.40   87.32    -0.92 478    24.72   30.44    -5.72 543     6.69    6.83    -0.14 597     5.68    5.96    -0.28 710     3.83    3.95    -0.12 537     3.11    2.99     0.12 596     2.02    2.04    -0.03 183     1.56    1.52     0.04 552     1.15    1.16    -0.01 0       1.13    1.07     0.06 189     0.96    0.92     0.04 573     0.91    0.90     0.01 largest positive c8-c64 delta: 537  c8    3.11  c64    2.99  delta   +0.12 607  c8    0.90  c64    0.82  delta   +0.08 0    c8    1.13  c64    1.07  delta   +0.06 183  c8    1.56  c64    1.52  delta   +0.04 189  c8    0.96  c64    0.92  delta   +0.04 188  c8    0.39  c64    0.36  delta   +0.03 387  c8    0.22  c64    0.19  delta   +0.03 544  c8    0.20  c64    0.17  delta   +0.03 largest negative c8-c64 delta (grows at c64): 478  c8   24.72  c64   30.44  delta   -5.72 479  c8   86.40  c64   87.32  delta   -0.92 597  c8    5.68  c64    5.96  delta   -0.28 543  c8    6.69  c64    6.83  delta   -0.14 710  c8    3.83  c64    3.95  delta   -0.12 377  c8    0.31  c64    0.36  delta   -0.04 696  c8    0.42  c64    0.47  delta   -0.04 28   c8    0.25  c64    0.29  delta   -0.04 - `C:/tmp/profgen/report_final.txt:40`
- [number] === H. per-line segments, block U (rdtsc), median of 3 reps, us per request === -- c8 site 16 fn 543 <entry> 357                  1.376 us  (range 1.282-1.443) site 1  fn 543 377 header ceiling+method    0.869 us  (range 0.776-0.875) site 2  fn 543 385 raw_uri+version          0.651 us  (range 0.645-0.749) site 3  fn 543 392 classify_target          0.953 us  (range 0.931-0.955) site 4  fn 543 397 HeaderMap+fields         0.223 us  (range 0.213-0.253) site 5  fn 543 445 semantic checks          0.985 us  (range 0.908-0.988) site 6  fn 543 505 head build+return        0.235 us  (range 0.227-0.250) site 17 fn 597 <entry> 462                  1.199 us  (range 1.146-1.216) site 7  fn 597 472 header loop              1.819 us  (range 1.818-1.895) site 8  fn 597 493 date header              1.196 us  (range 1.087-1.403) site 9  fn 597 501 framing+CRLF             1.009 us  (range 0.987-1.069) site 11 fn 597 514 body framing             0.297 us  (range 0.289-0.324) site 12 fn 597 524 body copy+return         0.089 us  (range 0.074-0.094) site 18 fn 710 <entry> 352                  0.178 us  (range 0.174-0.186) site 13 fn 710 356 root fast path+split     0.245 us  (range 0.238-0.264) site 14 fn 710 373 bitmask+walk             0.053 us  (range 0.050-0.055) site 15 fn 710 375 walk+map+return          2.209 us  (range 2.093-2.390) -- c64 site 16 fn 543 <entry> 357                  1.456 us  (range 1.336-1.494) site 1  fn 543 377 header ceiling+method    0.897 us  (range 0.818-0.912) site 2  fn 543 385 raw_uri+version          0.738 us  (range 0.617-0.768) site 3  fn 543 392 classify_target          0.947 us  (range 0.931-0.953) site 4  fn 543 397 HeaderMap+fields         0.209 us  (range 0.204-0.214) site 5  fn 543 445 semantic checks          0.880 us  (range 0.865-0.911) site 6  fn 543 505 head build+return        0.245 us  (range 0.226-0.257) site 17 fn 597 <entry> 462                  1.175 us  (range 1.166-1.196) site 7  fn 597 472 header loop              1.741 us  (range 1.720-1.835) site 8  fn 597 493 date header              1.103 us  (range 1.095-1.120) site 9  fn 597 501 framing+CRLF             0.999 us  (range 0.974-1.330) site 11 fn 597 514 body framing             0.277 us  (range 0.273-0.295) site 12 fn 597 524 body copy+return         0.080 us  (range 0.072-0.119) site 18 fn 710 <entry> 352                  0.171 us  (range 0.169-0.188) site 13 fn 710 356 root fast path+split     0.235 us  (range 0.227-0.237) site 14 fn 710 373 bitmask+walk             0.051 us  (range 0.049-0.053) site 15 fn 710 375 walk+map+return          2.262 us  (range 2.048-2.345) - `C:/tmp/profgen/report_final.txt:108`

## Decision coverage (verbatim)

### preamble - `C:/tmp/profgen/report_final.txt:178`

V: guard set total self and buckets per request (median of 3):
  c8   all guards 166.6  socket 121.9  aether 15.1
  c64  all guards 173.4  socket 127.7  aether 15.7 - `C:/tmp/profgen/report_final.txt:178`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 178 | 3 |

per-file cap: 577 quoted decision lines

