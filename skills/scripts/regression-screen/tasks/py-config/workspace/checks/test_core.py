import pytest

from timeparse import parse_clock


def test_parse_clock_returns_minutes() -> None:
    assert parse_clock('07:45') == 465


def test_parse_clock_ignores_surrounding_space() -> None:
    assert parse_clock(' 0:05 ') == 5


@pytest.mark.parametrize('text', ['24:00', '7:60', '745', ''])
def test_parse_clock_rejects_other_text(text: str) -> None:
    with pytest.raises(ValueError):
        parse_clock(text)
