#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Do the `path:line` citations in the docs still hold the code they name?

Track 80 measured this repository's human-facing documents against its own source tree: 61 citations
in 10 of the 14 files under `docs/` pointed at 40 distinct spans of Rust, and roughly a quarter of them
no longer held what the prose claimed - a `trie.rs:84` that is a closing brace, an `app.rs:1946-1950`
that is a different branch of the same loop, a `parser.rs:262` inside `parse_head_into` where the
prose names `parse_request_incremental`. A reader with the file open cannot tell those from correct
ones, and nothing in the gate ladder noticed.

This file is the check that notices. It reads every citation in `docs/**/*.md`,
`framework/docs/**/*.md` and both READMEs, resolves the file, requires the span to be inside the
file, and then requires the span's first line - and, when the span is a range, its last line too -
to match a regular expression pinned to that exact span, holding something the surrounding prose
names. A citation that resolves to an unpinned span fails too, so a coordinate may not be edited in
the docs without a human deciding what the span is supposed to contain - the pin table is the review
record. After track 80's sweep of the root set: 66 citations over 45 spans, and 36 of the original
coordinates replaced with the span their sentence describes (8 of the 14 documents).

Track 92 extended the sweep to the teaching set under `framework/docs/`: 27 citations over 24
spans, 21 of them spans the root set never cited; 10 coordinates were corrected, and a
comma-separated pair (`error.rs:33,37`) rewritten as two citations the parser can read. Track 98c
taught the CSRF layer in `docs/04` and `docs/09` and pinned the five spans those sections name.
Track 104 made the production readiness report a live document — it had carried the snapshot marker
while later tracks edited its maintained sections — so the census is 106 citations over 71 distinct
spans in 16 live documents.
Track 109 brought both READMEs inside that set. They are the repository's first sentence and they
state its loudest claims (the suite totals, the crate count, `AetherApp::enable_h2c`,
`AetherApp::openapi_spec`) while sitting outside every gate, so the one page a reader is certain to
open was the one page nothing checked. They carry no coordinate, which is why the citation census did
not move; the corpus did - 27 live documents plus the 8 dated records below. `docs/*.md` became
`docs/**/*.md` in the same pass so that a document added under a future `docs/` subdirectory cannot
join one gate's set and stay invisible to the other's, and `evidence_check.py` reads the identical
list (a test asserts the two constants agree).

A dated record is the one legitimate exception. It states the tree as it stood on its date, so its
coordinates cannot be re-checked against today's source, and "fixing" them would falsify the
record. Such a document must be named in `SNAPSHOTS` *and* carry

    <!-- cite-check: snapshot 2026-10-18 -->

as its first line (after any BOM). Both halves are required so that exemption is a reviewed edit:
a listed document without its marker fails, a marker whose date disagrees with the list fails, and
a document that is not listed may not carry the marker at all. The eight current snapshots hold 49
further citations, reported separately and never validated.

Two citation forms exist and both are read:

    `framework/http/src/parser.rs:647`      a file and a line (or an `a-b` / `a–b` range)
    `:664`                                  a bare line, inherited from the file named
                                            earlier on the same line

Bare coordinates are inherited per line only. A bare `:NNN` on a line that names no file is a
finding rather than a guess, because guessing is how a citation silently comes to point at the
wrong file. Write the file explicitly when the line also names a different one - the inheritance
follows the *last* file token on the line, not the one the sentence is about.

The pin table is keyed by the *resolved* path plus the span, so a doc may write the short form
(`app.rs:1771`) or the full one and both are checked against the same pin. A multi-line pin states
what the span's first line and its last line must say, so an insertion anywhere above the span fails
(the first line moves) and an insertion *inside* it fails too (the last line moves): this
repository's "re-derive both ends" rule, mechanised. A single-line pin states its one line.

Run it from anywhere:

    python -B .project-governance/tools/cite_check.py
    python -B .project-governance/tools/cite_check.py --list      # print the whole census

Exit status is 0 only when every live citation resolves in bounds, is pinned, and matches its
anchor.
"""
from __future__ import annotations

import argparse
import os
import re
import sys
from collections import defaultdict
from pathlib import Path
from typing import NamedTuple

REPO_ROOT = Path(__file__).resolve().parents[2]
# Track 109: `docs/**/*.md` so a future subdirectory cannot join one gate's corpus and not the
# other's, and both READMEs, which state the framework's loudest numbers while no gate read them.
# `evidence_check.DOC_GLOBS` must stay identical - a test asserts it.
DOC_GLOBS = ("docs/**/*.md", "framework/docs/**/*.md", "README.md", "framework/README.md")

# `target/` and `.git/` make a basename index slow and can hold generated duplicates of a source
# file, which would turn every short citation into an ambiguity.
SKIP_DIRS = {".git", ".hg", ".svn", "target", "node_modules", "__pycache__", ".venv", "venv"}

FILE_TOKEN = r"[A-Za-z0-9_./-]+\.(?:rs|toml|md|json|jsonl|py)"
ATTACHED = re.compile(rf"`({FILE_TOKEN}):(\d+)(?:[-–](\d+))?`")
BARE = re.compile(r"`(?::(\d+)(?:[-–](\d+))?)`")

# A dated record states the tree as it stood on its date, so its coordinates cannot be re-checked
# against today's source: the code moved on precisely because the record is history. Exempting such
# a document requires naming it here *and* carrying the marker below, because the alternative - a
# document declaring itself exempt - is how a live document would quietly stop being checked.
SNAPSHOT_MARKER = re.compile(
    r"^<!--\s*cite-check:\s*snapshot\s+(\d{4}-\d{2}-\d{2})\s*-->\s*$", re.M
)

SNAPSHOTS: dict[str, str] = {
    "framework/docs/ACTIX_FAIR_COMPARISON.md": "2026-10-18",
    "framework/docs/BASELINE_MEASUREMENTS.md": "2026-10-18",
    "framework/docs/BENCHMARKS.md": "2026-10-18",
    "framework/docs/CONSOLIDATED_FINAL_REPORT.md": "2026-10-18",
    "framework/docs/FINAL_REPORT.md": "2026-10-18",
    "framework/docs/perf-baseline/BASELINE-2026-10-19.md": "2026-10-19",
    "framework/docs/perf-baseline/BASELINE-2026-10-20-SCHED-ROTATION.md": "2026-10-20",
    "framework/docs/perf-baseline/lock-split-2026-10-20/SUMMARY.md": "2026-10-20",
}

# (resolved path, first line, last line) -> what those two lines must still say.
#
# A single-line citation pins one regex, matched at that line. A multi-line citation pins a
# pair - the first line and the last line - and both must match. Pinning both ends is the
# mechanical form of this repository's "re-derive both ends" rule: the first version pinned one
# line inside the span, so an edit *inside* it moved the span's end while the check stayed green
# and the reader's last line was someone else's code. A pin is either a str (single line) or a
# 2-tuple (multi-line); `check` refuses the mismatch rather than letting a span go half-checked.
#
# Where the pinned line is too generic on its own (a lone `}` or `loop {`), the coordinate in the
# key supplies the specificity and the regex only has to detect that line moving. Weaker ends are
# called out in their comment.
PINS: dict[tuple[str, int, int], str | tuple[str, str]] = {
    # docs/00 - the incremental parser's entry point.
    ("framework/http/src/parser.rs", 611, 611): r"pub fn parse_request_incremental",
    # docs/00 - where the connection loop calls that parser.
    ("framework/aether/src/app.rs", 2592, 2592): r"let parse_result = match aether_http::parser::parse_request_incremental\(",
    # docs/00, docs/07 - read timeout while a request is under way, keep-alive timeout when idle.
    ("framework/aether/src/app.rs", 2998, 3008): (
        r"let read_limit = if recv_started\.is_some\(\) \|\| !served_any \{",
        r"stream\.read\(&mut temp_buf\),$",
    ),
    # docs/00, docs/03 - the method-to-bit table that makes the node bitmask possible.
    ("framework/http/src/method.rs", 25, 43): (r"pub const fn bit\(self\) -> u8 \{", r"^ {4}\}$"),
    # docs/00, docs/03 - O(1) allowed-method test against that bitmask.
    ("framework/router/src/node.rs", 42, 44): (
        r"pub fn supports_method\(&self, method: Method\) -> bool \{",
        r"^ {4}\}$",
    ),
    # docs/00, docs/04 - the error enum the status mapping is exhaustive over.
    ("framework/core/src/error.rs", 5, 16): (r"pub enum AetherError \{", r"Custom\(String\),$"),
    # docs/00 - the 431/413/400 arm of the parse-error response.
    ("framework/aether/src/app.rs", 2959, 2963): (
        r"let mut err_res = match err \{",
        r"^ {32}\};$",
    ),
    # docs/00 - the close decision that follows it.
    ("framework/aether/src/app.rs", 2964, 2964): r"err_res\.headers\.push\(\(\"Connection\", \"close\"",
    # docs/00 - the handler-timeout arm: abort the task, answer 504, close.
    ("framework/aether/src/serve.rs", 943, 948): (
        r"^ {12}None => \{$",
        r"^ {12}\}$",
    ),
    # docs/00, docs/03 - route-segment classification in the trie.
    ("framework/router/src/trie.rs", 126, 126): r"seg\.starts_with\('\{'\) && seg\.ends_with\('\}'\)",
    # docs/02 - the buffer that shrinks back after an oversized request.
    ("framework/aether/src/app.rs", 2876, 2880): (
        r"^ {32}if conn_buf\.is_empty\(\)$",
        r"^ {32}\}$",
    ),
    # docs/02 - the charge a connection's buffer carries.
    ("framework/aether/src/app.rs", 3835, 3837): (
        r"fn conn_buffer_charge\(buf: &BytesMut\) -> u64 \{",
        r"^\}$",
    ),
    # docs/02 - the prototype worker loop's arena sizing.
    ("framework/runtime/src/worker.rs", 24, 24): r"RequestArena::with_capacity\(4096\)",
    # docs/02 - the banner marking the runtime crate's loop as not the serve path.
    ("framework/runtime/src/lib.rs", 3, 11): (
        r"//! Legacy prototype connection loop",
        r"//! `aether` crate's `AetherApp`\. Do not treat it as supported API\.$",
    ),
    # docs/02 - the parse loop's head and its call into the incremental parser, which the §3
    # excerpt reproduces with the request body and the error reasons deleted.
    ("framework/aether/src/app.rs", 2391, 2597): (
        r"^ {20}loop \{$",
        r"Ok\(Some\(\(req, owned_body, consumed\)\)\) => \{$",
    ),
    # docs/02 - where that loop hands its buffer forward by exactly the consumed bytes. The
    # indentation is part of the pin: the file holds a second, nested `split_to(consumed)`, and a
    # generic pin silently followed the wrong one when an insertion above shifted both.
    ("framework/aether/src/app.rs", 2867, 2867): r"^ {32}let _ = conn_buf\.split_to\(consumed\);$",
    # docs/02 - the `Ok(None)` arm the excerpt shows as the partial-request break.
    ("framework/aether/src/app.rs", 2907, 2907): r"^ {28}Ok\(None\) => \{$",
    # docs/02 - the `Err` arm the excerpt shows as 431 / 413 / 400 then close.
    ("framework/aether/src/app.rs", 2958, 2958): r"^ {28}Err\(err\) => \{$",
    # docs/02 - the non-incremental `parse` signature; the anchor only separates it from the
    # incremental function above, the pinned line is what makes it unambiguous.
    ("framework/http/src/parser.rs", 44, 44): r"^\s*pub fn parse\($",
    # docs/03 - the 405 variant that carries which methods the route does allow.
    ("framework/router/src/trie.rs", 24, 26): (r"MethodNotAllowed \{", r"^ {4}\},$"),
    # docs/03 - turning that bitmask into an `Allow` header value.
    ("framework/router/src/trie.rs", 64, 64): r"pub fn bitmask_to_allow_header\(bitmask: u64\) -> String \{",
    # docs/04 - the smuggling checks over Content-Length and Transfer-Encoding.
    ("framework/http/src/parser.rs", 355, 423): (
        r"let mut headers = HeaderMap::new\(\);",
        r"^ {4}\}$",
    ),
    # docs/04 - the limits a unit test of that parser builds; pinned line carries the meaning.
    ("framework/http/src/parser.rs", 971, 971): r"^\s*let limits = ServerLimits::default\(\);$",
    # docs/04, docs/10 - HMAC verification, constant time by construction of `ring`.
    ("framework/security/src/jwt.rs", 95, 95): r"hmac::verify\(&self\.key, signed_data, &sig_bytes\)",
    # docs/04, docs/10 - the project's own constant-time comparison helper.
    ("framework/security/src/constant_time.rs", 6, 6): r"pub fn constant_time_eq\(a: &\[u8\], b: &\[u8\]\) -> bool \{",
    # docs/05 - the request context the accessors are the API for.
    ("framework/aether/src/app.rs", 393, 437): (r"pub struct RequestContext \{", r"^\}$"),
    # docs/05 - the small-vector type behind repeated field lines.
    ("framework/aether/src/app.rs", 306, 306): r"pub\(crate\) type HeaderLines",
    # docs/05 - the private accessor that hands them out.
    ("framework/aether/src/app.rs", 701, 701): r"fn lines_for\(&self, name: &str\)",
    # docs/05 - the three public writers, all delegating to one framing function.
    ("framework/http/src/response.rs", 394, 424): (
        r"pub fn write_http1_to\(&self, out: &mut BytesMut\) \{",
        r"^ {4}\}$",
    ),
    # docs/05 - the single authority for response framing.
    ("framework/http/src/response.rs", 426, 426): r"fn write_http1_response\(&self, out: &mut BytesMut, minor: u8, include_body: bool\) \{",
    # docs/05 - the version-echoing writer.
    ("framework/http/src/response.rs", 415, 424): (
        r"pub fn write_http1_to_for_request_version\(",
        r"^ {4}\}$",
    ),
    # docs/05 - its two call sites in the connection loop.
    ("framework/aether/src/app.rs", 3971, 3971): r"response\.write_http1_to_for_request_version\(",
    ("framework/aether/src/app.rs", 2757, 2757): r"r\.write_http1_to_for_request_version\(",
    # docs/05 - the pre-acceptance rejection path's plain writer.
    ("framework/aether/src/app.rs", 2305, 2305): r"r\.write_http1_to\(&mut rej_buf\);",
    # docs/05 - the other three plain-writer exits: 408 read timeout, the parse-error response,
    # and the 413 cap refusal. The first two lines are textually identical, so the pin's
    # coordinate is the only thing separating them.
    ("framework/aether/src/app.rs", 2916, 2916): r"err_res\.write_http1_to\(&mut write_buf\);",
    ("framework/aether/src/app.rs", 2966, 2966): r"err_res\.write_http1_to\(&mut write_buf\);",
    ("framework/aether/src/app.rs", 4227, 4227): r"err_res\.write_http1_to\(write_buf\);",
    # docs/05 - the sanitiser every header value passes through.
    ("framework/http/src/response.rs", 490, 490): r"fn write_sanitized_field_value",
    # docs/07, docs/00 - the buffer budget check before a read is charged.
    ("framework/aether/src/app.rs", 3021, 3021): r"conn_buf\.len\(\) \+ n > limits_clone\.max_header_bytes \+ limits_clone\.max_body_bytes",
    # docs/07 - connection admission racing shutdown.
    ("framework/aether/src/app.rs", 2236, 2243): (
        r"let permit = tokio::select! \{",
        r"^ {12}\};$",
    ),
    # docs/07 - the declared-length bound.
    ("framework/http/src/parser.rs", 420, 420): r"cl > limits\.max_body_bytes",
    # docs/07 - the per-chunk DATA bound on chunked framing.
    ("framework/http/src/parser.rs", 929, 929): r"size > limits\.max_body_bytes as u64",
    # docs/07 - the cumulative bound; this one line is generic, so the pin's line is the coordinate
    # and `checked_add` at 659-661 is what makes it cumulative. Keep the pair when editing.
    ("framework/http/src/parser.rs", 946, 946): r"^\s*> limits\.max_body_bytes$",
    # docs/07 - the h2 DATA bound that mirrors it.
    ("framework/aether/src/http2.rs", 829, 829): r"buf\.len\(\) \+ chunk\.len\(\) > limits\.max_body_bytes",
    # docs/09 - the error-to-response contract, including the three deliberate omissions and the
    # diagnostics opt-in (`redacted_detail`) that closed PROB-0009's residual.
    ("framework/aether/src/app.rs", 123, 165): (r"pub trait IntoResponseError: Send \{", r"^\}$"),
    # framework/docs - the teaching set (track 92). Same rules, same pins: every live coordinate
    # under `framework/docs/` is held to its span here, and the dated records are exempted in
    # SNAPSHOTS instead. ERROR_HANDLING_GUIDE_AR's contract table cites overlapping sub-spans of
    # app.rs, so each shape the prose names gets its own pin rather than one broad anchor.
    # ERROR_HANDLING_GUIDE_AR - the whole handler-error contract, declaration through impls.
    ("framework/aether/src/app.rs", 123, 220): (
        r"pub trait IntoResponseError: Send \{",
        r"^\}$",
    ),
    # ERROR_HANDLING_GUIDE_AR - `AetherError`'s own status choice (Io/Timeout 500/504).
    ("framework/aether/src/app.rs", 187, 201): (
        r"impl IntoResponseError for AetherError \{",
        r"^ {4}\}$",
    ),
    # ERROR_HANDLING_GUIDE_AR - the impls that execute the table, through the blanket response.
    ("framework/aether/src/app.rs", 167, 263): (
        r"impl IntoResponseError for &'static str \{",
        r"^\}$",
    ),
    # ERROR_HANDLING_GUIDE_AR - the two `IntoResponse` impls that make `Err` a 200 if confused.
    ("framework/aether/src/app.rs", 76, 80): (r"impl IntoResponse for &'static str \{", r"^\}$"),
    ("framework/aether/src/app.rs", 82, 87): (r"impl IntoResponse for String \{", r"^\}$"),
    # ERROR_HANDLING_GUIDE_AR - the wire tests that pin the table on TCP.
    ("framework/tests/tests/http_e2e.rs", 4135, 4135): r"async fn a_handler_error_answers_400_and_says_so_in_the_body\(\)",
    ("framework/tests/tests/http_e2e.rs", 4171, 4171): r"async fn typed_handler_errors_answer_their_own_class\(\)",
    # ERROR_HANDLING_GUIDE_AR - the two 5xx codes in the enum's table.
    ("framework/core/src/error.rs", 33, 33): r"AetherError::Timeout => ErrorCode::E5002InternalServerError,",
    ("framework/core/src/error.rs", 37, 37): r"AetherError::Io\(_\) => ErrorCode::E5002InternalServerError,",
    # AETHER_CORE_CAPABILITIES - the two parser entry points and the only call to the non-incremental
    # one; the bitmask line the O(1) method test compiles to.
    ("framework/runtime/src/worker.rs", 32, 32): r"RequestView::parse\(&conn_buf, &limits\)",
    ("framework/router/src/node.rs", 43, 43): r"allowed_methods & method\.bitmask\(\)",
    # FEATURE_COMPLETENESS_MATRIX - the four shapes of the typed-error mapping, and the 5xx
    # `error_detail` the reporter path depends on.
    ("framework/aether/src/app.rs", 167, 185): (
        r"impl IntoResponseError for &'static str \{",
        r"^\}$",
    ),
    ("framework/aether/src/app.rs", 187, 220): (
        r"impl IntoResponseError for AetherError \{",
        r"^\}$",
    ),
    ("framework/aether/src/app.rs", 222, 263): (
        r"impl<T, E> IntoResponse for Result<T, E>",
        r"^\}$",
    ),
    ("framework/aether/src/app.rs", 235, 246): (
        r"let declared = err\.error_status\(\);",
        r"let detail = if in_range \{ err\.error_detail\(\) \} else \{ None \};$",
    ),
    ("framework/aether/src/app.rs", 207, 212): (
        r"fn error_detail\(&self\) -> Option<String> \{",
        r"^ {4}\}$",
    ),
    # FEATURE_COMPLETENESS_MATRIX - the request serial crossing `tokio::spawn` as a task-local.
    ("framework/aether/src/serve.rs", 876, 883): (
        r"let request_serial = ctx\.request_serial\(\);",
        r"let result = crate::diagnostics::within_request\(request_serial, handler\(ctx\)\)\.await;",
    ),
    # FEATURE_COMPLETENESS_MATRIX - the h2 response block charge, and the trickle floor's constant.
    ("framework/aether/src/http2.rs", 1047, 1047): r"price_response_body\(out\.body, charge\.as_deref_mut\(\)\)",
    ("framework/aether/src/http2.rs", 929, 929): r"const MIN_PROGRESS_FOR_RENEWAL: usize = 1024;",
    # FULL_FRAMEWORK_DOCUMENTATION_AR - the 64-byte arena alignment it names.
    ("framework/core/src/arena.rs", 15, 15): r"const ARENA_ALIGN: usize = 64;",
    # GETTING_STARTED_AR - the literal log line it quotes.
    ("framework/middleware/src/logger.rs", 44, 44): (
        r'println!\(".*\[Aether\] \{\} \{\} -> \{\}", method, path, status\)'
    ),
    # docs/04, docs/09 - the CSRF layer: what it issues, what it accepts, and where it gates.
    ("framework/security/src/csrf.rs", 262, 267): (
        r"pub fn issue\(&self\) -> Result<String, CsrfError> \{",
        r"Ok\(format!\(\"\{nonce\}\.\{\}\", encode_base64url\(mac\.as_ref\(\)\)\)\)$",
    ),
    ("framework/security/src/csrf.rs", 312, 320): (
        r"pub fn checks\(&self, cookies: &\[String\], headers: &\[String\]\) -> bool \{",
        r"^ {4}\}$",
    ),
    ("framework/security/src/csrf.rs", 330, 344): (
        r"fn mac_verifies\(&self, token: &str\) -> bool \{",
        r"^ {4}\}$",
    ),
    ("framework/aether/src/serve.rs", 402, 439): (
        r"let \(csrf_refused, csrf_token, csrf_minted\) = match &self\.csrf \{",
        r"let csrf_cookie = csrf_minted\.then\(\|\| csrf_token\.clone\(\)\)\.flatten\(\);",
    ),
    # docs/09 - the facade method that installs the layer app-wide.
    ("framework/aether/src/app.rs", 1108, 1108): (
        r"pub fn enable_csrf\(&mut self, csrf: CsrfTokens\) -> &mut Self \{"
    ),
}


class Citation(NamedTuple):
    doc: Path
    line: int
    text: str  # as written, e.g. `app.rs:1771` or `:664`
    file_token: str | None
    start: int
    end: int


class Finding(NamedTuple):
    where: str
    message: str
    detail: str = ""


def citations_in(doc: Path) -> tuple[list[Citation], list[Finding]]:
    """Every citation in one document, plus any bare coordinate that names no file."""
    found: list[Citation] = []
    broken: list[Finding] = []
    for lineno, line in enumerate(doc.read_text(encoding="utf-8").splitlines(), 1):
        hits: list[tuple[int, str | None, int, int, str]] = []
        for m in ATTACHED.finditer(line):
            end = int(m.group(3)) if m.group(3) else int(m.group(2))
            hits.append((m.start(), m.group(1), int(m.group(2)), end, m.group(0)))
        for m in BARE.finditer(line):
            end = int(m.group(2)) if m.group(2) else int(m.group(1))
            hits.append((m.start(), None, int(m.group(1)), end, m.group(0)))
        hits.sort()
        last_file: str | None = None
        for _, token, start, end, text in hits:
            if token is None:
                if last_file is None:
                    broken.append(
                        Finding(
                            f"{doc.name}:{lineno}",
                            f"bare coordinate {text} names no file on its line",
                            "write the file explicitly, or put it earlier on the same line",
                        )
                    )
                    continue
                token = last_file
            else:
                last_file = token
            found.append(Citation(doc, lineno, text, token, start, end))
    return found, broken


def basename_index(root: Path) -> dict[str, list[Path]]:
    index: dict[str, list[Path]] = defaultdict(list)
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
        for name in filenames:
            index[name].append(Path(dirpath) / name)
    return index


def resolve_file(token: str, root: Path, index: dict[str, list[Path]]) -> tuple[Path | None, str]:
    """An exact relative path wins; otherwise a basename must be unique."""
    direct = root / token
    if direct.is_file():
        return direct, ""
    hits = sorted(index.get(Path(token).name, ()))
    if len(hits) == 1:
        return hits[0], ""
    if not hits:
        return None, f"no file named {Path(token).name!r} exists in the tree"
    rels = ", ".join(p.relative_to(root).as_posix() for p in hits)
    return None, f"{Path(token).name!r} is ambiguous: {rels}"


def anchor_lines(anchor: str, text: str) -> list[int]:
    """Line numbers where `anchor` matches in a whole file (multi-line anchors included)."""
    return [text.count("\n", 0, m.start()) + 1 for m in re.finditer(anchor, text, re.M)]


def line_finding(
    where: str, key: tuple[str, int, int], lineno: int, pattern: str, line: str, whole: str
) -> Finding | None:
    """None when `pattern` still matches `line`; otherwise the finding, naming where it went."""
    if re.search(pattern, line):
        return None
    elsewhere = anchor_lines(pattern, whole)
    listed = ", ".join(str(n) for n in elsewhere[:3])
    if not elsewhere:
        moved = "the pattern matches nowhere in this file"
    elif len(elsewhere) == 1:
        moved = f"the pattern now matches only at {key[0]}:{listed}"
    else:
        # A last line like `}` is never unique, so the report lists where the pattern lives
        # instead of pretending it names one place.
        moved = (
            f"the pattern now matches at {key[0]}:{listed}"
            + (" (first three)" if len(elsewhere) > 3 else "")
            + ", and it is not unique, so re-derive the coordinate from the code"
        )
    first = lineno == key[1]
    if elsewhere:
        message = (
            "the span's first line moved"
            if first
            else "the span's last line moved"
        )
        detail = (
            f"pinned at {key[0]}:{lineno}; {moved}. "
            + (
                "the lines above this span moved, so re-derive the citation"
                if first
                else "an edit inside the span moved its end, so re-derive both ends"
            )
        )
    else:
        message = (
            "the span's first line no longer holds what the pin records"
            if first
            else "the span's last line no longer holds what the pin records"
        )
        detail = (
            f"pinned at {key[0]}:{lineno} must match /{pattern}/; {moved} "
            "- the code this citation named was replaced"
        )
    return Finding(where, message, detail)


def documents(root: Path) -> list[Path]:
    """Every document the gate reads, in a stable order and once each."""
    seen: set[Path] = set()
    found: list[Path] = []
    for pattern in DOC_GLOBS:
        for path in sorted(root.glob(pattern)):
            resolved = path.resolve()
            if resolved not in seen:
                seen.add(resolved)
                found.append(path)
    return found


def snapshot_findings(doc: Path, root: Path, text: str) -> tuple[bool, list[Finding]]:
    """Whether this document is an allow-listed snapshot, plus any marker disagreement."""
    rel = doc.relative_to(root).as_posix()
    markers = SNAPSHOT_MARKER.findall(text.removeprefix("\ufeff"))
    listed = SNAPSHOTS.get(rel)
    if listed is None:
        if markers:
            return False, [
                Finding(
                    rel,
                    "this document may not declare itself a snapshot",
                    "the marker exempts a document from citation checks; only the dated records "
                    "in SNAPSHOTS may carry it, and a document cannot exempt itself",
                )
            ]
        return False, []
    if not markers:
        return True, [
            Finding(
                rel,
                "a listed snapshot carries no cite-check marker",
                f"add '<!-- cite-check: snapshot {listed} -->' as the document's first line, "
                "or remove the document from SNAPSHOTS",
            )
        ]
    if len(markers) > 1 or markers[0] != listed:
        return True, [
            Finding(
                rel,
                "the snapshot marker disagrees with SNAPSHOTS",
                f"the document says {', '.join(markers)}; the list says {listed}",
            )
        ]
    return True, []


def check(
    root: Path = REPO_ROOT,
    docs: list[Path] | None = None,
    pins: dict[tuple[str, int, int], str | tuple[str, str]] | None = None,
) -> tuple[list[Citation], list[Finding]]:
    """Audit the live documents against the tree; returns their citations and every finding."""
    pins = PINS if pins is None else pins
    if docs is None:
        docs = documents(root)
    index = basename_index(root)
    all_citations: list[Citation] = []
    findings: list[Finding] = []
    used_pins: set[tuple[str, int, int]] = set()

    for doc in docs:
        text = doc.read_text(encoding="utf-8", errors="replace")
        is_snapshot, marker_findings = snapshot_findings(doc, root, text)
        findings.extend(marker_findings)
        if is_snapshot:
            # Its coordinates describe the tree at its date. Checking them against today's source
            # would demand that history be rewritten; fixing them would falsify the record.
            continue
        citations, broken = citations_in(doc)
        findings.extend(broken)
        for c in citations:
            all_citations.append(c)
            where = f"{doc.name}:{c.line} -> {c.file_token}:{c.start}" + (
                f"-{c.end}" if c.end != c.start else ""
            )
            src, error = resolve_file(c.file_token, root, index)
            if src is None:
                findings.append(Finding(where, "cannot resolve the cited file", error))
                continue
            lines = src.read_text(encoding="utf-8", errors="replace").splitlines()
            if c.start < 1 or c.end < c.start or c.end > len(lines):
                findings.append(
                    Finding(
                        where,
                        f"span {c.start}-{c.end} is outside the file",
                        f"{src.relative_to(root).as_posix()} has {len(lines)} lines",
                    )
                )
                continue
            key = (src.relative_to(root).as_posix(), c.start, c.end)
            pin = pins.get(key)
            if pin is None:
                siblings = sorted(k for k in pins if k[0] == key[0])
                near = ", ".join(f"{a}-{b}" for _, a, b in siblings) or "none"
                findings.append(
                    Finding(
                        where,
                        "this span is not pinned, so nothing checks what it holds",
                        f"pins for {key[0]}: {near}; add or move the pin when the coordinate moves",
                    )
                )
                continue
            if isinstance(pin, tuple) != (c.start != c.end):
                findings.append(
                    Finding(
                        where,
                        "this pin does not match the span's shape",
                        "a single-line span pins one regex; a multi-line span pins "
                        "(first line, last line) so neither end can drift unobserved",
                    )
                )
                continue
            used_pins.add(key)
            first_re, last_re = pin if isinstance(pin, tuple) else (pin, pin)
            whole = src.read_text(encoding="utf-8", errors="replace")
            finding = line_finding(where, key, c.start, first_re, lines[c.start - 1], whole)
            if finding is None and c.start != c.end:
                finding = line_finding(where, key, c.end, last_re, lines[c.end - 1], whole)
            if finding is not None:
                findings.append(finding)

    for key in sorted(pins):
        if key not in used_pins:
            findings.append(
                Finding(
                    f"{key[0]}:{key[1]}-{key[2]}",
                    "stale pin: no citation in docs/ points here",
                    "remove it, or point a document at it",
                )
            )
    return all_citations, findings


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--list",
        action="store_true",
        help="print every citation and the first line of its span, then run the checks",
    )
    parser.add_argument(
        "--root", default=str(REPO_ROOT), help="repository root to audit (default: this repo)"
    )
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()
    # The documents quote Arabic and Unicode prose; a Windows console still defaults to cp1252, and
    # a finding that cannot be printed is a crash where a report was owed. Degrade, never raise.
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")

    citations, findings = check(root)
    index = basename_index(root)
    snapshot_docs = [d for d in documents(root) if d.relative_to(root).as_posix() in SNAPSHOTS]
    if args.list:
        by_doc: dict[str, list[Citation]] = defaultdict(list)
        for c in citations:
            by_doc[c.doc.name].append(c)
        for name in sorted(by_doc):
            for c in by_doc[name]:
                src, _ = resolve_file(c.file_token, root, index)
                first = ""
                if src is not None:
                    lines = src.read_text(encoding="utf-8", errors="replace").splitlines()
                    if 1 <= c.start <= len(lines):
                        first = lines[c.start - 1].strip()
                print(f"{name}:{c.line}\t{c.text}\t{first[:120]}")
        print()

    for f in findings:
        print(f"FAIL  {f.where}")
        print(f"      {f.message}")
        if f.detail:
            print(f"      {f.detail}")
    spans = set()
    for c in citations:
        src, _ = resolve_file(c.file_token, root, index)
        if src is not None:
            spans.add((src.relative_to(root).as_posix(), c.start, c.end))
    docs = len({c.doc for c in citations})
    print(
        f"{len(citations)} citations in {docs} live documents, {len(spans)} distinct spans, "
        f"{len(findings)} finding(s)"
    )
    if snapshot_docs:
        historical = sum(len(citations_in(d)[0]) for d in snapshot_docs)
        print(
            f"{historical} citations in {len(snapshot_docs)} dated snapshots "
            "(marked, not validated)"
        )
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
