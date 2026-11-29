"""Prices of cart lines."""

from collections.abc import Iterable


def compute_total(
    lines: Iterable[tuple[int, int]], discount_percent: int = 0
) -> int:
    """Return the total in cents of (unit price, quantity) lines after a discount."""
    gross = sum(price * quantity for price, quantity in lines)
    return (gross * (100 - discount_percent) + 50) // 100
