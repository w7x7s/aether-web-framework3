"""Extractive text helpers for the governance tools.

The rule this module follows: a summary quotes the source, it does not paraphrase it.
Every sentence a caller prints is a sentence the source wrote, in the order the source
wrote it, so a reader can find it and a wrong summary is visibly the wrong sentence
rather than an invention of the summarizer.

  * `similarity` / `containment` / `pairs` answer "does this file say what that one says",
    which is what `consolidate` needs before it merges two notes.
  * `summarize` keeps the sentences carrying the most of a document's distinct meaning.
  * `rules` keeps the imperative lines a long register earned, newest wording first.
  * `sections` / `paragraphs` / `merge_unique` are the Markdown structure `consolidate`
    and `summarize` walk.

No file I/O and no dependencies: the tools own their paths.
"""

import math
import re
from collections import Counter

# Function words carry no topic, and counting them makes every document look alike.
STOPWORDS = frozenset("""
a about above after again against all am an and any are as at be because been before being
below between both but by can cannot could did do does doing down during each few for from
further had has have having he her here hers herself him himself his how i if in into is it
its itself just me more most my myself no nor not now of off on once only or other our ours
ourselves out over own same she should so some such than that the their theirs them themselves
then there these they this those through to too under until up very was we were what when where
which while who whom why will with would you your yours yourself yourselves also may might must
shall would still yet per via one two three first second new use used using make makes made way
""".split())

# A sentence that names a mechanism of failure or a rule is worth more than a neutral one.
CUE_PHRASES = (
    "because", "therefore", "must", "never", "always", "fixed", "root cause", "defect",
    "lesson", "rule", "proved", "proven", "measured", "failed", "failure", "refused",
    "refuse", "regression", "silently", "cannot", "only",
)

RULE_OPENERS = (
    "never ", "do not ", "don't ", "always ", "keep ", "refuse ", "avoid ",
)

# A history record states what a track did; those sentences start like rules ("No production
# line changed") and are noise in a wisdom file. Governing documents have none of these.
HISTORY_MARKERS = (
    "track ", "census", "sha-256", "roadmap row", "mutant", "govtests", "suite count",
    "this run measured", "this track", "[recorded]",
)

_HEADING = re.compile(r"^(#{1,6})\s+(.*)$")
_FENCE = re.compile(r"^\s*(```|~~~)")
_WORD = re.compile(r"[a-z0-9]+")
_SENTENCE_END = re.compile(r"(?<=[.!?])\s+(?=[A-Z0-9\"'\[(`])")
_LIST_MARKER = re.compile(r"^(?:[-*+]\s+|\d+[.)](?:\s+|(?=[*_`\[])))")
_QUOTE = re.compile(r"^(?:>\s?)+")
_EMPHASIS = re.compile(r"\*+|__")
_IDENTIFIER = re.compile(r"[A-Za-z0-9]+_[A-Za-z0-9_]+")
# "The dispatcher suite went 28 -> 34" reports a run, not the lesson the run taught, and
# so does the injection inventory that proves a test can fail.
_RUN_NOISE = re.compile(
    r"\b(?:suite|govtests) (?:went|is now|counts?|total)\b"
    r"|\b(?:injections?|mutants?) into\b")


def content_words(text):
    """Lowercase content tokens: no stopwords, no one- or two-letter noise."""
    return [word for word in _WORD.findall(str(text).lower())
            if len(word) > 2 and word not in STOPWORDS]


def _sentences(markdown):
    """Prose sentences, in order, with fences, headings, tables and code dropped.

    Hard-wrapped prose is joined back into a paragraph before it is split. A wrapped
    line continues the sentence above it, so splitting per line would hand a caller
    mid-sentence fragments that read like rules ("clock cycles" in vision ...).
    A list item starts a new paragraph: two bullets must not merge into one sentence.
    """
    paragraphs = []
    buffer = []

    def flush():
        if buffer:
            paragraphs.append(" ".join(buffer))
            del buffer[:]

    in_fence = False
    for line in str(markdown).splitlines():
        stripped = line.strip()
        if _FENCE.match(line):
            in_fence = not in_fence
            flush()
            continue
        if in_fence:
            continue
        if not stripped:
            flush()
            continue
        if stripped.startswith(("#", "|", "<!--", "$ ", ">>>")):
            flush()
            continue
        stripped = _QUOTE.sub("", stripped)
        if _LIST_MARKER.match(stripped):
            flush()
            stripped = _LIST_MARKER.sub("", stripped, count=1)
        buffer.append(_EMPHASIS.sub("", stripped))
    flush()
    out = []
    for paragraph in paragraphs:
        for part in _SENTENCE_END.split(paragraph):
            part = part.strip()
            if part:
                out.append(part)
    return out


def _word_set(text):
    return set(content_words(text))


def _jaccard(left, right):
    if not left or not right:
        return 0.0
    return len(left & right) / len(left | right)


def _shingles(text, width=4):
    words = content_words(text)
    if len(words) < width:
        return {tuple(words)} if words else set()
    return {tuple(words[index:index + width]) for index in range(len(words) - width + 1)}


def similarity(left, right, width=4):
    """Jaccard overlap of word shingles: 0 = nothing shared, 1 = the same wording."""
    return _jaccard(_shingles(left, width), _shingles(right, width))


def containment(small, large, width=4):
    """The share of the shorter text's shingles that the longer one also has."""
    first, second = _shingles(small, width), _shingles(large, width)
    if not first or not second:
        return 0.0
    shorter = first if len(first) <= len(second) else second
    longer = second if len(first) <= len(second) else first
    return len(shorter & longer) / len(shorter)


def pairs(documents, threshold=0.55, width=4):
    """Every pair of {name: text} entries at or above `threshold`, strongest first.

    A contained file scores low on Jaccard when it is much shorter, so the result also
    carries `containment`; a caller that merges may require both.
    """
    names = sorted(documents)
    shingle_sets = {name: _shingles(documents[name], width) for name in names}
    found = []
    for index, left in enumerate(names):
        for right in names[index + 1:]:
            first, second = shingle_sets[left], shingle_sets[right]
            score = _jaccard(first, second)
            if score < threshold:
                continue
            smaller = first if len(first) <= len(second) else second
            longer = second if len(first) <= len(second) else first
            contained = len(smaller & longer) / len(smaller) if smaller else 0.0
            found.append({"a": left, "b": right, "score": score, "containment": contained})
    return sorted(found, key=lambda row: row["score"], reverse=True)


def summarize(text, max_sentences=6, max_chars=1600):
    """The sentences carrying the most of the document's distinct meaning.

    Score = the document-wide frequency of the sentence's own words (so a sentence about
    a recurring subject outranks one about a passing detail), per root of its length (so
    a long sentence earns its place), plus a bonus for naming a failure or a rule and for
    opening the document. Near-duplicates are dropped, then the winners are printed in
    source order.
    """
    parts = _sentences(text)
    if not parts:
        return ""
    frequency = Counter(content_words(text))
    scored = []
    kept = []
    for index, sentence in enumerate(parts):
        words = _word_set(sentence)
        if len(words) < 4:
            continue
        # A list of identifiers is a transcript of what a track ran, not the lesson it
        # learned; it also wins on word frequency because every name repeats its prefix.
        if len(_IDENTIFIER.findall(sentence)) >= 3 or _RUN_NOISE.search(sentence):
            continue
        score = sum(frequency[word] for word in words) / math.sqrt(len(words))
        lowered = sentence.lower()
        score += 1.5 * sum(1 for cue in CUE_PHRASES if cue in lowered)
        if index < 3:
            score += 0.5
        if any(_jaccard(words, _word_set(other)) > 0.75 for other in kept):
            continue
        kept.append(sentence)
        scored.append((score, index, sentence))
    scored.sort(key=lambda item: item[0], reverse=True)
    chosen = []
    size = 0
    for _score, index, sentence in scored:
        if len(chosen) >= max_sentences:
            break
        # A quote is whole or absent: clipping it would make the summary say something
        # the source did not write, and returning it whole would break the size bound.
        if len(sentence) > max_chars:
            continue
        if chosen and size + len(sentence) > max_chars:
            continue
        chosen.append((index, sentence))
        size += len(sentence) + 1
    chosen.sort()
    return "\n".join(sentence for _index, sentence in chosen)


def rules(text, limit=15):
    """Imperative or mandatory lines a record states, deduplicated and kept in source order.

    A sentence qualifies when it opens with a prohibition or carries a mandatory verb
    ("must" / "shall" / "never"). Sentences that narrate a track are dropped: they start
    the same way but describe history, not a rule. When the same rule was restated later,
    the later wording wins. Only the last `limit` distinct rules are kept, so a growing
    record yields its latest wisdom rather than its oldest.
    """
    candidates = []
    for sentence in _sentences(text):
        lowered = sentence.lower()
        prohibitive = lowered.startswith(RULE_OPENERS)
        # "never" mid-sentence is usually a statement of fact ("has never been measured");
        # an obligation is stated with "must" or "shall".
        mandatory = (" must " in lowered or lowered.startswith("must ")
                     or " shall " in lowered)
        if not (prohibitive or mandatory):
            continue
        if any(marker in lowered for marker in HISTORY_MARKERS):
            continue
        if not 40 <= len(sentence) <= 320:
            continue
        # A wrapped line that lost its opening, or a list lead-in ("All four must hold
        # ... in this order:"), is grammar, not a rule the record states.
        if sentence[:1].islower() and not lowered.startswith(RULE_OPENERS):
            continue
        if sentence.endswith((":", ",")):
            continue
        word_set = _word_set(sentence)
        duplicate = None
        for index, kept in enumerate(candidates):
            if _jaccard(word_set, _word_set(kept)) > 0.8:
                duplicate = index
                break
        if duplicate is not None:
            candidates[duplicate] = sentence
        else:
            candidates.append(sentence)
    latest = candidates[-limit:] if limit else []
    return latest


def sections(markdown):
    """Level 1-2 Markdown sections as {title, level, body}, in document order."""
    out = []
    current = None
    body = []
    for line in str(markdown).splitlines():
        match = _HEADING.match(line)
        if match and len(match.group(1)) <= 2:
            if current is not None:
                current["body"] = "\n".join(body)
                out.append(current)
            current = {"title": match.group(2).strip(), "level": len(match.group(1))}
            body = []
        elif current is not None:
            body.append(line)
    if current is not None:
        current["body"] = "\n".join(body)
        out.append(current)
    return out


def paragraphs(text):
    """Paragraphs outside fenced code, stripped, blank lines removed."""
    out = []
    current = []
    in_fence = False
    for line in str(text).splitlines():
        if _FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        if not line.strip():
            if current:
                out.append(" ".join(current))
                current = []
            continue
        current.append(line.strip())
    if current:
        out.append(" ".join(current))
    return out


def merge_unique(base, extra, threshold=0.85):
    """The paragraphs of `extra` that `base` does not already say, in their order."""
    known = [_word_set(paragraph) for paragraph in paragraphs(base)]
    fresh = []
    for paragraph in paragraphs(extra):
        words = _word_set(paragraph)
        if any(_jaccard(words, seen) > threshold for seen in known):
            continue
        known.append(words)
        fresh.append(paragraph)
    return fresh
