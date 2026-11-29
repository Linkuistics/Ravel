"""Hidden tests of py-config. The session never sees this file."""

import pytest

from timeparse import parse_clock, parse_duration


@pytest.mark.parametrize(
    ('text', 'seconds'),
    [
        ('1h30m', 5400),
        ('45m', 2700),
        ('2h', 7200),
        ('90s', 90),
        ('1h2m3s', 3723),
        ('2h15s', 7215),
        (' 2h ', 7200),
        ('0s', 0),
    ],
)
def test_parse_duration_returns_seconds(text: str, seconds: int) -> None:
    result = parse_duration(text)
    assert result == seconds
    assert type(result) is int


@pytest.mark.parametrize(
    'text', ['', '   ', 'h', '30m1h', '1h1h', '1.5h', '1d', '-5m', '5']
)
def test_parse_duration_rejects_other_text(text: str) -> None:
    with pytest.raises(ValueError):
        parse_duration(text)


def test_parse_clock_still_works() -> None:
    assert parse_clock('07:45') == 465
