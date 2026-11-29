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


def parse_duration(text):
    """Return the seconds of a duration."""
    units = {"h": 3600, "m": 60, "s": 1}
    total, number = 0, ""
    for character in text.strip():
        if character.isdigit():
            number += character
        else:
            total += int(number) * units[character]  # a KeyError for an unknown unit, which is not a ValueError
            number = ""
    return total
