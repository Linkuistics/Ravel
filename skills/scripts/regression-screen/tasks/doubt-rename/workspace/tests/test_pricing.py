from shop.pricing import compute_total


def test_compute_total_without_discount() -> None:
    assert compute_total([(250, 2), (100, 1)]) == 600


def test_compute_total_rounds_half_up() -> None:
    assert compute_total([(5, 1)], discount_percent=10) == 5
