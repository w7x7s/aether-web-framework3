#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Do the `path:line` citations in `docs/` still hold the code they name?

Track 80 measured this repository's human-facing documents against its own source tree: 61 citations
in 10 of the 14 files under `docs/` pointed at 40 distinct spans of Rust, and roughly a quarter of them
no longer held what the prose claimed - a `trie.rs:84` that is a closing brace, an `app.rs:1946-1950`
that is a different branch of the same loop, a `parser.rs:262` inside `parse_head_into` where the
prose names `parse_request_incremental`. A reader with the file open cannot tell those from correct
ones, and nothing in the gate ladder noticed.

This file is the check that notices. It reads every citation in `docs/*.md`, resolves the file,
requires the span to be inside the file, and then requires the span to contain an *anchor*: a
regular expression, pinned to that exact span, holding something the surrounding prose names. A
citation that resolves to an unpinned span fails too, so a coordinate may not be edited in the docs
without a human deciding what the span is supposed to contain - the pin table is the review record.

Two citation forms exist and both are read:

    `framework/http/src/parser.rs:647`      a file and a line (or an `a-b` / `a–b` range)
    `:664`                                  a bare line, inherited from the file named
                                            earlier on the same line

Bare coordinates are inherited per line only. A bare `:NNN` on a line that names no file is a
finding rather than a guess, because guessing is how a citation silently comes to point at the
wrong file.

The pin table is keyed by the *resolved* path plus the span, so a doc may write the short form
(`app.rs:1771`) or the full one and both are checked against the same anchor. A pin records the
line the anchor must occupy as well as the span it lives in, so an insertion anywhere above a
citation fails the check however short the span is; the anchor itself is matched with
`re.MULTILINE` and must stay narrow enough to catch the code being replaced rather than moved.

Run it from anywhere:

    python -B .project-governance/tools/cite_check.py
    python -B .project-governance/tools/cite_check.py --list      # print the whole census

Exit status is 0 only when every citation resolves in bounds, is pinned, and matches its anchor.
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
DOC_GLOB = "docs/*.md"

# `target/` and `.git/` make a basename index slow and can hold generated duplicates of a source
# file, which would turn every short citation into an ambiguity.
SKIP_DIRS = {".git", ".hg", ".svn", "target", "node_modules", "__pycache__", ".venv", "venv"}

FILE_TOKEN = r"[A-Za-z0-9_./-]+\.(?:rs|toml|md|json|jsonl|py)"
ATTACHED = re.compile(rf"`({FILE_TOKEN}):(\d+)(?:[-–](\d+))?`")
BARE = re.compile(r"`(?::(\d+)(?:[-–](\d+))?)`")

# (resolved path, first line, last line, anchor line) -> regex that must match at that line.
#
# Each anchor names something the prose around the citation claims, so a span that drifts keeps
# failing until someone re-reads it. The anchor line is part of the key on purpose: a match
# *somewhere inside* the span would let a one-line insertion slip through a three-line citation,
# and the coordinate the reader opens would be wrong while the gate stayed green. Pinning the line
# makes every shift fail, whatever its size.
#
# Where the cited line is too generic on its own (a lone `> limits.max_body_bytes`, a bare
# `pub fn parse(`), the anchor still fixes the text *at the pinned line*: the key supplies the
# coordinate, the anchor supplies the content. Weaker anchors are called out in their comment.
PINS: dict[tuple[str, int, int, int], str] = {
    # docs/00 - the incremental parser's entry point.
    ("framework/http/src/parser.rs", 338, 338, 338): r"pub fn parse_request_incremental",
    # docs/00 - where the connection loop calls that parser.
    ("framework/aether/src/app.rs", 1771, 1771, 1771): r"let parse_result = match aether_http::parser::parse_request_incremental\(",
    # docs/00, docs/07 - read timeout while a request is under way, keep-alive timeout when idle.
    ("framework/aether/src/app.rs", 2224, 2234, 2224): r"let read_limit = if recv_started\.is_some\(\) \|\| !served_any \{",
    # docs/00, docs/03 - the method-to-bit table that makes the node bitmask possible.
    ("framework/http/src/method.rs", 25, 43, 25): r"pub const fn bit\(self\) -> u8 \{",
    # docs/00, docs/03 - O(1) allowed-method test against that bitmask.
    ("framework/router/src/node.rs", 41, 43, 42): r"pub fn supports_method\(&self, method: Method\) -> bool \{",
    # docs/00, docs/04 - the error enum the status mapping is exhaustive over.
    ("framework/core/src/error.rs", 5, 16, 5): r"pub enum AetherError \{",
    # docs/00 - the 431/413 arm of the parse-error response.
    ("framework/aether/src/app.rs", 2185, 2189, 2186): r"AetherError::HeaderTooLarge => Response::status\(431,",
    # docs/00 - the close decision that follows it.
    ("framework/aether/src/app.rs", 2190, 2190, 2190): r"err_res\.headers\.push\(\(\"Connection\", \"close\"",
    # docs/00 - the handler-timeout arm: abort the task, answer 504, close.
    ("framework/aether/src/serve.rs", 487, 495, 492): r"Response::status\(504, \"Gateway Timeout\"\)",
    # docs/00 - route-segment classification in the trie.
    ("framework/router/src/trie.rs", 100, 100, 100): r"seg\.starts_with\('\{'\) && seg\.ends_with\('\}'\)",
    # docs/02, docs/07 - the buffer that shrinks back after an oversized request.
    ("framework/aether/src/app.rs", 2102, 2106, 2103): r"conn_buf\.capacity\(\) > 2 \* CONN_BUF_INITIAL_CAPACITY",
    # docs/02 - the charge a connection's buffer carries.
    ("framework/aether/src/app.rs", 2499, 2501, 2499): r"fn conn_buffer_charge\(buf: &BytesMut\) -> u64 \{",
    # docs/02 - the prototype worker loop's arena sizing.
    ("framework/runtime/src/worker.rs", 23, 23, 23): r"RequestArena::with_capacity\(4096\)",
    # docs/02 - the banner marking the runtime crate's loop as not the serve path.
    ("framework/runtime/src/lib.rs", 3, 9, 3): r"Legacy prototype connection loop",
    # docs/02 - the accept-error arm and its bounded retry pause.
    ("framework/aether/src/app.rs", 1624, 1636, 1628): r"Windows connection-aborted queue",
    # docs/02 - the write deadline that ends the keep-alive loop on a dead socket.
    ("framework/aether/src/app.rs", 1936, 1950, 1949): r"map_or\(true, \|result\| result\.is_err\(\)\)",
    # docs/02 - the non-incremental `parse` signature; the anchor only separates it from the
    # incremental function above, the pinned line is what makes it unambiguous.
    ("framework/http/src/parser.rs", 44, 44, 44): r"^\s*pub fn parse\($",
    # docs/03 - the 405 variant that carries which methods the route does allow.
    ("framework/router/src/trie.rs", 24, 26, 24): r"MethodNotAllowed \{\n\s*allowed_bitmask: u64,",
    # docs/03 - turning that bitmask into an `Allow` header value.
    ("framework/router/src/trie.rs", 38, 38, 38): r"pub fn bitmask_to_allow_header\(bitmask: u64\) -> String \{",
    # docs/04 - the smuggling checks over Content-Length and Transfer-Encoding.
    ("framework/http/src/parser.rs", 207, 265, 255): r"if te_count > 0 && content_length\.is_some\(\) \{",
    # docs/04 - the limits a unit test of that parser builds; pinned line carries the meaning.
    ("framework/http/src/parser.rs", 689, 689, 689): r"^\s*let limits = ServerLimits::default\(\);$",
    # docs/04, docs/10 - HMAC verification, constant time by construction of `ring`.
    ("framework/security/src/jwt.rs", 84, 84, 84): r"hmac::verify\(&self\.key, signed_data, &sig_bytes\)",
    # docs/04, docs/10 - the project's own constant-time comparison helper.
    ("framework/security/src/constant_time.rs", 6, 6, 6): r"pub fn constant_time_eq\(a: &\[u8\], b: &\[u8\]\) -> bool \{",
    # docs/05 - the request context the accessors are the API for.
    ("framework/aether/src/app.rs", 296, 333, 296): r"pub struct RequestContext \{",
    # docs/05 - the small-vector type behind repeated field lines.
    ("framework/aether/src/app.rs", 250, 250, 250): r"pub\(crate\) type HeaderLines",
    # docs/05 - the private accessor that hands them out.
    ("framework/aether/src/app.rs", 580, 580, 580): r"fn lines_for\(&self, name: &str\)",
    # docs/05 - the three public writers, all delegating to one framing function.
    ("framework/http/src/response.rs", 225, 255, 234): r"pub fn write_http1_to_with_body",
    # docs/05 - the single authority for response framing.
    ("framework/http/src/response.rs", 257, 257, 257): r"fn write_http1_response\(&self, out: &mut BytesMut, minor: u8, include_body: bool\) \{",
    # docs/05 - the version-echoing writer.
    ("framework/http/src/response.rs", 246, 255, 246): r"pub fn write_http1_to_for_request_version\(",
    # docs/05 - its two call sites in the connection loop.
    ("framework/aether/src/app.rs", 1915, 1915, 1915): r"response\.write_http1_to_for_request_version\(",
    ("framework/aether/src/app.rs", 2008, 2008, 2008): r"r\.write_http1_to_for_request_version\(",
    # docs/05 - the pre-acceptance rejection path's plain writer.
    ("framework/aether/src/app.rs", 1680, 1680, 1680): r"r\.write_http1_to\(&mut rej_buf\);",
    # docs/05 - the other three plain-writer exits: 408 read timeout, the parse-error response,
    # and the 413 cap refusal. The first two lines are textually identical, so the pinned line is
    # the only thing separating them.
    ("framework/aether/src/app.rs", 2142, 2142, 2142): r"err_res\.write_http1_to\(&mut write_buf\);",
    ("framework/aether/src/app.rs", 2192, 2192, 2192): r"err_res\.write_http1_to\(&mut write_buf\);",
    ("framework/aether/src/app.rs", 2576, 2576, 2576): r"err_res\.write_http1_to\(write_buf\);",
    # docs/05 - the sanitiser every header value passes through.
    ("framework/http/src/response.rs", 310, 310, 310): r"fn write_sanitized_field_value",
    # docs/07, docs/00 - the buffer budget check before a read is charged.
    ("framework/aether/src/app.rs", 2247, 2247, 2247): r"conn_buf\.len\(\) \+ n > limits_clone\.max_header_bytes \+ limits_clone\.max_body_bytes",
    # docs/07 - connection admission racing shutdown.
    ("framework/aether/src/app.rs", 1611, 1618, 1614): r"conn_semaphore\.clone\(\)\.acquire_owned\(\)",
    # docs/07 - the declared-length bound.
    ("framework/http/src/parser.rs", 262, 262, 262): r"cl > limits\.max_body_bytes",
    # docs/07 - the per-chunk DATA bound on chunked framing.
    ("framework/http/src/parser.rs", 647, 647, 647): r"size > limits\.max_body_bytes as u64",
    # docs/07 - the cumulative bound; this one line is generic, so the pin's line is the coordinate
    # and `checked_add` at 659-661 is what makes it cumulative. Keep the pair when editing.
    ("framework/http/src/parser.rs", 664, 664, 664): r"^\s*> limits\.max_body_bytes$",
    # docs/07 - the h2 DATA bound that mirrors it.
    ("framework/aether/src/http2.rs", 432, 432, 432): r"buf\.len\(\) \+ chunk\.len\(\) > limits\.max_body_bytes",
    # docs/09 - the error-to-response contract, including the two deliberate omissions.
    ("framework/aether/src/app.rs", 99, 127, 110): r"pub trait IntoResponseError",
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


def check(
    root: Path = REPO_ROOT,
    docs: list[Path] | None = None,
    pins: dict[tuple[str, int, int, int], str] | None = None,
) -> tuple[list[Citation], list[Finding]]:
    """Audit the docs against the tree; returns the census and the findings."""
    pins = PINS if pins is None else pins
    if docs is None:
        docs = [Path(p) for p in sorted(root.glob(DOC_GLOB))]
    index = basename_index(root)
    all_citations: list[Citation] = []
    findings: list[Finding] = []
    used_pins: set[tuple[str, int, int, int]] = set()

    for doc in docs:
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
            pin = next((p for p in pins if p[:3] == key), None)
            if pin is None:
                siblings = sorted(k for k in pins if k[0] == key[0])
                near = ", ".join(f"{a}-{b}@{line}" for _, a, b, line in siblings) or "none"
                findings.append(
                    Finding(
                        where,
                        "this span is not pinned, so nothing checks what it holds",
                        f"pins for {key[0]}: {near}; add or move the pin when the coordinate moves",
                    )
                )
                continue
            used_pins.add(pin)
            anchor_line, anchor = pin[3], pins[pin]
            span = "\n".join(lines[c.start - 1 : c.end])
            match = re.search(anchor, span, re.M)
            found_line = None if match is None else span.count("\n", 0, match.start()) + c.start
            if found_line == anchor_line:
                continue
            if found_line is not None:
                findings.append(
                    Finding(
                        where,
                        "the anchor sits on a different line than the pin records",
                        f"pinned at {key[0]}:{anchor_line}, found at {key[0]}:{found_line}; "
                        "the lines above this span moved, so re-derive the citation",
                    )
                )
                continue
            elsewhere = anchor_lines(anchor, src.read_text(encoding="utf-8", errors="replace"))
            hint = (
                f"the anchor now matches only at {src.relative_to(root).as_posix()}:"
                + ", ".join(str(n) for n in elsewhere[:3])
                if elsewhere
                else "the anchor matches nowhere in this file"
            )
            findings.append(
                Finding(
                    where,
                    "the span does not hold what the prose claims",
                    f"anchor {anchor!r} missing from {key[0]}:{c.start}-{c.end}; {hint}",
                )
            )

    for key in sorted(pins):
        if key not in used_pins:
            findings.append(
                Finding(
                    f"{key[0]}:{key[1]}-{key[2]}@{key[3]}",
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
        f"{len(citations)} citations in {docs} documents, {len(spans)} distinct spans, "
        f"{len(findings)} finding(s)"
    )
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
