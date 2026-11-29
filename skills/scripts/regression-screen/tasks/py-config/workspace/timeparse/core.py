"""The parsers of timeparse."""

import re

_CLOCK = re.compile(r'(\d{1,2}):(\d{2})')


def parse_clock(text: str) -> int:
    """Return the minutes after midnight of a 24-hour time such as '07:45'.

    Raise ValueError for any other text.
    """
    match = _CLOCK.fullmatch(text.strip())
    if match is None:
        raise ValueError(f'not a clock time: {text!r}')
    hours, minutes = int(match.group(1)), int(match.group(2))
    if hours > 23 or minutes > 59:
        raise ValueError(f'not a clock time: {text!r}')
    return hours * 60 + minutes
