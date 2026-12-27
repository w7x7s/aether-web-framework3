# Summarization policy (delivered 2026-11-16)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-11-16-summarization-policy.md`
- role: governance-notes / kind: markdown / status: live
- size: 13.0 KiB, 186 line(s), sha256 `11b8da5e39b0`
- modified: 2026-11-17

## Gist (first paragraph, verbatim)

- This note defines how the project condenses its own prose - inside the repository and in the scratch directories outside it - into something a later reader can act on. It is a policy about *derivation*, not a new source of truth: no digest in this scheme outranks the file it quotes. - `.project-governance/notes/2026-11-16-summarization-policy.md:3`

## Headings

- # Summarization policy (delivered 2026-11-16)
- ## The problem it solves
- ## Layers
- ## Rules
- ## Scope
- ## Refresh triggers
- ## What this policy refuses

## Key lines (verbatim)

- [decision] This note defines how the project condenses its own prose - inside the repository and in the scratch directories outside it - into something a later reader can act on. It is a policy about *derivation*, not a new source of truth: no digest in this scheme outranks the file it quotes. - `.project-governance/notes/2026-11-16-summarization-policy.md:3`
- [number] The declared corpus is 161 text sources (4.8 MiB) across 14 declared roots: eight inside the repository (the live docs, the framework docs and README, the repository README, the governance folder and its notes, the agent-team folder and its condensed job digest) and six under `C:/tmp` holding the consultation evidence, the profgen design, the diagnostic trees and the fuzzer's CSV. Of those 161, 119 are unique files and 42 are byte-identical mirrors - the counts and sizes `sources.csv` prints. The knowledge in them is real but buried: the register is 1.2 MiB, `WORKING_CONTEXT.md` is 389 KiB, and `C:/tmp/profgen` holds four revisions of one design plus its three verification reports. A reader who asks "what is true now, what was measured, and what is still open" has no entry point short of reading everything. The live `agent-team/jobs/` spool (3.2 MB of event streams) stays outside the corpus on purpose; its condensed `jobs/digest.md` is what gets indexed, so a running job cannot invalidate a digest mid-flight. (An earlier draft of this note said 103 sources at 5.8 MiB, five external roots and 2.6 MiB of indexed transcripts; re-measured against the declared corpus on 2026-11-16, all four numbers were wrong.) - `.project-governance/notes/2026-11-16-summarization-policy.md:9`
- [decision] **Extractive only.** Every line a card or index prints is a line the source wrote, or a field computed from the file itself (size, sha256, row count, heading). `digest_corpus.py` never composes a sentence. A wrong digest is therefore visibly a wrong quotation, not an invention. Semantic synthesis - "what this means" - stays with the lead, written by hand, and must cite the card it came from. - `.project-governance/notes/2026-11-16-summarization-policy.md:38`
- [decision] **Every claim carries a coordinate.** Fact lines are printed as `<quoted passage> - path:line`, where the line is the one the passage starts on; a paragraph is quoted whole, never cut at a wrap. A line that cannot be located is not printed. A source line that itself contains a markdown link is quoted with the link intact - rewriting the target would change the quotation - `.project-governance/notes/2026-11-16-summarization-policy.md:44`
- [decision] so the link resolves against the source's own directory, not against `digests/`; the layer's navigation is the coordinate, never a link inside a quotation. - `.project-governance/notes/2026-11-16-summarization-policy.md:48`

## Decision coverage (verbatim)

### Summarization policy (delivered 2026-11-16) - `.project-governance/notes/2026-11-16-summarization-policy.md:1`

This note defines how the project condenses its own prose - inside the repository and in the
scratch directories outside it - into something a later reader can act on. It is a policy about
*derivation*, not a new source of truth: no digest in this scheme outranks the file it quotes. - `.project-governance/notes/2026-11-16-summarization-policy.md:3`

### The problem it solves - `.project-governance/notes/2026-11-16-summarization-policy.md:7`

The declared corpus is 161 text sources (4.8 MiB) across 14 declared roots: eight inside the
repository (the live docs, the framework docs and README, the repository README, the governance
folder and its notes, the agent-team folder and its condensed job digest) and six under `C:/tmp`
holding the consultation evidence, the profgen design, the diagnostic trees and the fuzzer's CSV.
Of those 161, 119 are unique files and 42 are byte-identical mirrors - the counts and sizes
`sources.csv` prints. The knowledge in them is real but buried: the register is 1.2 MiB,
`WORKING_CONTEXT.md` is 389 KiB, and `C:/tmp/profgen` holds four revisions of one design plus its
three verification reports. A reader who asks "what is true now, what was measured, and what is
still open" has no entry point short of reading everything. The live `agent-team/jobs/` spool
(3.2 MB of event streams) stays outside the corpus on purpose; its condensed `jobs/digest.md` is
what gets indexed, so a running job cannot invalidate a digest mid-flight. (An earlier draft of
this note said 103 sources at 5.8 MiB, five external roots and 2.6 MiB of indexed transcripts;
re-measured against the declared corpus on 2026-11-16, all four numbers were wrong.) - `.project-governance/notes/2026-11-16-summarization-policy.md:9`

### Layers - `.project-governance/notes/2026-11-16-summarization-policy.md:23`

L3 already existed and stays as it is. L1/L2 cover everything L3 does not: the live docs, the
external evidence, the transcripts, and the measurement data. Where the two overlap (governance
notes), `WISDOM.md` remains the authority for *rules* and the card is only an index entry. - `.project-governance/notes/2026-11-16-summarization-policy.md:32`

### Rules - `.project-governance/notes/2026-11-16-summarization-policy.md:36`

1. **Extractive only.** Every line a card or index prints is a line the source wrote, or a field
   computed from the file itself (size, sha256, row count, heading). `digest_corpus.py` never
   composes a sentence. A wrong digest is therefore visibly a wrong quotation, not an invention.
   Semantic synthesis - "what this means" - stays with the lead, written by hand, and must cite
   the card it came from. - `.project-governance/notes/2026-11-16-summarization-policy.md:38`

2. **Every claim carries a coordinate.** Fact lines are printed as `<quoted passage> - path:line`,
   where the line is the one the passage starts on; a paragraph is quoted whole, never cut at a
   wrap. A line that cannot be located is not printed. A source line that itself contains a
   markdown link is quoted with the link intact - rewriting the target would change the quotation - `.project-governance/notes/2026-11-16-summarization-policy.md:44`

   - so the link resolves against the source's own directory, not against `digests/`; the layer's
   navigation is the coordinate, never a link inside a quotation. - `.project-governance/notes/2026-11-16-summarization-policy.md:48`

3. **Derived and rebuildable.** `digests/` is regenerated, never hand-edited, except the
   hand-written `digests/README.md` and any `digests/curated-*.md` the lead adds. `manifest.json`
   records a sha256 for every source and for every derived file, and `check` re-hashes both: it
   exits 1 when a source changed or when a digest was edited, deleted or added by hand, so a
   stale index announces itself before anyone quotes it. - `.project-governance/notes/2026-11-16-summarization-policy.md:51`

4. **Sources are read, never moved.** The policy does not rename, delete, merge or rewrite a
   source. `consolidate` (existing) is the only tool allowed to merge notes, and only on request. - `.project-governance/notes/2026-11-16-summarization-policy.md:57`

5. **Identical content is one source.** A byte-identical copy - a mirror tree, a worktree, a doc
   duplicated under `C:/tmp` - is recorded as an `alias_of` the first path that claimed that
   sha256, and is not summarized twice. This is how copies are *proved* to be copies rather than
   assumed to be. - `.project-governance/notes/2026-11-16-summarization-policy.md:60`

6. **A chronology's facts are read newest-first; its decisions are read whole.** A source above
   `chronology_kb` (the register, `WORKING_CONTEXT.md`, the roadmaps) contributes only its newest
   sections to its gist, headings and key lines, so a superseded reading is not quoted as current.
   Its decision coverage reads the whole source, because an early standing rule is still standing
   and the 2026-11-17 audit recorded rules that the window had lost. `check` reads the same whole
   source, so a card that drops an early rule fails even when that rule is outside the facts window. - `.project-governance/notes/2026-11-16-summarization-policy.md:65`

7. **Transcripts are indexed, not summarized.** An agent job's `result.txt` is an event stream; if
   one enters the corpus its card keeps the first line, the state and the size. The live job spool
   is excluded from the scope because it changes while a job runs; the condensed
   `agent-team/jobs/digest.md` is indexed instead, and the durable lesson belongs in the register. - `.project-governance/notes/2026-11-16-summarization-policy.md:72`

8. **Data files are counted, not interpreted.** A `rows.csv` or `rows.jsonl` card states the record
   count and the column names. Any number that matters must already have been written into a
   report; the policy will not compute a statistic and let it look measured. - `.project-governance/notes/2026-11-16-summarization-policy.md:77`

9. **External roots are optional and purgeable; in-repository sources are not.** `C:/tmp` is
   scratch by owner ruling, so an external root that is absent - or an external file that is new,
   changed or gone since the last build - is a warning, never a failure. A declared repository
   root that is missing stops `build` (exit 2) instead of producing a smaller digest that reads
   as complete, and a missing or changed in-repository source makes `check` exit 1, because that
   is a lost or unrecorded record. - `.project-governance/notes/2026-11-16-summarization-policy.md:81`

10. **No secret leaves its file.** A line matching a credential pattern (password, secret, token,
    key assignment) is not copied into a digest; the card prints `[redacted]` with the coordinate.
    The value is the rest of its line, so a spaced credential leaves no fragment behind, and the
    separator matches within one line only, so `password:` at the end of a line does not redact the
    heading below it. A placeholder (`<token>`, `${VAR}`, `…`) is an example and survives. - `.project-governance/notes/2026-11-16-summarization-policy.md:88`

11. **Live and dated are different words.** A card is `live` (states what is true now), `dated`
    (a measurement, baseline or report whose numbers belong to its own tree), `mirror`,
    `transcript`, `data` or `external`. Only `live` cards may be quoted in the present tense.
    The register's own rule - a track is recorded once, in one place - is what keeps `dated`
    honest. - `.project-governance/notes/2026-11-16-summarization-policy.md:94`

12. **A decision is quoted even when no heading announces it.** Every line is scanned against a
    declared vocabulary (English whole words and phrases such as `ruling`, `deliberately refused`,
    `owner-gated`, `do not re-open`, `no commit`, plus withdrawal and correction words such as
    `withdrawn`, `refuted`, `superseded`, `corrected`, plus directives that state a requirement
    without announcing a decision: `must`, `shall`, `required`, `prohibited`, `not permitted`;
    Arabic words such as `قرار`, `مرفوض`, `مؤجل`, `بقرار المالك`, `لا يُطبَّق`, plus `مسحوب`,
    `منقوض`, `مستبدل`, `تصحيح` and the directives `يجب`, `يلزم`, `ممنوع`, `لا يجوز`, compared with
    the harakat U+064B-U+0652 stripped and with the usual attached proclitics allowed). A matching
    line is quoted as its enclosing passage whole - a list item with its wrapped continuation
    lines, a table row, a prose paragraph from its first line to its last, a heading - so a
    paragraph is never cut at a sentence or a semicolon. Three rules then decide a section, and
    the first two do not need the vocabulary: - `.project-governance/notes/2026-11-16-summarization-policy.md:100`

    * Every list item is quoted wherever it sits, inside a section or before the first heading.
      The owner's numbered work order, a three-line security rule and a defensive-networking
      bullet each carry their ruling in the item itself, and the 2026-11-17 audit recorded one
      lost item per shape because no line of it matched a word.
    * A section with at most three body passages is quoted whole. A two-paragraph "Common
      position" and a one-paragraph "First step" state a decision without ever using the word;
      four ordinary paragraphs carry no ruling and stay out, and a longer unmarked section
      contributes its list items and the paragraph that closes it.
    * A section is decision-bearing when its heading matches or any line of its body matches; it
      then contributes its heading, every list item, every table row, every prose paragraph and
      any fenced code block that carries a marker. Quoting every paragraph, not only the
      section's first, is what keeps a condition, a boundary or a withdrawn reading stated in a
      later paragraph. - `.project-governance/notes/2026-11-16-summarization-policy.md:113`

    A section is a heading at any level, one to six, not only a level 1-2 heading; a passage
    belongs to the innermost heading that encloses it, so a `###` subsection owns its lines once
    instead of repeating them under its `##` parent, and text before the first heading is a
    preamble section. A horizontal rule (`---`, `***`, `___`) is a separator rather than a
    paragraph and contributes nothing: counting it as prose made a three-line section look five
    passages long and defeated the short-section rule. Each card carries
    `## Decision coverage (verbatim)` with the true coordinate
    of every quotation, and a `## Coverage` table that lists every section of a source that quotes
    anything - a section that contributed zero lines included - with its quoted-line count and
    the declared per-file cap (`per-file cap: 577 quoted decision lines`). - `.project-governance/notes/2026-11-16-summarization-policy.md:127`

    A credential value never leaves its source: `password=…`, `token: …` and
    `Authorization: <credential>` are redacted before quoting, while a protocol example that names
    an authentication scheme (`Authorization: Bearer`, `Authorization: Bearer <token>`) keeps the
    scheme, since the scheme is vocabulary a document must be able to quote and only the value is
    a secret. - `.project-governance/notes/2026-11-16-summarization-policy.md:138`

    The cap is spent in rounds: each section that contributes a passage is considered once per
    round for its strongest remaining passage while budget remains. A passage that does not fit
    is dropped whole and the next in that section is tried in the same round. This spreads the
    budget across sections but cannot guarantee that every section or ruling fits.
    The omitted body-line count is printed as `omitted by cap: N`. The first 24 dropped marker
    passage coordinates appear as `omitted markers: :<line>, …`; `(+N more)` counts any additional
    coordinates not printed. This exposes omissions, not their decision content. The cap is sized
    by measurement: 577 is the largest decision body-line need among the ten sources of the
    2026-11-17 semantic audit measured over each whole source, so at 577 none of those ten drops
    a body line; a larger source still prints what its cap dropped. A cap that drops nothing
    on a fixture does not establish semantic completeness or satisfy the owner's
    no-critical-decision-loss criterion - that is decided by an independent audit of the quoted
    content, not by phrase presence, hashes or green tests. `check` exits 1 with
    `decision marker unquoted: <path>:<line>` when a marker line has
    no quoted passage and the cap did not drop it. That is a structural coverage check, not proof
    that every decision or qualifier survived (rule 11's separation still holds). - `.project-governance/notes/2026-11-16-summarization-policy.md:144`

### Scope - `.project-governance/notes/2026-11-16-summarization-policy.md:161`

`digests/scope.json` is the declared corpus: repository docs, framework docs, governance, the
agent-team folder and its job digest, and the external roots. It lists each root with its role,
extensions and - where a subtree must stay out - its own `exclude_dirs` (`agent-team` excludes
`jobs`, the live spool), next to the global exclusions (`target/`, `.git/`, `node_modules/`,
`__pycache__/`). Adding a corpus is a one-line edit to that file; the scope is a decision, so it
is versioned rather than implicit in a glob. - `.project-governance/notes/2026-11-16-summarization-policy.md:163`

### Refresh triggers - `.project-governance/notes/2026-11-16-summarization-policy.md:170`

- after a track closes (new register section, new note, new external evidence); - `.project-governance/notes/2026-11-16-summarization-policy.md:172`

- after a measurement round lands any file outside the tree; - `.project-governance/notes/2026-11-16-summarization-policy.md:173`

- on request, and at the start of any cycle that must cite past work. - `.project-governance/notes/2026-11-16-summarization-policy.md:174`

`python .project-governance/tools/digest_corpus.py check` is the cheap read that says whether the
digests still describe the tree. `build` is idempotent: same sources, same bytes, same output. - `.project-governance/notes/2026-11-16-summarization-policy.md:176`

### What this policy refuses - `.project-governance/notes/2026-11-16-summarization-policy.md:179`

- It refuses to summarize code: a source file's meaning is its behaviour and its tests, and a
  prose digest of it would be a claim no gate checks. - `.project-governance/notes/2026-11-16-summarization-policy.md:181`

- It refuses an LLM-written summary as a source of record. A model may *help* a hand-written
  synthesis, but that synthesis cites cards, and the cards quote sources. - `.project-governance/notes/2026-11-16-summarization-policy.md:183`

- It refuses to make the digest a gate on content. `check` fails on staleness, never on the
  opinion a document holds. - `.project-governance/notes/2026-11-16-summarization-policy.md:185`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Summarization policy (delivered 2026-11-16) | 1 | 3 |
| The problem it solves | 7 | 13 |
| Layers | 23 | 3 |
| Rules | 36 | 107 |
| Scope | 161 | 6 |
| Refresh triggers | 170 | 5 |
| What this policy refuses | 179 | 6 |

per-file cap: 577 quoted decision lines

