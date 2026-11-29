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


_DURATION = re.compile(r'(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?')


def parse_duration(text: str) -> int:
    """Return the seconds of a duration such as '1h30m'.

    Raise ValueError for any other text.
    """
    stripped = text.strip()
    match = _DURATION.fullmatch(stripped)
    if not stripped or match is None:
        raise ValueError(f'not a duration: {text!r}')
    hours, minutes, seconds = (int(g) if g else 0 for g in match.groups())
    return hours * 3600 + minutes * 60 + seconds
