"""The tidying of a queue file."""

from __future__ import annotations

from tidyq.config import Config


def tidy_lines(lines: list[str], config: Config) -> list[str]:
    """Return the tidied lines of a queue file.

    A queue file holds one entry on each line. A line that starts with "#" is
    a comment. Tidying strips trailing spaces and drops blank lines. It drops
    comments unless keep_comments is set, and it moves the comments that it
    keeps to the top, in their original order. With dedupe, it keeps only the
    first of repeated entries. With sort, it sorts the entries.
    """
    comments: list[str] = []
    entries: list[str] = []
    for raw in lines:
        line = raw.rstrip()
        if not line:
            continue
        if line.startswith("#"):
            if config.keep_comments:
                comments.append(line)
            continue
        entries.append(line)
    if config.dedupe:
        entries = list(dict.fromkeys(entries))
    if config.sort:
        entries.sort()
    return comments + entries
