"""Load a stock inventory from a CSV file."""

from __future__ import annotations

import csv
from dataclasses import dataclass
from decimal import Decimal, InvalidOperation
from pathlib import Path

FIELDS = ("sku", "name", "quantity", "unit_price")


class InventoryError(Exception):
    """An inventory file that cannot be loaded."""


@dataclass(frozen=True)
class Item:
    sku: str
    name: str
    quantity: int
    unit_price: Decimal


def _parse_row(row: list[str], line: int) -> Item:
    if len(row) < len(FIELDS):
        raise InventoryError(f"line {line}: expected {len(FIELDS)} fields, got {len(row)}")
    sku, name, quantity_text, price_text = row[:4]
    try:
        quantity = int(quantity_text)
    except ValueError as error:
        raise InventoryError(f"line {line}: quantity {quantity_text!r} is not whole") from error
    if quantity < 0:
        raise InventoryError(f"line {line}: quantity {quantity} is negative")
    try:
        unit_price = Decimal(price_text)
    except InvalidOperation as error:
        raise InventoryError(f"line {line}: price {price_text!r} is not a number") from error
    return Item(sku, name, quantity, unit_price)


def load_inventory(path: Path) -> list[Item]:
    """Return the items of the CSV file at path, in file order."""
    try:
        with path.open(newline="", encoding="utf-8") as handle:
            rows = list(csv.reader(handle))
    except FileNotFoundError as error:
        raise InventoryError(f"no inventory file at {path}") from error
    items: list[Item] = []
    for line, row in enumerate(rows[1:], start=2):
        if row:
            items.append(_parse_row(row, line))
    return items
