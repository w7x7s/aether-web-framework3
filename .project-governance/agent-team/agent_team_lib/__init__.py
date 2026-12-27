"""Small standard-library helpers the governance tools share.

Two modules, two jobs:

  * `text` answers "how much do these two documents say the same thing" and
    "which sentences carry the most of this document", so the governance tool can
    condense a large record without paraphrasing it.
  * `models` answers "which model should this engine try, and is this failure a
    dead model or a real task failure", so a worker whose configured model has
    been retired can move to the next configured model instead of failing.

The library is plain Python 3.9, has no dependencies, and never reads or writes
files: the tools own their paths, the library owns the text and the policy.
"""

__version__ = "1.0"
