# Gates / Checklists (short)

Use these before finishing the related work. No automation required.

## Session-start gate
- [ ] Read once: OWNER_VISION, OWNER_PROFILE (global `~/.governance/OWNER_PROFILE.md` or project copy), WORKING_CONTEXT, WISDOM, skills-recurring.md. (No repeated rereads.)
- [ ] Run deterministic checks as needed (`gov-check`, `encoding-check`, project checks).
- [ ] Note open risks/items before changing code.

## DB gate (before any new feature that may store data)
- [ ] Does this feature need persistent storage? If NO -> no DB change.
- [ ] What tables/fields are needed (smallest change)?
- [ ] Are boolean states suitable for bit flags/bitset?
- [ ] Migration + rollback plan?
- [ ] Owner approval before schema change.

## Recurring-problem gate
- [ ] Did user say it is recurring, OR did same problem repeat > once in session, OR evidence shows repetition?
- [ ] If yes: add/update skill entry (symptom, root cause, fix, prevention/check, evidence, last seen).

## End-of-session compression gate (mandatory)
- [ ] What changed?
- [ ] What was decided / learned / must not recur?
- [ ] What was verified (command/result)?
- [ ] What remains open/risky?
- [ ] WORKING_CONTEXT compressed if long: keep last 10 important tasks/dates, summarize the rest.
- [ ] WISDOM/WORKING_CONTEXT updated; stale notes/jobs/logs compressed.
