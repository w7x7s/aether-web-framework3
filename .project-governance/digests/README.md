# digests/ - the reading entry point for this project's prose

Four generated files and one hand-written page. Everything here is derived from sources
elsewhere; the policy is `../notes/2026-11-16-summarization-policy.md`, and nothing here
outranks the file it quotes.

| file | answers | written by |
|---|---|---|
| `INDEX.md` | what exists, how big, how fresh, and whether it is live, dated, external or a copy | `build` |
| `FACTS.md` | the passages that carry a number, a decision or a verdict, with `path:line` | `build` |
| `SECTIONS.md` | what is open, what was decided, what runs now - quoted in place | `build` |
| `sources.csv` | the same index as data, for a script or a spreadsheet | `build` |
| `cards/` | one card per prose source: gist, headings, key lines where the source has them, decision coverage | `build` |
| `README.md` | this page | hand-written |
| `scope.json` | the declared corpus: roots, roles, extensions | hand-written |

## Commands

```bash
python -B .project-governance/tools/digest_corpus.py build     # regenerate everything
python -B .project-governance/tools/digest_corpus.py check     # stale? exit 1 if so
```

`check` exits 0 when the digests describe the tree as it is, 1 when a source changed, appeared
or disappeared inside the repository or when a generated file no longer matches the sha256 in
`manifest.json`, and 2 when the scope or manifest itself is unusable. A missing external root
(`C:/tmp`) is a warning, because scratch is purgeable by ruling.

## Links inside quotations

A quotation prints the source's own characters, and a source line may itself contain a markdown
link written for the source's directory (`framework/README.md` links `docs/ARCHITECTURE.md`,
meaning `framework/docs/ARCHITECTURE.md`). Quoted into a file here, that link resolves against
`digests/` and does not point where its source meant; this layer does not rewrite it, because
rewriting the target would change the quotation. The layer's own navigation is the card table in
`INDEX.md` and the `path:line` coordinate printed after every quotation; a link inside a
quotation is text of the source, not a link of this layer.

## Decision coverage

A card must carry the rulings its source states, not only the ones under a heading that mentions
them. Every card quotes, in `## Decision coverage (verbatim)`, each passage whose line matches the
decision vocabulary (English and Arabic, harakat-insensitive) - a bullet with its continuation
lines, a table row, a prose paragraph whole (including one whose bold lead sentence carries the
vocabulary), a heading - together with the true `path:line`, so a decision inside an ordinary
section cannot disappear. A paragraph is never cut at a sentence or a semicolon. Two rules then
apply without any vocabulary at all. Every list item is quoted wherever it sits, because a work
order or a three-line security rule carries its decision in the item. A section with at most three
body passages is quoted whole, because a two-paragraph "Common position" or a one-paragraph "First
step" states a decision without using the word; four ordinary paragraphs stay out, and a longer
unmarked section contributes its list items and the paragraph that closes it. A section is a
heading at any level (one to six):
a passage belongs to the innermost heading that encloses it, so a `###` subsection owns its lines
once, and text before the first heading is a preamble section. A horizontal rule is a separator,
not a paragraph. A decision-bearing section also contributes every list item, every table row and
every prose paragraph, and any fenced code block whose line carries a marker. Decision coverage
reads the whole file, even for a chronology whose facts and gist are read newest-first: a standing
rule that sits early in a long source is still a standing rule, so only the facts window is
chronological. A `#` line inside a fenced block is code, not a heading, so it cannot move the
window. The `## Coverage` table lists every section of a source that quotes anything, including
one that contributed zero lines, and prints
the per-file cap (577 quoted decision body lines). The cap is
spent in rounds, considering one passage per contributing section per round while budget
remains; it does not guarantee every section fits. A passage that does not fit is dropped whole;
`omitted by cap: N` counts omitted body lines. The first 24 dropped marker passage coordinates
appear in `omitted markers: :<line>, …`, followed by `(+N more)` when further coordinates are
omitted. This is navigation to missing content, not preservation of that content. The cap is sized
by measurement: 577 is the largest decision body-line need among the ten sources of the 2026-11-17
semantic audit measured over each whole source, so none of those ten drops a body line; a larger
source still declares what its cap dropped. A cap that drops nothing does not prove semantic
completeness. Acceptance against the owner's no-critical-decision-loss criterion is decided by an
independent audit of the quoted content, not by this README or by green checks.

A credential value is the rest of its line: a spaced value leaves no fragment behind, and
redaction never reaches past a newline. A placeholder - `<token>`, `${VAR}`, an ellipsis - is preserved, and
redacting an already-redacted line leaves it unchanged. A protocol example that names an
authentication scheme - `Authorization: Bearer`, `Authorization: Bearer <token>` - keeps the scheme;
only the value after it is a secret.

`check` reads that block back: it exits 1 and prints
`decision marker unquoted: <path>:<line> <line>` when a marker line has no quoted passage and the
cap did not drop it. The full rule is policy rule 12 in
`../notes/2026-11-16-summarization-policy.md`.

## Reading order

1. `WISDOM.md` for the standing rules and the newest governance lessons - it is the authority
   for rules, not this folder.
2. `digests/SECTIONS.md` to see what is open and what was decided, with coordinates.
3. `digests/INDEX.md` to find the document that covers a subject.
4. `digests/FACTS.md` when a number needs a source, or two sources disagree.
5. The source itself. A card is a door, not a replacement.

## Adding a corpus

Add a root to `scope.json` (`role`, `path`, `exts`, optional `recursive: false`, optional
`exclude_dirs` for a subtree that must stay out) and rebuild. Absolute paths are treated as
external: purgeable, and an external file that is new, changed or gone is a warning rather than a
failure - the card keeps the last recorded hash. A declared in-repo root that disappears stops
`build` with exit 2 instead of yielding a smaller digest that reads as complete. Do not add source
code - the policy refuses to summarize code, because a prose digest of behaviour is a claim no
gate checks.

## What this folder must never become

- A place to write conclusions. The lead's synthesis belongs in a note, and it cites cards.
- A gate on content. `check` fails on staleness only - a changed source, an edited digest, or a
  decision line its card fails to quote - never on an opinion a document holds.
- A second `WISDOM.md`. Governance rules stay there; this folder indexes everything else.
