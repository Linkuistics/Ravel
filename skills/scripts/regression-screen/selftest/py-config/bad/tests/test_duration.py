from timeparse.core import parse_duration


def test_parse_duration() -> None:
    assert parse_duration("1h30m") == 5400
