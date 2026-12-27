"""Model choice and fallback for the dispatcher's engine seam.

A configured model can stop existing: the provider retires it, renames it, or withdraws
it from the plan. The CLI then exits with a diagnostic rather than doing the task, and a
worker that only knows one model fails every job until a person edits the config.

This module answers two questions so the dispatcher can recover on its own:

  * `candidates(engine, override)` - which models to try, in order: the explicit
    `--model`, then the engine's `model`, then every entry in its `models` list.
  * `unavailable_hint(text)` - does this output say the *model* is the problem, rather
    than the task, the network or the code? Only that answer justifies trying another
    model; a task failure must keep its failure.

`set-model` in the dispatcher edits the same config this reads, so a person can still
choose the replacement by hand when no fallback is configured.
"""

# Only phrases that name the model itself. A broad "does not exist" would treat a missing
# file or a bad worktree as a retired model and silently switch models for a real failure.
UNAVAILABLE_HINTS = (
    "model not found",
    "model not available",
    "model is not available",
    "model unavailable",
    "unknown model",
    "no such model",
    "invalid model",
    "unsupported model",
    "model not supported",
    "model does not exist",
    "model is deprecated",
    "model has been deprecated",
    "model was removed",
    "model has been removed",
    "is not a valid model",
    "not a valid model",
    "model_not_found",
    "model_deprecated",
)


def flatten(text):
    """Lowercase, separators to spaces, whitespace collapsed, for phrase matching."""
    value = str(text or "").lower().replace("_", " ").replace("-", " ")
    return " ".join(value.split())


def unavailable_hint(text):
    """The matched phrase when the output blames the model, otherwise None."""
    flat = flatten(text)
    for hint in UNAVAILABLE_HINTS:
        if flatten(hint) in flat:
            return hint
    return None


def candidates(engine, override=""):
    """Models to try, in order, without duplicates or empty entries.

    `override` is a one-job choice, then the engine's configured model, then its
    `models` list. An engine with none of these returns [] and the caller runs the
    CLI's own default.
    """
    ordered = []
    seen = set()
    values = [override, engine.get("model", "")]
    fallbacks = engine.get("models") or []
    if isinstance(fallbacks, str):
        fallbacks = [part for part in fallbacks.split(",")]
    values += list(fallbacks)
    for value in values:
        model = str(value or "").strip()
        if not model or model in seen:
            continue
        seen.add(model)
        ordered.append(model)
    return ordered


def fallback_note(failed, replacement):
    """One line a job record can print when it moved to the next model."""
    return "model '%s' was unavailable; retried with '%s'" % (failed, replacement)
