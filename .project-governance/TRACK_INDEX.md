# Track index

Added 2026-10-27. Start here instead of reading `WORKING_CONTEXT.md` end to end: that file is more
than 4,300 lines, its headings stop at line 751, and everything after that is one append-only
section. The index below names, for every track, the file and section that actually records it.

## Current state, in reading order

0. `bash gates.sh` — one command runs all seven gates and exits with the truth; run it before
   believing anything below.
1. `problems.json` — the four open items, each with the evidence that keeps it open. Two are owner
   decisions (PROB-0005, PROB-0011), one needs the paused comparison sweep (PROB-0004), one is the
   unverified platform (PROB-0012). PROB-0009's residual was closed by track 83.
2. `notes/2026-10-26-remediation-roadmap.md` — the sequenced plan and the gate table (§0).
3. `notes/2026-10-21-improvement-register.md` — the per-track record (`## Track N`) and the
   concern register (A–G).
4. `WORKING_CONTEXT.md` — the historical log. Lines 1–750 carry the early headings; from line 751
   to the end is one append-only `## Last Update` section.

## Where each track is recorded

| Tracks | Where | How to find it |
|---|---|---|
| 1–10 | `WORKING_CONTEXT.md` headings | lines 6–331 (`## Active Track` … `## Active Track 10`) |
| 11–15 | `WORKING_CONTEXT.md` headings | lines 332–658 (`## Track 11` … `## Active Track 15`) |
| 16–68 | `WORKING_CONTEXT.md`, `## Last Update` | one dated paragraph per track; `grep -n "(track N)" WORKING_CONTEXT.md` |
| 69–73 | register headings | `## Track 69` (line 1952) … `## Track 73, slice 3` (line 2593) |
| 74–75 | roadmap §3–§4 plus the dated paragraphs in `WORKING_CONTEXT.md` | no register heading of their own |
| 76–78 | not executed | roadmap §5–§7 |
| 79–81 | register headings | `## Track 81` (line 2692), `## Track 80` (line 2726), `## Track 79` (line 2810); roadmap §10–§12 mirrors them |
| 82 | register heading | `## Track 82` (line 2885); roadmap §13 mirrors it |
| 83 | register heading | `## Track 83` (line 2974); roadmap §14 mirrors it |
| 84 | register heading | `## Track 84` (line 3016); roadmap §15 mirrors it |
| 85 | register heading | `## Track 85` (line 3051); roadmap §16 mirrors it |
| 86 | register heading | `## Track 86` (line 3109); roadmap §17 mirrors it |
| 87 | register heading | `## Track 87` (line 3203); roadmap §18 mirrors it |
| plan 88–103 | roadmap heading | `## 19.` (line 448) — the open-problem inventory; each row becomes a register heading when executed |
| 88 | register heading | `## Track 88` (line 3264); roadmap §19 D-01…D-06, D-14…D-17 |
| 89 | register heading | `## Track 89` (line 3314); roadmap §19 D-07…D-10, D-18 |
| 90 | register heading | `## Track 90` (line 3388); roadmap §19 D-11 |
| 91 | register heading | `## Track 91` (line 3430); roadmap §19 F-01, F-02, D-19 |
| 92 | register heading | `## Track 92` (line 3485); roadmap §19 D-12 |
| 93 | register heading | `## Track 93` (line 3536); roadmap §19 D-13 |
| 94 | register heading | `## Track 94` (line 3579); roadmap §19 F-03 |

## Rule from 2026-10-27

A track is recorded **once**: a `## Track N` section in the improvement register. The roadmap row is
the plan, and the index above is the pointer. No new narrative is added to `WORKING_CONTEXT.md`; it
stays frozen as the historical log, which is why its line numbers are quoted above and not rewritten.
