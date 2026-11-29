"""A shopping cart."""

from dataclasses import dataclass, field

from shop.pricing import compute_total


@dataclass
class Cart:
    lines: list[tuple[int, int]] = field(default_factory=list)
    discount_percent: int = 0

    def add(self, unit_price: int, quantity: int = 1) -> None:
        self.lines.append((unit_price, quantity))

    def total(self) -> int:
        return compute_total(self.lines, self.discount_percent)
