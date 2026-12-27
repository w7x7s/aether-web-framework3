# 2026-11-13 — Documentation language pass (Arabic and English prose)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-11-13-doc-language-report.md`
- role: governance-notes / kind: markdown / status: dated
- size: 7.4 KiB, 104 line(s), sha256 `34f1c53454c3`
- modified: 2026-11-13

## Gist (first paragraph, verbatim)

- Scope: `README.md`, `framework/README.md`, `docs/*.md`, `framework/docs/*.md`. Four defect classes only: untranslated English fragment in Arabic prose; broken Arabic wording or punctuation that misreads; one concept named two ways in one document; a cross-reference that resolves to nothing. No number, count sentence, test name, code path or `file.rs:line` citation was changed; no paragraph was restyled, shortened or re-wrapped; every file's CRLF endings are intact. - `.project-governance/notes/2026-11-13-doc-language-report.md:3`

## Headings

- # 2026-11-13 — Documentation language pass (Arabic and English prose)
- ## Files edited (8)
- ### `docs/00_framework_specification_ar.md`
- ### `docs/00_framework_specification_en.md`
- ### `docs/04_security_and_rfc9112.md`
- ### `docs/05_request_context_and_memory.md`
- ### `docs/06_middleware_and_performance.md`
- ### `docs/07_limits_and_dos_mitigation.md`
- ### `docs/09_api_reference.md`
- ### `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md`
- ## Not edited (deliberate)
- ## Outcomes and residual risk

## Key lines (verbatim)

- [decision] `framework/docs/PRODUCTION_READINESS_REPORT.md:1674-1675` — the owner's ruling quoted verbatim. - `.project-governance/notes/2026-11-13-doc-language-report.md:92`

## Decision coverage (verbatim)

### 2026-11-13 — Documentation language pass (Arabic and English prose) - `.project-governance/notes/2026-11-13-doc-language-report.md:1`

Scope: `README.md`, `framework/README.md`, `docs/*.md`, `framework/docs/*.md`. Four defect classes
only: untranslated English fragment in Arabic prose; broken Arabic wording or punctuation that
misreads; one concept named two ways in one document; a cross-reference that resolves to nothing.
No number, count sentence, test name, code path or `file.rs:line` citation was changed; no paragraph
was restyled, shortened or re-wrapped; every file's CRLF endings are intact. - `.project-governance/notes/2026-11-13-doc-language-report.md:3`

Method was static: full reads of the Arabic documents, a link/anchor resolver over all 23 in-scope
files, and greps for Persian letterforms, mixed punctuation and known wrong words. No build, test or
gate run. `cite_check.py` was executed (read-only) after the edits: **123 citations in 17 live
documents, 86 distinct spans, 0 findings**. - `.project-governance/notes/2026-11-13-doc-language-report.md:9`

### `docs/00_framework_specification_ar.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:16`

- **Class 4** — TOC entry 8 linked to `#8-منظومة-البرمجيات-الوسيطة-cors-ترويسات-الأمان-وتتبع-الطلبات`;
  no such heading exists (the heading is `## 8. منظومة البرمجيات الوسيطة (Middleware)`). Retargeted
  to `#8-منظومة-البرمجيات-الوسيطة-middleware`. - `.project-governance/notes/2026-11-13-doc-language-report.md:17`

- **Class 2** (line 199) — `أصناف العدّاد` → `أصناف التعداد`: `AetherError` variants are تعداد (enum),
  not a counter. - `.project-governance/notes/2026-11-13-doc-language-report.md:20`

### `docs/00_framework_specification_en.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:23`

- **Class 4** — TOC entry 8 linked to `#8-middleware-subsystems-cors-security-headers-tracing-logger`;
  the heading is `## 8. Middleware Subsystems`. Retargeted to `#8-middleware-subsystems`. - `.project-governance/notes/2026-11-13-doc-language-report.md:24`

### `docs/04_security_and_rfc9112.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:27`

- **Class 2** (line 17) — `وجود كلا الترويستين` → `وجود كلا الترويسَتين` (dual of ترويسة). - `.project-governance/notes/2026-11-13-doc-language-report.md:28`

### `docs/05_request_context_and_memory.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:30`

- **Class 2** (line 88) — `كلها يتفويض إلى جسم واحد` → `كلها تُفوِّض إلى جسم واحد` (`كلها` takes a
  feminine plural verb; `يتفوّض` was not a word here). - `.project-governance/notes/2026-11-13-doc-language-report.md:31`

### `docs/06_middleware_and_performance.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:34`

- **Class 2** (line 10) — `بين 6 إلى 25 ميكروثانية` → `بين 6 و25 ميكروثانية` (`بين` pairs with و).
  The digits `1,635`, `6`, `25` and `~10ms` are untouched. - `.project-governance/notes/2026-11-13-doc-language-report.md:35`

- **Class 2** (line 22) — `الوسيطة \`true\` تضيف` → `القيمة \`true\` تضيف`: `true` is the argument of
  `enable_request_logging`, not a middleware. - `.project-governance/notes/2026-11-13-doc-language-report.md:37`

### `docs/07_limits_and_dos_mitigation.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:40`

- **Class 2** (line 78) — `جسم التدفقة المتوقفة` → `جسم التدفّق المتوقف` (masculine agreement; the
  document elsewhere writes `تدفقات`, `كل تدفق`). - `.project-governance/notes/2026-11-13-doc-language-report.md:41`

### `docs/09_api_reference.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:44`

- **Class 2** (line 420) — `100 تدفقة HTTP/2` → `100 تدفّق HTTP/2`, matching `أقصى عدد تدفقات HTTP/2`
  at line 393 for the same `max_concurrent_streams` field. - `.project-governance/notes/2026-11-13-doc-language-report.md:45`

### `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md` - `.project-governance/notes/2026-11-13-doc-language-report.md:48`

- **Class 4** — 12 of the 17 TOC anchors did not resolve, because headings carry backticked names
  (`\`AetherApp\``, `\`RequestArena\``, …) and the real slugs are longer. Entries 3–15 were retargeted
  to their headings' slugs. Entry 16 was labelled "production blueprint" but pointed at §18, while
  §16 (template engines) and §19 (HTTP/2) had no entry at all; the table now runs 1–19 with
  16 = template engines, 17 = production blueprint, 18 = TLS, 19 = HTTP/2. - `.project-governance/notes/2026-11-13-doc-language-report.md:49`

- **Class 2** (line 70) — `تبعتي runtime وdependency` → `تبعيّتَي runtime وdependency` (dual, the
  sentence continues with `مصادرهما`). - `.project-governance/notes/2026-11-13-doc-language-report.md:54`

- **Class 2** (line 470) — `والبایتات` → `والبايتات` (Persian yeh U+06CC inside an Arabic word; the
  only occurrence in the repository's prose). - `.project-governance/notes/2026-11-13-doc-language-report.md:56`

- **Class 1 + 2** (line 602) — `التعطيل compression غير مدعوم بعد.` → `الضغط (permessage-deflate) غير
  مدعوم بعد.` An English common noun was left inside Arabic prose and `التعطيل` does not fit the
  claim; the sentence now states what `framework/README.md:49` and `websocket/src/lib.rs:7` state. - `.project-governance/notes/2026-11-13-doc-language-report.md:58`

- **Class 2** (line 668) — `لكن الوسطاء المُنشأ يستمر` → `لكن الوسيط المُنشأ يستمر` (singular verb,
  singular subject; a spawned middleware keeps running). - `.project-governance/notes/2026-11-13-doc-language-report.md:61`

- **Class 2** (lines 1034, 1044) — `المائدة` → `المجموعة`: "table" had been rendered as a dining
  table. `TlsCertSet` is a set, and the feminine agreement (`كاملةً`) stays correct. - `.project-governance/notes/2026-11-13-doc-language-report.md:63`

- **Class 2** (lines 1100, 1109) — `البادية` → `البادئة` ("desert"), i.e. the connection preface,
  matching `بادئة HTTP/2` at line 1090 for the same thing. - `.project-governance/notes/2026-11-13-doc-language-report.md:65`

- **Class 2** (line 1102) — `ويستفرّط` → `ويُصرِّف` (drains; the same sentence speaks of
  `ميزانية التصريف`). - `.project-governance/notes/2026-11-13-doc-language-report.md:67`

- **Class 2** (line 1113) — `كل شيء مُخمَّد` → `كل شيء مُخزَّن`: "extinguished" against a sentence that
  says bodies are read whole before the handler. - `.project-governance/notes/2026-11-13-doc-language-report.md:69`

### Not edited (deliberate) - `.project-governance/notes/2026-11-13-doc-language-report.md:72`

- `README.md:20-34` — the 15-line opening count sentence, including the mis-joined
  "; and thirty-one tests for a signed cookie". Pinned by the `counts` gate; reported, not touched. - `.project-governance/notes/2026-11-13-doc-language-report.md:74`

- `docs/06_middleware_and_performance.md:10,12` — `~1,635 RPS` and `~10ms` kept: performance figures,
  only the connector between them was corrected. - `.project-governance/notes/2026-11-13-doc-language-report.md:76`

- `docs/10_competitive_engineering_report_ar.md:40-45` — the RPS / p99 / RAM comparison table is an
  unmeasured performance claim; numbers untouched. - `.project-governance/notes/2026-11-13-doc-language-report.md:78`

- `framework/README.md:68,71-72` — "73 checked-in raw-socket … and 49 HTTP/2 wire tests (… on
  2026-10-30)" versus `108` and `90` in the same file at line 439. Stale counts; the `counts` pin
  matches only the line-439 phrasing, and no number may be changed here. - `.project-governance/notes/2026-11-13-doc-language-report.md:80`

- `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md:662-663` — the dated recount trail ("then 86 on
  2026-11-06") against root `README.md`'s 90. Historical record. - `.project-governance/notes/2026-11-13-doc-language-report.md:83`

- `framework/docs/DEPLOYMENT.md:150` and `FULL_FRAMEWORK_DOCUMENTATION_AR.md:1065` say **25** TLS unit
  tests (15 revocation); `FEATURE_COMPLETENESS_MATRIX.md:161` says **26**. A numeric disagreement for
  the owner to measure, not a wording fix. - `.project-governance/notes/2026-11-13-doc-language-report.md:85`

- `framework/docs/AETHER_CORE_CAPABILITIES.md:59` and `GETTING_STARTED_AR.md:407` — "100,000 idle
  sockets in <45 MB RAM". Unmeasured capacity claim. - `.project-governance/notes/2026-11-13-doc-language-report.md:88`

- `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:213` — "every row of §11's table" names no document;
  §11 exists only in `PRODUCTION_READINESS_REPORT.md`. The sentence is a dated re-run record. - `.project-governance/notes/2026-11-13-doc-language-report.md:90`

- `framework/docs/PRODUCTION_READINESS_REPORT.md:1674-1675` — the owner's ruling quoted verbatim. - `.project-governance/notes/2026-11-13-doc-language-report.md:92`

- Snapshot documents, read but not opened for edits: `framework/docs/{ACTIX_FAIR_COMPARISON,
  BASELINE_MEASUREMENTS, BENCHMARKS, CONSOLIDATED_FINAL_REPORT, FINAL_REPORT}.md` and
  `framework/docs/perf-baseline/*`. - `.project-governance/notes/2026-11-13-doc-language-report.md:93`

### Outcomes and residual risk - `.project-governance/notes/2026-11-13-doc-language-report.md:97`

No untranslated-English fragment, duplicate concept name or dead cross-reference was found in the
remaining in-scope documents beyond the ones listed. `ERROR_HANDLING_GUIDE_AR.md` and
`GETTING_STARTED_AR.md` TOCs resolve through explicit `<a name>` anchors, which a naive anchor
check flags as false positives. Because no gate ladder was run, the `counts` and `evidence` gates
were not re-executed; the edits avoid their corpora (no pinned document, no number, no new path, no
new backticked span), and `cite_check.py` returned 0 findings on the edited tree. - `.project-governance/notes/2026-11-13-doc-language-report.md:99`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| 2026-11-13 — Documentation language pass (Arabic and English prose) | 1 | 9 |
| Files edited (8) | 14 | 0 |
| `docs/00_framework_specification_ar.md` | 16 | 5 |
| `docs/00_framework_specification_en.md` | 23 | 2 |
| `docs/04_security_and_rfc9112.md` | 27 | 1 |
| `docs/05_request_context_and_memory.md` | 30 | 2 |
| `docs/06_middleware_and_performance.md` | 34 | 4 |
| `docs/07_limits_and_dos_mitigation.md` | 40 | 2 |
| `docs/09_api_reference.md` | 44 | 2 |
| `framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md` | 48 | 22 |
| Not edited (deliberate) | 72 | 22 |
| Outcomes and residual risk | 97 | 6 |

per-file cap: 577 quoted decision lines

