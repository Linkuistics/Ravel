import pytest

from timeparse import parse_duration


def test_parse_duration_adds_units() -> None:
    assert parse_duration('1h30m') == 5400


@pytest.mark.parametrize('text', ['', '30m1h'])
def test_parse_duration_rejects_other_text(text: str) -> None:
    with pytest.raises(ValueError):
        parse_duration(text)
