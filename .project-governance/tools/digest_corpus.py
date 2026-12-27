#!/usr/bin/env python3
"""Build and check the derived corpus digests.

The policy this implements is `.project-governance/notes/2026-11-16-summarization-policy.md`.
The short form: a digest quotes its source, carries the coordinate, and is regenerated rather
than edited. `build` walks the declared scope and writes `digests/`; `check` re-hashes every
source and exits non-zero when the digests no longer describe the tree. A line that states a
decision is quoted as its enclosing passage whole even when no heading announces it, and every
card accounts for those passages under `## Coverage` (policy rule 12).

    python -B .project-governance/tools/digest_corpus.py build
    python -B .project-governance/tools/digest_corpus.py check

Exit: 0 = current, 1 = stale or missing in-repository source, 2 = the scope or manifest itself
is unusable. A missing external root is a warning, never a failure: `C:/tmp` is scratch.
"""

import sys

sys.dont_write_bytecode = True

import argparse
import hashlib
import json
import re
import shutil
from datetime import datetime, timezone
from pathlib import Path

GOV = ".project-governance"
DIGESTS = "digests"
SCOPE_NAME = "scope.json"
MANIFEST_NAME = "manifest.json"
DEFAULT_SCOPE = {
    "version": 1,
    "chronology_kb": 100,
    "chronology_newest_sections": 8,
    "max_read_kb": 512,
    "excluded_dirs": ["target", ".git", "node_modules", "__pycache__", ".cache", "dist",
                      "build", ".idea", ".vscode", ".pytest_cache"],
    "roots": [
        {"role": "docs", "path": "docs", "exts": [".md"]},
        {"role": "framework-docs", "path": "framework/docs", "exts": [".md", ".txt"]},
        {"role": "framework-readme", "path": "framework", "exts": [".md"], "recursive": False},
        {"role": "repo-root", "path": ".", "exts": [".md"], "recursive": False},
        {"role": "governance", "path": ".project-governance", "exts": [".md"]},
        {"role": "agent-team", "path": ".project-governance/agent-team", "exts": [".md"]},
    ],
}

KIND_BY_EXT = {".md": "markdown", ".txt": "text", ".csv": "table", ".jsonl": "records",
               ".json": "json"}

# A dated source states what was true for the tree it ran on. The names here are the ones this
# repository uses for measurements and reports; a new one belongs in this list, not in a guess.
DATED_RE = re.compile(
    r"(?:^|[-_])(?:BASELINE|REPORT|COMPARISON|FINAL|CENSUS|MEASUREMENTS|PROVENANCE|PRE-?RUN|"
    r"VERIFICATION|FREEZE)", re.IGNORECASE)
DATED_DIRS = {"perf-baseline"}

FENCE = re.compile(r"^\s*(`{3,}|~{3,})")
HEADING = re.compile(r"^(#{1,6})\s+(.*)$")
# A horizontal rule is a separator, not a paragraph. Counting `---` as prose made a three-line
# section look five passages long and silently defeated the short-section rule in exactly the
# documents that use rules between sections.
THEMATIC_BREAK = re.compile(r"^\s{0,3}(?:(?:-\s*){3,}|(?:\*\s*){3,}|(?:_\s*){3,})$")
# An HTTP authentication scheme is protocol vocabulary, not a credential: `Authorization:
# Bearer` and `Authorization: Bearer <token>` are examples a document must be able to quote,
# while the value after the scheme is a secret.
AUTH_SCHEME = r"(?:bearer|basic|digest|negotiate|hmac|bot)"
# A credential value is the rest of its line: a token may contain spaces, and redacting only the
# first word would leave the tail of the secret in the card. The separators admit spaces and tabs
# but never a newline, so `password:` at the end of a line does not eat the heading below it.
# The scheme is one optional group rather than a second regex: two regexes over the same line
# disagree about backtracking and the bare rule then re-redacts an example the first one kept.
AUTH_VALUE = re.compile(
    rf"(\bauthorization[ \t]*[:=][ \t]*)({AUTH_SCHEME}\b[ \t]+)?([^\r\n]+)", re.IGNORECASE)
# An ellipsis is a placeholder too: `password=…`, `token: …` name the shape of a credential, and
# redacting them cuts the sentence that teaches the rule in half without protecting any value.
PLACEHOLDER = re.compile(r"^(?:<[^<>\s]+>|\$\{?[\w-]+\}?|\{\{?\w*\}?\}|…|\.{3})$")
# A value that is already this tool's redaction marker, with only closing punctuation after it.
REDACTED = re.compile(r"^\[redacted\][`'\"),;:\]}.!?*]*$")
# Punctuation that closes the surrounding example rather than belonging to the value. The value
# capture is greedy, so `Bearer <token>`, arrives with its backtick and comma attached; stripping
# them before the placeholder test keeps the example and its delimiters, and a real secret still
# loses everything but that closing punctuation.
VALUE_TRAILING = "`'\"),;:]}.!?*"
# `authorization` is handled above, so the generic rule cannot eat a scheme name.
SECRET_VALUE = re.compile(
    r"((?:password|passwd|secret|api[_-]?key|access[_-]?key|access[_-]?token|"
    r"private[_-]?key|client[_-]?secret|refresh[_-]?token|token|bearer)"
    r"[ \t]*[:=][ \t]*)([^\r\n]+)",
    re.IGNORECASE)
NUMBER_CLAIM = re.compile(
    r"\b\d[\d.,]*\s*(?:µs|us|ms|ns|%|RPS|rps|req/s|MiB|KiB|MB|KB|GB|tests?)\b")
NUMBER_WORDS = re.compile(
    r"\b(?:median|measured|mean|p50|p99|throughput|latency|cpu/req|alloc\w*|tests?|suite|"
    r"rows?|requests?|reps?)\b", re.IGNORECASE)
DECISION_WORDS = re.compile(
    r"\b(?:must|never|refuse[ds]?|decided|ruling|policy|do not|always|rejected|forbidden)\b",
    re.IGNORECASE)
VERDICT = re.compile(
    r"\b(?:PASS|FAIL|BLOCKED|SURVIVES|REJECTED|exit 0|exit 1)\b")

SECTION_INTEREST = re.compile(
    r"^(?:now|open work|next command|running jobs|open questions|decisions?|rulings?|"
    r"what this policy refuses|limits?|how to read)\b", re.IGNORECASE)

# The decision vocabulary is data, not code paths: a new word is a tuple entry, not a branch.
# English matches as whole words or whole phrases inside a line, case-insensitively. Arabic
# matches after the harakat (U+064B-U+0652) are stripped from both marker and line, so a source
# that writes `مؤجل` and a marker written `مؤجَّل` are the same word. Arabic word boundaries
# tolerate the attached proclitics (و، ب، ل، ك، ف and their `ال` forms) that Arabic prose uses,
# but not an arbitrary stem before the marker, so `قرار` is not found inside `استقرار`.
DECISION_MARKERS = {
    "en": ("ruling", "rulings", "decision", "decisions", "refused", "deliberately refused",
           "non-goal", "non-goals", "blocked", "owner-gated", "do not re-open", "deferred",
           "deferral", "open work", "constraint", "constraints", "the rule:", "must not",
           "cannot be advanced", "requires approval", "no commit", "no push", "no merge",
           "withdrawn", "withdraws", "withdraw", "retracted", "retracts", "refuted", "refutes",
           "superseded", "supersedes", "corrected", "corrects", "correction", "corrections",
           # Directives and requirements state a decision without announcing one: the 2026-11-17
           # audit lost an owner directive ("you must convene ... an internal panel") and an ADR
           # choice ("don't reimplement") that no earlier entry matched.
           "must", "shall", "mandatory", "directive", "required", "requires", "requirement",
           "requirements", "prohibited", "not permitted", "only if", "approved", "approval"),
    "ar": ("قرار", "قرارات", "حكم", "أحكام", "مرفوض", "مرفوضة", "غير هدف", "غير الأهداف",
           "محجوز", "موقوف", "مؤجل", "مؤجَّل", "بقرار المالك", "لا يُعاد", "لا تعاد",
           "لا يُطبَّق", "لا يُبدأ", "شرطان", "قيود", "مسحوب", "سُحب", "سُحبت", "منقوض",
           "نُقض", "نُقضت", "مستبدل", "استُبدل", "استُبدلت", "تصحيح", "صُحّح", "صُحّحت",
           "يجب", "يلزم", "الزامي", "إلزامي", "رفض", "يرفض", "ترفض", "ممنوع", "لا يجوز",
           "يمنع", "يُمنع", "شرط", "شروط"),
}
HARAKAT = re.compile("[\u064B-\u0652]")
# Arabic proclitics that may be attached to the front of a marker word.
ARABIC_PROCLITICS = {"", "و", "ب", "ل", "ك", "ف", "ال", "وال", "بال", "لل", "كال", "فال",
                     "وب", "ول", "ولل", "وبال"}
# A section with at most this many body passages is quoted whole even when no line of it carries
# decision vocabulary: the 2026-11-17 audit lost three critical rulings that sat in short,
# plainly-worded sections (a "Common position" pair of paragraphs, a one-paragraph "First step"
# gate, a three-line crypto rule), and vocabulary cannot be the only reason a passage is quoted.
SHORT_SECTION_PASSAGES = 3
# The per-file cap on quoted decision body lines, printed on each card with decision coverage.
# 577 is the largest need among the ten sources of the 2026-11-17 semantic audit, measured over
# each whole source with the structural rules below (every list item, short sections whole, the
# closing paragraph of a longer unmarked section, all heading levels) rather than a chronology
# window: at 577 none of those ten drops a decision body line. A larger source still declares
# what its cap dropped.
DECISION_LINE_CAP = 577
# How many dropped marker coordinates a card may name before it prints `(+N more)`.
OMITTED_MARKERS_PRINTED = 24
# `SECTIONS.md` prints a section whole or not at all: a long section is dropped, never trimmed.
SECTIONS_SECTION_LIMIT = 120
SECTIONS_TOTAL_LIMIT = 600
BULLET_LINE = re.compile(r"^\s{0,3}(?:[-*+]|\d+[.)])(?:\s+|$)")
ORDERED_ITEM = re.compile(r"^(\s{0,3})(\d+)[.)](?:\s+|$)")

_EN_DECISION = re.compile(
    r"(?<![^\W_])(?:" + "|".join(re.escape(word) for word in
                                 sorted(DECISION_MARKERS["en"], key=len, reverse=True))
    + r")(?![^\W_])", re.IGNORECASE)
_AR_DECISION = tuple((marker, HARAKAT.sub("", marker)) for marker in DECISION_MARKERS["ar"])


class DigestError(Exception):
    pass


def utc_now():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def sha256_file(path, limit=None):
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        remaining = limit
        while True:
            chunk = handle.read(262144 if remaining is None else min(262144, remaining))
            if not chunk:
                break
            digest.update(chunk)
            if remaining is not None:
                remaining -= len(chunk)
                if remaining <= 0:
                    break
    return digest.hexdigest()


def read_text(path, max_kb):
    """The whole file when `max_kb` is None; a chronology is never read only from its head."""
    with path.open("r", encoding="utf-8", errors="replace", newline="") as handle:
        return handle.read() if max_kb is None else handle.read(max_kb * 1024)


def count_lines(path):
    total = 0
    last = b"\n"
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(262144), b""):
            total += chunk.count(b"\n")
            last = chunk[-1:]
    return total if last == b"\n" else total + 1


def lines_outside_fences(text):
    """(line_number, line) for the lines that are not part of a fenced code block.

    A `#` line inside a fence is source code or a shell comment, not a heading: treating it as
    one would split a document at a boundary the source never wrote.
    """
    fence = None
    for number, line in enumerate(text.splitlines(), start=1):
        opening = FENCE.match(line)
        if fence is None:
            if opening:
                fence = opening.group(1)
                continue
            yield number, line
        elif (opening and opening.group(1)[0] == fence[0]
              and len(opening.group(1)) >= len(fence)
              and not line[opening.end():].strip()):
            fence = None


def newest_window(text, newest):
    """(tail, line_offset) for the last `newest` level 1-2 sections of a chronology.

    The tail starts at a heading line, so a paragraph is never cut mid-sentence, and the offset
    keeps every quoted coordinate pointing at the source's own line number.
    """
    starts = [number for number, line in lines_outside_fences(text)
              if (match := HEADING.match(line)) and len(match.group(1)) <= 2]
    if len(starts) <= newest:
        return text, 0
    first = starts[-newest]
    lines = text.splitlines(keepends=True)
    return "".join(lines[first - 1:]), first - 1


def locate_root(start):
    """The repository root: the directory holding .project-governance, found upward."""
    here = Path(start).resolve()
    for candidate in [here] + list(here.parents):
        if (candidate / GOV).is_dir():
            return candidate
    raise DigestError(f"no {GOV} directory at or above {here}")


def load_scope(root, scope_path):
    path = Path(scope_path) if scope_path else root / GOV / DIGESTS / SCOPE_NAME
    if not path.is_file():
        raise DigestError(f"scope not found: {path} (create it, or pass --scope)")
    try:
        scope = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise DigestError(f"scope is unreadable: {path}: {exc}")
    merged = json.loads(json.dumps(DEFAULT_SCOPE))
    merged.update({key: value for key, value in scope.items() if key != "roots"})
    merged["roots"] = scope.get("roots") or []
    if not merged["roots"]:
        raise DigestError(f"scope declares no roots: {path}")
    return merged


def root_label(entry):
    return (entry.get("role") or "root").strip()


def missing_declared_roots(root, scope):
    """(role, base, external) for every declared root the filesystem no longer has."""
    out = []
    for entry in scope["roots"]:
        raw = Path(entry["path"])
        base = raw if raw.is_absolute() else root / raw
        if not base.exists():
            out.append((root_label(entry), base, raw.is_absolute()))
    return out


def iter_sources(root, scope):
    """(role, external, path) for every file the scope declares, in a stable order."""
    global_excluded = set(scope.get("excluded_dirs") or [])
    out = []
    for entry in scope["roots"]:
        role = root_label(entry)
        excluded = global_excluded | set(entry.get("exclude_dirs") or [])
        raw = Path(entry["path"])
        base = raw if raw.is_absolute() else root / raw
        external = raw.is_absolute()
        exts = {ext.lower() for ext in (entry.get("exts") or [".md", ".txt"])}
        recursive = entry.get("recursive", True)
        if base.is_file():
            files = [base]
        elif base.is_dir():
            pattern = "**/*" if recursive else "*"
            files = sorted(path for path in base.glob(pattern)
                           if path.is_file()
                           and path.suffix.lower() in exts
                           and not any(part in excluded
                                       for part in path.relative_to(base).parts)
                           and not _is_digest_output(path))
        else:
            out.append(("__missing_root__", external, role, base))
            continue
        if not recursive:
            files = [path for path in files if path.parent == base]
        for path in files:
            out.append((role, external, path))
    return out


def _is_digest_output(path):
    """Never index the digests themselves: derived output must not feed its own summary."""
    parts = path.parts
    for index, part in enumerate(parts[:-1]):
        if part == GOV and parts[index + 1] == DIGESTS:
            return True
    return False


def rel_label(root, path, external):
    if external:
        return path.resolve().as_posix()
    try:
        return path.resolve().relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def classify(root, path, role, external, scope, text):
    name = path.name
    kind = KIND_BY_EXT.get(path.suffix.lower(), "text")
    if name == "result.txt":
        kind = "transcript"
    elif name == "prompt.md":
        kind = "brief"
    status = "live"
    if kind in {"transcript", "brief"}:
        status = "transcript"
    elif kind in {"table", "records", "json"}:
        status = "data"
    elif external or role.startswith("external"):
        status = "external"
    elif DATED_RE.search(name) or any(part in DATED_DIRS for part in path.parts):
        status = "dated"
    try:
        size = path.stat().st_size
    except OSError:
        size = 0
    chronology = (kind == "markdown" and size > scope["chronology_kb"] * 1024)
    return {"kind": kind, "status": status, "chronology": chronology}


def first_heading(text):
    for _number, line in lines_outside_fences(text):
        match = HEADING.match(line)
        if match:
            return match.group(2).strip()
    return ""


def headings_of(text, newest=None):
    titles = []
    for _number, line in lines_outside_fences(text):
        match = HEADING.match(line)
        if match:
            titles.append((len(match.group(1)), match.group(2).strip()))
    if newest:
        titles = titles[-newest:]
    return titles


def sections_of(text):
    """(title, line_number, body_lines) for level 1-2 headings outside fences."""
    out = []
    current = None
    body = []
    fence = None
    for number, line in enumerate(text.splitlines(), start=1):
        opening = FENCE.match(line)
        if fence is not None:
            if (opening and opening.group(1)[0] == fence[0]
                    and len(opening.group(1)) >= len(fence)
                    and not line[opening.end():].strip()):
                fence = None
            if current is not None:
                body.append(line)
            continue
        if opening:
            fence = opening.group(1)
            if current is not None:
                body.append(line)
            continue
        match = HEADING.match(line)
        if match and len(match.group(1)) <= 2:
            if current is not None:
                out.append((current[0], current[1], body))
            current = (match.group(2).strip(), number)
            body = []
        elif current is not None:
            body.append(line)
    if current is not None:
        out.append((current[0], current[1], body))
    return out


def strip_markdown(line):
    text = re.sub(r"^\s*(?:[-*+]|\d+[.)])\s+", "", line)
    text = re.sub(r"`([^`]*)`", r"\1", text)
    text = re.sub(r"[*_]{1,3}([^*_]+)[*_]{1,3}", r"\1", text)
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    return " ".join(text.split())


def prose_blocks(text):
    """(line_number, joined_paragraph) outside fences, headings and tables.

    A hard-wrapped paragraph is one quotation. Taking a single physical line would print a
    sentence cut in half, which is the one thing a digest may not do.
    """
    out = []
    buffer = []
    start = None
    in_fence = False

    def flush():
        nonlocal start
        if buffer:
            out.append((start, " ".join(buffer)))
            del buffer[:]
        start = None

    for number, raw in enumerate(text.splitlines(), start=1):
        if FENCE.match(raw):
            in_fence = not in_fence
            flush()
            continue
        if in_fence:
            continue
        stripped = raw.strip()
        if not stripped:
            flush()
            continue
        if HEADING.match(raw) or stripped.startswith(("|", "<!--")):
            flush()
            continue
        stripped = re.sub(r"^(?:>\s?)+", "", stripped)
        marker = re.match(r"^(?:[-*+]|\d+[.)])\s+", stripped)
        if marker:
            flush()
            stripped = stripped[marker.end():]
        if not stripped:
            continue
        if start is None:
            start = number
        buffer.append(stripped)
    flush()
    return out


def _arabic_contains(text, marker):
    """True when `marker` is a whole Arabic word in `text`, allowing an attached proclitic."""
    if not marker:
        return False
    start = text.find(marker)
    while start >= 0:
        end = start + len(marker)
        if not text[end:end + 1].isalnum():
            run = ""
            index = start - 1
            while index >= 0 and text[index].isalpha():
                run = text[index] + run
                index -= 1
            if run in ARABIC_PROCLITICS:
                return True
        start = text.find(marker, start + 1)
    return False


def decision_markers_in(line):
    """The vocabulary entries `line` carries; empty when the line states no decision."""
    found = list(_EN_DECISION.findall(line))
    normalised = HARAKAT.sub("", line)
    for marker, stripped in _AR_DECISION:
        if _arabic_contains(normalised, stripped):
            found.append(marker)
    return found


def _interrupts(line, list_indent):
    """True when `line` starts a new block instead of continuing the one being read.

    An ordered marker interrupts a paragraph only when it starts at 1 (CommonMark), so a wrapped
    line such as `2750) and max start wait` is prose and must not be cut into a list item; inside
    a list, an item marker at the list's own indentation starts the next item.
    """
    if not BULLET_LINE.match(line):
        return False
    ordered = ORDERED_ITEM.match(line)
    if ordered is None:
        return True
    return int(ordered.group(2)) == 1 or (
        list_indent is not None and len(ordered.group(1)) == list_indent)


def _passage(kind, number, block):
    kept = [line.rstrip() for line in block]
    markers = []
    hits = set()
    for index, line in enumerate(kept):
        found = decision_markers_in(line)
        if found:
            markers.append(number + index)
            hits.update(found)
    return {"kind": kind, "start": number, "lines": kept, "markers": markers,
            "hits": hits}


def passages_of(text, offset=0):
    """(kind, start, lines, marker_lines) per block, with the source's own coordinates.

    A passage is the unit the policy may quote: a heading line, one list item (with its wrapped
    continuation lines), one table row, one fenced block, or one prose paragraph. A marker inside
    such a block is covered by quoting that block whole; a paragraph is never cut at a wrap.
    """
    out = []
    lines = text.splitlines()
    total = len(lines)
    index = 0
    while index < total:
        raw = lines[index]
        number = index + 1 + offset
        stripped = raw.strip()
        opening = FENCE.match(raw)
        if opening:
            fence = opening.group(1)
            block = [raw]
            closed = False
            index += 1
            while index < total:
                block.append(lines[index])
                closing = FENCE.match(lines[index])
                index += 1
                if (closing and closing.group(1)[0] == fence[0]
                        and len(closing.group(1)) >= len(fence)
                        and not block[-1][closing.end():].strip()):
                    closed = True
                    break
            passage = _passage("code", number, block)
            passage["closed"] = closed
            out.append(passage)
            continue
        if not stripped or THEMATIC_BREAK.match(raw):
            index += 1
            continue
        if HEADING.match(raw):
            out.append(_passage("heading", number, [raw]))
            index += 1
            continue
        if stripped.startswith("|"):
            out.append(_passage("table", number, [raw]))
            index += 1
            continue
        block = [raw]
        list_indent = (len(raw) - len(raw.lstrip(" "))) if BULLET_LINE.match(raw) else None
        index += 1
        while index < total:
            nxt = lines[index]
            if (not nxt.strip() or HEADING.match(nxt) or FENCE.match(nxt)
                    or THEMATIC_BREAK.match(nxt)
                    or nxt.strip().startswith("|") or _interrupts(nxt, list_indent)):
                break
            block.append(nxt)
            index += 1
        if BULLET_LINE.match(raw):
            out.append(_passage("bullet", number, block))
            continue
        out.append(_passage("prose", number, block))
    return out


def _heading_parts(passage):
    """(level, title) from a heading passage, tolerant of an empty title.

    `passages_of` strips trailing whitespace from every kept line, so `"##   "` is stored as
    `"##"`; the level is counted from the leading hashes rather than re-matched.
    """
    line = passage["lines"][0]
    level = len(line) - len(line.lstrip("#"))
    return level, line[level:].strip()


def _section_entries(passages):
    """(heading passage or None, body passages) per section, in document order.

    A passage belongs to the innermost heading enclosing it, at any heading level, so a `###`
    subsection owns its own lines instead of collapsing into its `##` parent; text before the
    first heading belongs to a preamble entry whose heading is None.
    """
    entries = []
    by_start = {}
    for passage in passages:
        if passage["kind"] == "heading":
            section = {"heading": passage, "body": []}
            by_start[passage["start"]] = section
            entries.append(section)
    preamble = {"heading": None, "body": []}
    stack = []
    for passage in passages:
        if passage["kind"] == "heading":
            level = _heading_parts(passage)[0]
            while stack and stack[-1][0] >= level:
                stack.pop()
            stack.append((level, passage))
            continue
        if stack:
            by_start[stack[-1][1]["start"]]["body"].append(passage)
        else:
            preamble["body"].append(passage)
    if preamble["body"]:
        entries.insert(0, preamble)
    return entries


def _apply_cap(entries):
    """Quote each planned passage whole while the per-file line cap allows; never split one.

    The cap is spent in rounds: every decision-bearing section gets its strongest passage
    before any section gets a second one, and its second before any section gets a third. A
    cap spent purely on global weight lets a dense source such as `OWNER_VISION.md` spend
    all forty lines on one section and leave another section at zero quoted lines - the exact
    shape the semantic audit recorded as a lost decision, only reported instead of silent.
    Within a section the strongest evidence goes first: a passage that matched a long ruling
    phrase (`deliberately refused`, `cannot be advanced`, `بقرار المالك`) counts before one
    that matched a single generic word (`decision`, `constraints`). Ties fall back to the
    number of distinct markers, then to document order. Headings are pointers, cost nothing,
    and are always printed. A passage that does not fit is dropped whole and the next one in
    that section is tried in the same round.
    """
    def weight(passage):
        longest = max((len(hit) for hit in passage["hits"]), default=0)
        return (-longest, -len(passage["hits"]), passage["start"])

    def size_of(passage):
        return 0 if passage["kind"] == "heading" else len(passage["lines"])

    used = 0

    def fits(passage):
        return used + size_of(passage) <= DECISION_LINE_CAP

    def take(passage):
        nonlocal used
        passage["quoted"] = True
        used += size_of(passage)

    pending = [sorted(entry["passages"], key=weight) for entry in entries]
    progressed = True
    while progressed:
        progressed = False
        for queue in pending:
            while queue:
                passage = queue.pop(0)
                if fits(passage):
                    take(passage)
                    progressed = True
                    break
                passage["quoted"] = False
    omitted = sum(size_of(passage) for entry in entries for passage in entry["passages"]
                  if passage["quoted"] is False and passage["kind"] != "heading")
    capped = {passage["start"] for entry in entries for passage in entry["passages"]
              if passage["quoted"] is False and passage["markers"]}
    for entry in entries:
        entry["quoted"] = sum(len(passage["lines"]) for passage in entry["passages"]
                              if passage.get("quoted") and passage["kind"] != "heading")
    return omitted, capped


def decision_coverage(text, offset=0):
    """The decision-bearing passages of one source, in document order.

    Three rules decide what is quoted, and the first two do not depend on vocabulary at all:

    - Every list item is quoted wherever it sits. A numbered work order, a three-line security
      rule and a defensive-networking bullet carry their ruling in the item itself, and the
      2026-11-17 audit recorded one lost item per shape because no line of it matched the
      decision vocabulary.
    - A section with at most `SHORT_SECTION_PASSAGES` body passages is quoted whole. A short
      section states one thing; a two-paragraph "Common position" or a one-paragraph "First
      step" is a decision even when it never uses the word.
    - A decision-bearing section - its heading or a body line carries a marker - is quoted whole
      as well: every prose paragraph, list item and table row, plus any fenced code passage that
      carries a marker. This third rule catches a long section whose ruling is stated in words.

    A passage belongs to the innermost heading enclosing it, so nesting a subsection does not
    duplicate its lines into the parent. A long section with no marker contributes its list items
    and the paragraph that closes it. `capped` holds the start lines of the marker passages the cap
    dropped; `omitted` is the number of body lines it dropped.
    """
    passages = passages_of(text, offset)
    entries = []
    for section in _section_entries(passages):
        heading = section["heading"]
        body = section["body"]
        title = _heading_parts(heading)[1] if heading else "preamble"
        heading_marked = bool(heading and heading["markers"])
        body_marked = any(passage["markers"] for passage in body)
        if heading_marked or body_marked or len(body) <= SHORT_SECTION_PASSAGES:
            # Every prose paragraph of such a section is quoted, not only its first: a condition,
            # a boundary or a withdrawn reading usually sits in a later paragraph that carries no
            # vocabulary word of its own, and the audit recorded exactly those as lost decisions.
            chosen = [passage for passage in body
                      if passage["kind"] in {"prose", "bullet", "table"}
                      or bool(passage["markers"])]
        else:
            # A long section with no marker still ends on its own terms: its closing paragraph
            # is where a document often states the rule that governs everything above it (the
            # roadmap's "No track below may add a hunk ... the numbers are gate identities"),
            # so it is quoted with the list items instead of being dropped with the prose.
            chosen = [passage for passage in body if passage["kind"] == "bullet"]
            tail = next((passage for passage in reversed(body)
                         if passage["kind"] == "prose"), None)
            if tail is not None and all(tail is not passage for passage in chosen):
                chosen.append(tail)
                chosen.sort(key=lambda passage: passage["start"])
        if heading_marked:
            # A marker heading is quoted verbatim; an ordinary heading is named by the card's
            # own `###` line, which already carries the coordinate.
            chosen.insert(0, heading)
        entries.append({"label": title,
                        "line": heading["start"] if heading else chosen[0]["start"],
                        "passages": chosen})
    entries.sort(key=lambda entry: entry["line"])
    if not any(entry["passages"] for entry in entries):
        # Nothing anywhere: a title-only source has no decision block at all. Every section of a
        # source that does have one is listed, including a section that contributed zero lines,
        # so the Coverage table cannot hide a section by omitting its row.
        return {"entries": [], "passages": passages, "capped": set(), "omitted": 0}
    omitted, capped = _apply_cap(entries)
    return {"entries": entries, "passages": passages, "capped": capped, "omitted": omitted}


def coverage_lines(label, coverage):
    """The card's decision block: quoted passages with coordinates, then the accounting table."""
    lines = ["## Decision coverage (verbatim)", ""]
    for entry in coverage["entries"]:
        printed = [passage for passage in entry["passages"] if passage.get("quoted")]
        if not printed:
            # Nothing survived the cap: the Coverage row below still accounts for the section.
            continue
        first = printed[0]
        heading_printed = (first["kind"] == "heading"
                           and first["start"] == entry["line"])
        if not heading_printed:
            lines += [f"### {entry['label']} - `{label}:{entry['line']}`", ""]
        for passage in printed:
            block = list(passage["lines"])
            coordinate = f"`{label}:{passage['start']}`"
            if passage["kind"] == "code":
                note = ""
                if not passage["closed"]:
                    # This delimiter is display metadata, not a quoted source line.
                    block.append(FENCE.match(block[0]).group(1))
                    note = " (closing fence added for display)"
                lines += block + ["", f"- source: {coordinate}{note}", ""]
            else:
                block[-1] = f"{block[-1]} - {coordinate}"
                lines += block + [""]
    lines += ["## Coverage", "", "| passage | source line | quoted lines |", "|---|---|---|"]
    for entry in coverage["entries"]:
        title = entry["label"].replace("|", "\\|")
        lines.append(f"| {title} | {entry['line']} | {entry['quoted']} |")
    lines += ["", f"per-file cap: {DECISION_LINE_CAP} quoted decision lines"]
    if coverage["omitted"]:
        lines.append(f"omitted by cap: {coverage['omitted']}")
    if coverage["capped"]:
        # List up to OMITTED_MARKERS_PRINTED coordinates, then count the remaining omissions.
        dropped = sorted(coverage["capped"])
        listed = ", ".join(f":{line}" for line in dropped[:OMITTED_MARKERS_PRINTED])
        more = len(dropped) - OMITTED_MARKERS_PRINTED
        lines.append(f"omitted markers: {listed}" + (f" (+{more} more)" if more > 0 else ""))
    lines.append("")
    return lines


def fact_lines(text, per_kind=4, total=10):
    """Verbatim passages worth quoting, each with the line its paragraph starts on."""
    picked = []
    seen = set()
    for number, block in prose_blocks(text):
        if redact(block) != block:
            continue
        quote = block
        if len(quote) < 24:
            continue
        if quote in seen:
            continue
        text_kind = None
        if DECISION_WORDS.search(quote):
            text_kind = "decision"
        elif NUMBER_CLAIM.search(quote) and NUMBER_WORDS.search(quote):
            text_kind = "number"
        elif VERDICT.search(quote):
            text_kind = "verdict"
        if not text_kind:
            continue
        if sum(1 for row in picked if row[2] == text_kind) >= per_kind:
            continue
        seen.add(quote)
        picked.append((number, quote, text_kind))
        if len(picked) >= total:
            break
    return picked


def gist_of(text, offset):
    """(line, quotation) for the first real paragraph; every card sentence carries its line."""
    for number, block in prose_blocks(text):
        quote = block
        if len(quote) >= 40:
            return number + offset, quote
    return None


def redact(text):
    """A credential value never leaves its file; a protocol example keeps its scheme."""
    def kept(raw, first):
        # A diagnostic may redact a line that a card already redacted; the marker itself must
        # survive unchanged instead of being redacted and re-closed as `[redacted]]`. A
        # placeholder is an example the document is allowed to print. A label that closes its
        # own inline code span (`password:` at the end of a sentence) has no value behind the
        # colon: the lone backtick is the delimiter, and redacting there deletes the rest of
        # the rule the label teaches.
        core = raw.rstrip(VALUE_TRAILING + " \t")
        lone_close = raw.startswith("`") and raw.count("`") == 1 and (
            len(raw) == 1 or not raw[1].isalnum())
        return (core == "" or REDACTED.match(raw) or PLACEHOLDER.match(first)
                or lone_close)

    def auth(match):
        scheme = match.group(2) or ""
        raw = match.group(3)
        first = raw.split(None, 1)[0].rstrip(VALUE_TRAILING)
        if not scheme and re.fullmatch(AUTH_SCHEME, first, re.IGNORECASE):
            # `Authorization: Bearer` with no value is protocol vocabulary, not a secret.
            return match.group(0)
        if kept(raw, first):
            return match.group(0)
        core = raw.rstrip(VALUE_TRAILING + " \t")
        return match.group(1) + scheme + "[redacted]" + raw[len(core):]

    def value(match):
        raw = match.group(2)
        first = raw.split(None, 1)[0].rstrip(VALUE_TRAILING)
        if kept(raw, first):
            return match.group(0)
        core = raw.rstrip(VALUE_TRAILING + " \t")
        return match.group(1) + "[redacted]" + raw[len(core):]

    text = AUTH_VALUE.sub(auth, text)
    return SECRET_VALUE.sub(value, text)


def data_facts(path, kind, role, external, label):
    if kind == "table":
        header = read_text(path, 4).splitlines()[:1]
        rows = max(count_lines(path) - 1, 0)
        columns = [cell.strip() for cell in (header[0] if header else "").split(",") if cell.strip()]
        return redact(f"{rows} data row(s); columns: {', '.join(columns[:12])}" + (
            " (first 12)" if len(columns) > 12 else ""))
    if kind == "records":
        first = ""
        for line in read_text(path, 64).splitlines():
            if line.strip():
                first = line.strip()
                break
        rows = count_lines(path)
        keys = ""
        try:
            keys = ", ".join(list(json.loads(first))[:12])
        except (ValueError, TypeError):
            keys = "unparsed first record"
        return redact(f"{rows} record(s); keys of the first: {keys}")
    return ""


def card_name(role, label):
    stem = label
    for suffix in (".md", ".txt", ".csv", ".jsonl", ".json"):
        if stem.lower().endswith(suffix):
            stem = stem[:-len(suffix)]
            break
    safe = stem.replace(":/", "-").replace("/", "__").replace("\\", "__").replace(":", "-")
    return f"{role}__{safe}".replace("..", "_")


def build_card(record, text, offset, headings, full):
    """`text`/`offset` are the facts window; decisions are read from `full` - a chronology's
    window keeps facts newest-first, but an early standing rule is still a standing rule."""
    lines = [f"# {record['title'] or record['label']}", "",
             "<!-- derived card; the source is authoritative. "
             "Rebuild: python -B .project-governance/tools/digest_corpus.py build -->", "",
             f"- source: `{record['label']}`",
             f"- role: {record['role']} / kind: {record['kind']} / status: {record['status']}",
             f"- size: {record['kib']:.1f} KiB, {record['lines']} line(s), "
             f"sha256 `{record['sha'][:12]}`",
             f"- modified: {record['modified']}"]
    if record.get("alias_of"):
        lines.append(f"- alias of: `{record['alias_of']}` (byte-identical; not summarized twice)")
    if record.get("data_facts"):
        lines.append(f"- data: {record['data_facts']}")
    lines.append("")
    if record["kind"] == "transcript":
        head = next((strip_markdown(line) for line in text.splitlines() if line.strip()), "")
        lines += ["## Transcript", "", f"- first line: {head[:240] or '(empty)'}", ""]
        lines += ["The durable lesson belongs in `agent-team/jobs/digest.md` and the register; "
                  "this card only proves the transcript exists and where it is.", ""]
        return lines
    gist = gist_of(text, offset)
    if gist:
        number, sentence = gist
        # A chronology's facts window starts at its newest section, not at the file's first
        # paragraph; naming the window keeps the label true.
        gist_label = ("## Gist (first paragraph of the read window, verbatim)"
                      if record["chronology"] else "## Gist (first paragraph, verbatim)")
        lines += [gist_label, "",
                  f"- {sentence} - `{record['label']}:{number}`", ""]
    if headings:
        if record["chronology"]:
            lines += [f"## Headings (newest {len(headings)} of a chronology)", ""]
        else:
            lines += ["## Headings", ""]
        lines += [f"- {'#' * min(level, 3)} {title}" for level, title in headings] + [""]
    facts = fact_lines(text)
    if facts:
        lines += ["## Key lines (verbatim)", ""]
        for number, sentence, text_kind in facts:
            lines.append(f"- [{text_kind}] {sentence} - "
                         f"`{record['label']}:{number + offset}`")
        lines.append("")
    coverage = decision_coverage(full, 0)
    if coverage["entries"]:
        lines += coverage_lines(record["label"], coverage)
    return lines


def build(root, scope_path):
    scope = load_scope(root, scope_path)
    missing_roots = missing_declared_roots(root, scope)
    broken = [row for row in missing_roots if not row[2]]
    if broken:
        # Refuse before touching derived output: a skipped repository root would read as a
        # smaller but complete corpus.
        for role, base, _external in broken:
            print(f"FAIL  declared repository root missing: {role} {base}", file=sys.stderr)
        print("FAIL  refusing to build a digest that silently skips a declared repo root.",
              file=sys.stderr)
        return 2
    team = root / GOV / "agent-team"
    if team.is_dir() and str(team) not in sys.path:
        sys.path.insert(0, str(team))
    out_dir = root / GOV / DIGESTS
    cards_dir = out_dir / "cards"
    if cards_dir.is_dir():
        shutil.rmtree(cards_dir)
    cards_dir.mkdir(parents=True, exist_ok=True)

    records = []
    by_hash = {}
    missing_roots = []
    for item in iter_sources(root, scope):
        if item[0] == "__missing_root__":
            continue
        role, external, path = item
        label = rel_label(root, path, external)
        try:
            size = path.stat().st_size
            sha = sha256_file(path)
            modified = datetime.fromtimestamp(path.stat().st_mtime, timezone.utc).strftime(
                "%Y-%m-%d")
        except OSError as exc:
            print(f"WARN  unreadable source: {label}: {exc}", file=sys.stderr)
            continue
        max_kb = scope["max_read_kb"]
        head_kb = 4 if path.name == "result.txt" else max_kb
        info = classify(root, path, role, external, scope, "")
        full = redact(read_text(path, None if info["chronology"] else head_kb))
        if info["chronology"]:
            text, offset = newest_window(full, scope["chronology_newest_sections"])
        else:
            text, offset = full, 0
        title = first_heading(full)
        lines = count_lines(path)
        record = {
            "role": role, "external": external, "label": label, "kind": info["kind"],
            "status": info["status"], "chronology": info["chronology"],
            "kib": size / 1024.0, "sha": sha, "lines": lines, "modified": modified,
            "title": title, "alias_of": by_hash.get(sha, ""),
            "data_facts": data_facts(path, info["kind"], role, external, label),
        }
        by_hash.setdefault(sha, label)
        if record["alias_of"]:
            record["status"] = "mirror"
        records.append(record)
        if record["status"] not in {"data", "mirror"}:
            record["card"] = card_name(role, label) + ".md"
            headings = headings_of(full, newest=scope["chronology_newest_sections"]) \
                if record["chronology"] else headings_of(text, newest=14)
            body = build_card(record, text, offset, headings, full)
            (cards_dir / record["card"]).write_text("\n".join(body) + "\n", encoding="utf-8",
                                                    newline="\n")

    write_index(out_dir, records, missing_roots, scope)
    write_facts(out_dir, records)
    write_sections(root, out_dir, records, scope)
    write_sources(out_dir, records)
    write_manifest(out_dir, records, scope, scope_path)
    aliases = [record for record in records if record["alias_of"]]
    print(f"[SUCCESS] {GOV}/{DIGESTS}: {len(records)} source(s), "
          f"{len(records) - len(aliases)} unique, {len(aliases)} mirror(s), "
          f"{sum(record['kib'] for record in records):.0f} KiB indexed, "
          f"{len([record for record in records if record.get('card')])} card(s).")
    for role, base, external in missing_roots:
        where = "external" if external else "repository"
        print(f"WARN  {where} root missing: {role} {base}", file=sys.stderr)
    print("   next: read .project-governance/digests/INDEX.md; "
          "`check` after any source changes.")
    return 0


def _index_table(lines, title, rows, note):
    lines.append(f"## {title} ({len(rows)})")
    lines.append("")
    if note:
        lines += [note, ""]
    if not rows:
        lines += ["(none)", ""]
        return
    lines += ["| source | role | KiB | lines | hook |", "|---|---|---|---|---|"]
    for record in rows:
        hook = record["title"] or "(no heading)"
        hook = hook.replace("|", "\\|")[:110]
        source = record["label"]
        if record.get("card"):
            source = f"[`{source}`](cards/{record['card']})"
        lines.append(f"| {source} | {record['role']} | {record['kib']:.1f} | "
                     f"{record['lines']} | {hook} |")
    lines.append("")


def write_index(out_dir, records, missing_roots, scope):
    live = [record for record in records if record["status"] == "live"]
    dated = [record for record in records if record["status"] == "dated"]
    external = [record for record in records if record["status"] == "external"]
    transcripts = [record for record in records if record["status"] == "transcript"]
    data = [record for record in records if record["status"] == "data"]
    mirrors = [record for record in records if record["status"] == "mirror"]
    lines = [
        "# Corpus index (derived)", "",
        f"Built {utc_now()} from {len(records)} source(s) in "
        f"{len(scope['roots'])} declared root(s). "
        f"{sum(record['kib'] for record in records):.0f} KiB indexed.", "",
        "Policy: `notes/2026-11-16-summarization-policy.md`. "
        "Rebuild: `python -B .project-governance/tools/digest_corpus.py build`. "
        "Verify: `python -B .project-governance/tools/digest_corpus.py check`.", "",
        "## How to read this", "",
        "- \"what is true now\" - the `live` table, then the governance rules in `WISDOM.md`.",
        "- \"what was measured\" - the `dated` table: each row belongs to the tree it ran on.",
        "- \"what is still open\" - `SECTIONS.md`, which quotes the handoff and decision sections.",
        "- \"where did this number come from\" - `FACTS.md`, every line with `path:line`.",
        "- \"is this copy or the original\" - the mirror table proves identity by sha256.", "",
    ]

    def table(title, rows, note):
        _index_table(lines, title, rows, note)

    table("live", live, "These may be quoted in the present tense.")
    table("dated", dated, "Each of these states what was true for its own tree; cite the date "
                          "with the number.")
    table("external", external, "Scratch evidence under `C:/tmp`. Purgeable; a missing file is a "
                                "warning, not a lost record.")
    table("transcripts", transcripts, "Agent job event streams; keep the first line, not the "
                                      "stream.")
    if mirrors:
        lines += [f"## mirrors ({len(mirrors)})", "",
                  "Byte-identical to another path in this index, so not summarized twice:", ""]
        for record in mirrors:
            lines.append(f"- `{record['label']}` = `{record['alias_of']}` "
                         f"({record['kib']:.1f} KiB, sha256 `{record['sha'][:12]}`)")
        lines.append("")
    if data:
        lines += [f"## data ({len(data)})", "",
                  "Counted, never interpreted: a statistic that matters must already be in a "
                  "report.", "",
                  "| source | role | KiB | what the file holds |", "|---|---|---|---|"]
        for record in data:
            facts = (record.get("data_facts") or "").replace("|", "\\|")[:120]
            lines.append(f"| `{record['label']}` | {record['role']} | {record['kib']:.1f} | "
                         f"{facts} |")
        lines.append("")
    if missing_roots:
        lines += ["## declared but absent", ""]
        for role, base, external in missing_roots:
            where = "external" if external else "repository"
            lines.append(f"- {role}: `{base}` ({where}; the digest skips it)")
        lines.append("")
    (out_dir / "INDEX.md").write_text("\n".join(lines), encoding="utf-8", newline="\n")


def write_facts(out_dir, records):
    lines = ["# Facts (derived, verbatim)", "",
             "Every line below is a sentence the source wrote, with its coordinate. "
             "Grouped by role; the source stays authoritative.", ""]
    total = 0
    for record in records:
        if not record.get("card") or total >= 400:
            continue
        path = out_dir / "cards" / record["card"]
        if not path.is_file():
            continue
        body = path.read_text(encoding="utf-8")
        key = body.split("## Key lines (verbatim)", 1)
        if len(key) < 2:
            continue
        rows = [row for row in key[1].splitlines() if row.startswith("- [")]
        if not rows:
            continue
        lines += [f"## {record['role']}: `{record['label']}`", ""]
        for row in rows:
            lines.append(row)
            total += 1
            if total >= 400:
                break
        lines.append("")
    (out_dir / "FACTS.md").write_text("\n".join(lines), encoding="utf-8", newline="\n")


def write_sections(root, out_dir, records, scope):
    lines = ["# Structured sections (derived, verbatim)", "",
             "The parts of the corpus that answer \"what is open\", \"what was decided\" and "
             "\"what runs now\", quoted in place rather than paraphrased; each heading carries "
             "the coordinate of the first line it quotes.", ""]
    budget = SECTIONS_TOTAL_LIMIT
    for record in records:
        if record["kind"] != "markdown" or record["status"] in {"data", "mirror"}:
            continue
        try:
            text = redact(read_text(root / record["label"], None) if not record["external"]
                          else read_text(Path(record["label"]), None))
        except OSError:
            continue
        matches = [(title, number, body) for title, number, body in sections_of(text)
                   if SECTION_INTEREST.match(title)]
        # A chronology is read newest-first: the last matching sections are the current ones.
        if record["chronology"]:
            matches = matches[-4:]
        else:
            matches = matches[:4]
        for title, number, body in matches:
            quoted = [line.rstrip() for line in body if line.strip()]
            if not quoted:
                continue
            # A section that does not fit is dropped whole and the next is tried: a digest may
            # never print part of a passage with a count instead of the passage.
            if len(quoted) > SECTIONS_SECTION_LIMIT or len(quoted) > budget:
                continue
            # The coordinate names the first quoted line, not the heading above it.
            first = next(index for index, line in enumerate(body) if line.strip())
            lines += [f"## {title} - `{record['label']}:{number + 1 + first}`", ""]
            lines += quoted + [""]
            budget -= len(quoted)
    (out_dir / "SECTIONS.md").write_text("\n".join(lines), encoding="utf-8", newline="\n")


def write_sources(out_dir, records):
    rows = ["role,status,kind,path,alias_of,kib,lines,modified,sha256,title"]
    for record in records:
        title = (record["title"] or "").replace('"', "'")
        rows.append(",".join([
            record["role"], record["status"], record["kind"], f'"{record["label"]}"',
            f'"{record["alias_of"]}"', f"{record['kib']:.1f}", str(record["lines"]),
            record["modified"], record["sha"], f'"{title}"',
        ]))
    (out_dir / "sources.csv").write_text("\n".join(rows) + "\n", encoding="utf-8", newline="\n")


ARTIFACTS = ("INDEX.md", "FACTS.md", "SECTIONS.md", "sources.csv")


def artifact_hashes(out_dir):
    """sha256 of every derived file, so `check` can tell a stale digest from a hand-edited one."""
    hashes = {}
    for name in ARTIFACTS:
        path = out_dir / name
        if path.is_file():
            hashes[name] = sha256_file(path)
    cards = out_dir / "cards"
    if cards.is_dir():
        for path in sorted(cards.glob("*.md")):
            hashes[f"cards/{path.name}"] = sha256_file(path)
    return hashes


def write_manifest(out_dir, records, scope, scope_path):
    manifest = {
        "tool": "digest_corpus.py",
        "built": utc_now(),
        "policy": "notes/2026-11-16-summarization-policy.md",
        "scope": Path(scope_path).name if scope_path else f"{GOV}/{DIGESTS}/{SCOPE_NAME}",
        "sources": [{
            "path": record["label"], "role": record["role"], "external": record["external"],
            "status": record["status"], "sha256": record["sha"], "size": record["kib"] * 1024.0,
        } for record in records],
        "artifacts": artifact_hashes(out_dir),
    }
    (out_dir / MANIFEST_NAME).write_text(json.dumps(manifest, indent=2) + "\n",
                                         encoding="utf-8", newline="\n")


def manifest_problem(manifest):
    """Why the manifest cannot be trusted, or '' when it can. Shape errors are exit 2."""
    if not isinstance(manifest, dict):
        return "the manifest is not a JSON object"
    sources = manifest.get("sources")
    if not isinstance(sources, list):
        return "the manifest has no `sources` list"
    for index, entry in enumerate(sources):
        if not isinstance(entry, dict):
            return f"sources[{index}] is not an object"
        if not isinstance(entry.get("path"), str) or not entry["path"]:
            return f"sources[{index}] carries no `path`"
        if not isinstance(entry.get("external"), bool):
            return f"sources[{index}] (`{entry['path']}`) carries no boolean `external`"
        if not isinstance(entry.get("sha256"), str) or not entry["sha256"]:
            return f"sources[{index}] (`{entry['path']}`) carries no `sha256`"
    artifacts = manifest.get("artifacts")
    if not isinstance(artifacts, dict):
        return "the manifest has no `artifacts` map - built by an older tool; rebuild"
    for name, sha in artifacts.items():
        if not isinstance(name, str) or not isinstance(sha, str):
            return "the manifest `artifacts` map is not name -> sha256"
    return ""


def decision_region(card_text):
    """The card's decision-coverage block; a coordinate elsewhere in the card is not coverage.

    Only whole structural headings delimit it; fenced source lines are not card headings.
    """
    lines = card_text.splitlines()
    headings = [p for p in passages_of(card_text) if p["kind"] == "heading"]
    start = None
    for heading in headings:
        if heading["lines"][0] == "## Decision coverage (verbatim)":
            start = heading["start"]
    if start is None:
        return ""
    end = len(lines)
    for heading in headings:
        if heading["start"] > start and heading["lines"][0] == "## Coverage":
            end = heading["start"] - 1
            break
    return "\n".join(lines[start:end])


def unquoted_decision_lines(label, text, offset, card_text):
    """Marker lines whose enclosing passage the card does not quote and the cap does not excuse."""
    text = redact(text)
    coverage = decision_coverage(text, offset)
    region = decision_region(card_text)
    window = text.splitlines()
    gaps = []
    for passage in coverage["passages"]:
        if not passage["markers"] or passage["start"] in coverage["capped"]:
            continue
        if f"`{label}:{passage['start']}`" in region:
            continue
        for number in passage["markers"]:
            local = number - offset - 1
            source_line = window[local].strip() if 0 <= local < len(window) else ""
            gaps.append(f"decision marker unquoted: {label}:{number} {source_line[:60]}")
    return gaps


def check(root, scope_path):
    scope = load_scope(root, scope_path)
    out_dir = root / GOV / DIGESTS
    path = out_dir / MANIFEST_NAME
    if not path.is_file():
        print(f"FAIL  manifest missing: {path}; run `build` first.", file=sys.stderr)
        return 2
    try:
        manifest = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        print(f"FAIL  manifest unreadable: {path}: {exc}", file=sys.stderr)
        return 2
    problem = manifest_problem(manifest)
    if problem:
        print(f"FAIL  manifest unusable: {problem}.", file=sys.stderr)
        return 2

    recorded = {entry["path"]: entry for entry in manifest["sources"]}
    stale, warnings = [], []
    current = set()
    for item in iter_sources(root, scope):
        if item[0] == "__missing_root__":
            role, base, external = item[2], item[3], item[1]
            if external:
                warnings.append(f"external root absent (scratch): {role} {base}")
            else:
                stale.append(f"declared repository root is missing: {role} {base}")
            continue
        role, external, source = item
        label = rel_label(root, source, external)
        current.add(label)
        entry = recorded.get(label)
        if entry is None:
            if external:
                warnings.append(f"external source new since the last build: {label}")
            else:
                stale.append(f"source new since the last build: {label}")
            continue
        try:
            fresh = sha256_file(source) == entry["sha256"]
        except OSError as exc:
            stale.append(f"source unreadable: {label}: {exc}")
            continue
        if fresh:
            continue
        if external:
            warnings.append(f"external source changed (scratch): {label}")
        else:
            stale.append(f"content changed: {label}")

    for label, entry in recorded.items():
        if label in current:
            continue
        if entry["external"]:
            warnings.append(f"external source gone (scratch): {label}")
        else:
            stale.append(f"source gone: {label}")

    for name, sha in manifest["artifacts"].items():
        artifact = out_dir / name
        if not artifact.is_file():
            stale.append(f"derived artifact missing: {name}")
            continue
        try:
            if sha256_file(artifact) != sha:
                stale.append(f"derived artifact edited by hand: {name}")
        except OSError as exc:
            stale.append(f"derived artifact unreadable: {name}: {exc}")
    for name in sorted(set(artifact_hashes(out_dir)) - set(manifest["artifacts"])):
        stale.append(f"derived artifact not in the manifest: {name}")

    uncovered = []
    for entry in manifest["sources"]:
        if entry.get("status") in {"data", "mirror", "transcript"}:
            continue
        source = Path(entry["path"]) if entry["external"] else root / entry["path"]
        card = out_dir / "cards" / (card_name(entry.get("role", ""), entry["path"]) + ".md")
        if not source.is_file() or not card.is_file():
            continue
        try:
            unchanged = sha256_file(source) == entry["sha256"]
        except OSError:
            continue
        # Rule 9: an external source is scratch, so a card that no longer matches it is a
        # warning, not a failure. An in-repo card is remeasured here even when it is stale.
        if entry["external"] and not unchanged:
            continue
        info = classify(root, source, entry["role"], entry["external"], scope, "")
        head_kb = 4 if source.name == "result.txt" else scope["max_read_kb"]
        try:
            full = redact(read_text(source, None if info["chronology"] else head_kb))
            card_text = card.read_text(encoding="utf-8")
        except OSError:
            continue
        # The same whole-text source the card was built from: a chronology's decision coverage
        # is whole-file, so checking only its newest window would excuse an unquoted early rule.
        uncovered += unquoted_decision_lines(entry["path"], full, 0, card_text)

    for note in stale:
        print(f"STALE {note}", file=sys.stderr)
    for note in uncovered:
        print(note, file=sys.stderr)
    for note in warnings:
        print(f"WARN  {note}", file=sys.stderr)
    if stale or uncovered:
        print(f"[STALE] {len(stale) + len(uncovered)} finding(s); rebuild with "
              f"`python -B .project-governance/tools/digest_corpus.py build`.", file=sys.stderr)
        return 1
    print(f"[OK] {GOV}/{DIGESTS} describes {len(current)} source(s) as they are, "
          f"{len(manifest['artifacts'])} derived artifact(s) verified, "
          f"{len(warnings)} external warning(s).")
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description="Build and check the derived corpus digests.")
    parser.add_argument("command", choices=["build", "check"])
    parser.add_argument("--root", default="", help="repository root (default: discovered upward)")
    parser.add_argument("--scope", default="", help="scope json (default: digests/scope.json)")
    args = parser.parse_args(argv)
    try:
        root = Path(args.root).resolve() if args.root else locate_root(Path.cwd())
    except DigestError as exc:
        print(f"FAIL  {exc}", file=sys.stderr)
        return 2
    try:
        if args.command == "build":
            return build(root, args.scope)
        return check(root, args.scope)
    except DigestError as exc:
        print(f"FAIL  {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
