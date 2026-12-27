# Gates / Checklists (short)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/CHECKLISTS.md`
- role: governance / kind: markdown / status: live
- size: 1.4 KiB, 27 line(s), sha256 `ef5774b9badb`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- Use these before finishing the related work. No automation required. - `.project-governance/CHECKLISTS.md:3`

## Headings

- # Gates / Checklists (short)
- ## Session-start gate
- ## DB gate (before any new feature that may store data)
- ## Recurring-problem gate
- ## End-of-session compression gate (mandatory)

## Key lines (verbatim)

- [decision] [ ] What was decided / learned / must not recur? - `.project-governance/CHECKLISTS.md:23`

## Decision coverage (verbatim)

### Gates / Checklists (short) - `.project-governance/CHECKLISTS.md:1`

Use these before finishing the related work. No automation required. - `.project-governance/CHECKLISTS.md:3`

### Session-start gate - `.project-governance/CHECKLISTS.md:5`

- [ ] Read once: OWNER_VISION, OWNER_PROFILE (global `~/.governance/OWNER_PROFILE.md` or project copy), WORKING_CONTEXT, WISDOM, skills-recurring.md. (No repeated rereads.) - `.project-governance/CHECKLISTS.md:6`

- [ ] Run deterministic checks as needed (`gov-check`, `encoding-check`, project checks). - `.project-governance/CHECKLISTS.md:7`

- [ ] Note open risks/items before changing code. - `.project-governance/CHECKLISTS.md:8`

### DB gate (before any new feature that may store data) - `.project-governance/CHECKLISTS.md:10`

- [ ] Does this feature need persistent storage? If NO -> no DB change. - `.project-governance/CHECKLISTS.md:11`

- [ ] What tables/fields are needed (smallest change)? - `.project-governance/CHECKLISTS.md:12`

- [ ] Are boolean states suitable for bit flags/bitset? - `.project-governance/CHECKLISTS.md:13`

- [ ] Migration + rollback plan? - `.project-governance/CHECKLISTS.md:14`

- [ ] Owner approval before schema change. - `.project-governance/CHECKLISTS.md:15`

### Recurring-problem gate - `.project-governance/CHECKLISTS.md:17`

- [ ] Did user say it is recurring, OR did same problem repeat > once in session, OR evidence shows repetition? - `.project-governance/CHECKLISTS.md:18`

- [ ] If yes: add/update skill entry (symptom, root cause, fix, prevention/check, evidence, last seen). - `.project-governance/CHECKLISTS.md:19`

## End-of-session compression gate (mandatory) - `.project-governance/CHECKLISTS.md:21`

- [ ] What changed? - `.project-governance/CHECKLISTS.md:22`

- [ ] What was decided / learned / must not recur? - `.project-governance/CHECKLISTS.md:23`

- [ ] What was verified (command/result)? - `.project-governance/CHECKLISTS.md:24`

- [ ] What remains open/risky? - `.project-governance/CHECKLISTS.md:25`

- [ ] WORKING_CONTEXT compressed if long: keep last 10 important tasks/dates, summarize the rest. - `.project-governance/CHECKLISTS.md:26`

- [ ] WISDOM/WORKING_CONTEXT updated; stale notes/jobs/logs compressed. - `.project-governance/CHECKLISTS.md:27`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Gates / Checklists (short) | 1 | 1 |
| Session-start gate | 5 | 3 |
| DB gate (before any new feature that may store data) | 10 | 5 |
| Recurring-problem gate | 17 | 2 |
| End-of-session compression gate (mandatory) | 21 | 6 |

per-file cap: 577 quoted decision lines

