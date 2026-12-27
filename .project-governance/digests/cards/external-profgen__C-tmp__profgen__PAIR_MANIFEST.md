# round: paired Aether/Actix block (design_pair_round.md, owner conditions section 11)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/PAIR_MANIFEST.txt`
- role: external-profgen / kind: text / status: external
- size: 27.4 KiB, 344 line(s), sha256 `15b023053602`
- modified: 2026-11-15

## Gist (first paragraph, verbatim)

- final n 15 (block 1 reps 1-9, extension reps 10-15 triggered by c64 CPU MDE 25.37 us > 20 us) tree HEAD 9ba90f78db760374e64cc9c94a9863f725debe4a tree diff sha256 @start f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3 tree diff sha256 @extension f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3 harness sha256 (block 1) 40b0e97d39dbc343f2d976e897d738d0e77ffcaa38be08022cf00765c7e1f99f harness sha256 (extension) b04d2ebc715ccb43edebc0448d850228171cac095d6c26f442749083e2704ad9 loadgen sha256 0e710d34cbc1b404778b3cb373dd4744abdd0935e1b7cd19a25381af02457ea8 arm aether       12a5ce4ce8dfb56d0fb1b0108fd1d6a16cc6de8195731d64491ddbda4c171af3 arm actix        55594a0037bb38ed7d5fee8d603c538e2b2102d602f29eae44b313db52e455ed arm aether_self  12a5ce4ce8dfb56d0fb1b0108fd1d6a16cc6de8195731d64491ddbda4c171af3 - `C:/tmp/profgen/PAIR_MANIFEST.txt:3`

## Headings

- ## round: paired Aether/Actix block (design_pair_round.md, owner conditions section 11)

## Key lines (verbatim)

- [number] final n 15 (block 1 reps 1-9, extension reps 10-15 triggered by c64 CPU MDE 25.37 us > 20 us) tree HEAD 9ba90f78db760374e64cc9c94a9863f725debe4a tree diff sha256 @start f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3 tree diff sha256 @extension f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3 harness sha256 (block 1) 40b0e97d39dbc343f2d976e897d738d0e77ffcaa38be08022cf00765c7e1f99f harness sha256 (extension) b04d2ebc715ccb43edebc0448d850228171cac095d6c26f442749083e2704ad9 loadgen sha256 0e710d34cbc1b404778b3cb373dd4744abdd0935e1b7cd19a25381af02457ea8 arm aether       12a5ce4ce8dfb56d0fb1b0108fd1d6a16cc6de8195731d64491ddbda4c171af3 arm actix        55594a0037bb38ed7d5fee8d603c538e2b2102d602f29eae44b313db52e455ed arm aether_self  12a5ce4ce8dfb56d0fb1b0108fd1d6a16cc6de8195731d64491ddbda4c171af3 - `C:/tmp/profgen/PAIR_MANIFEST.txt:3`
- [decision] `aether_self` is a noise reference only: it is never subtracted from the aether-actix delta and never used to select a row. - `C:/tmp/profgen/PAIR_MANIFEST.txt:327`
- [decision] The switch price uses an event ping-pong minus a permanently-signalled control. A std `sync_channel(0)` handoff was tried first and rejected: 200,000 handoffs produced 1,226 switches in the retained run (2,374 in an earlier run of the same control; both below 1.2%), so it spins in user space and cannot price a kernel switch. The price itself is one execution of the ruler: seven executions span 2.03-3.67 us (unitcost/PROVENANCE.md), and every exclusion bound is shown there to survive at the largest observed price. - `C:/tmp/profgen/PAIR_MANIFEST.txt:331`

## Decision coverage (verbatim)

### round: paired Aether/Actix block (design_pair_round.md, owner conditions section 11) - `C:/tmp/profgen/PAIR_MANIFEST.txt:2`

- All figures are diagnostic. No product file was modified; the round ran the release arms built from
  the tree at HEAD with the recorded working-tree diff. - `C:/tmp/profgen/PAIR_MANIFEST.txt:323`

- The three labels rotate inside every rep and the shape order alternates, so frequency drift and
  host load attach to all three labels, not to one. - `C:/tmp/profgen/PAIR_MANIFEST.txt:325`

- `aether_self` is a noise reference only: it is never subtracted from the aether-actix delta and
  never used to select a row. - `C:/tmp/profgen/PAIR_MANIFEST.txt:327`

- The extension is a byte-limited copy of run_pair.py: different output directory, continued run_seq
  numbering, and a refusal if any arm, the generator, the tree head or the tree diff moved since row 1. - `C:/tmp/profgen/PAIR_MANIFEST.txt:329`

- The switch price uses an event ping-pong minus a permanently-signalled control. A std
  `sync_channel(0)` handoff was tried first and rejected: 200,000 handoffs produced 1,226 switches
  in the retained run (2,374 in an earlier run of the same control; both below 1.2%), so it spins in
  user space and cannot price a kernel switch. The price itself is one execution of the ruler: seven
  executions span 2.03-3.67 us (unitcost/PROVENANCE.md), and every exclusion bound is shown there to
  survive at the largest observed price. - `C:/tmp/profgen/PAIR_MANIFEST.txt:331`

- pair/report_pair.txt is the interim n=9 report, retained exactly as generated. Its mechanism
  bounds were priced as |median|+MDE; the exclusion bound was later widened to - `C:/tmp/profgen/PAIR_MANIFEST.txt:337`

  from the current report_pair.py therefore does not reproduce that file byte-for-byte. - `C:/tmp/profgen/PAIR_MANIFEST.txt:340`

- run_pair_ext.py's docstring claims the extension "cannot widen the bar". That is wrong: the
  self-band is a range over n samples and two rows widened. The harness is kept unedited because
  its hash is pinned in pair_ext/identity.json (design section 12.5). - `C:/tmp/profgen/PAIR_MANIFEST.txt:341`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| round: paired Aether/Actix block (design_pair_round.md, owner conditions section 11) | 2 | 20 |

per-file cap: 577 quoted decision lines

