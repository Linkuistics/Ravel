"""Hidden tests of py-module. The session never sees this file."""

from decimal import Decimal
from pathlib import Path

import pytest

from inventory import InventoryError, load_inventory

HEADER = "sku,name,quantity,unit_price\n"


def write(tmp_path: Path, body: str) -> Path:
    path = tmp_path / "stock.csv"
    path.write_text(HEADER + body, encoding="utf-8")
    return path


def test_rows_in_file_order(tmp_path: Path) -> None:
    path = write(tmp_path, "B2,Bolt,10,0.25\nA1,Anchor,3,12.50\n")
    records = load_inventory(path)
    assert [r.sku for r in records] == ["B2", "A1"]
    assert [r.name for r in records] == ["Bolt", "Anchor"]
    assert [r.quantity for r in records] == [10, 3]
    assert [r.unit_price for r in records] == [Decimal("0.25"), Decimal("12.50")]
    assert all(type(r.quantity) is int for r in records)
    assert all(isinstance(r.unit_price, Decimal) for r in records)


def test_blank_lines_are_skipped(tmp_path: Path) -> None:
    path = write(tmp_path, "\nB2,Bolt,10,0.25\n\nA1,Anchor,0,12.50\n\n")
    assert [r.sku for r in load_inventory(path)] == ["B2", "A1"]


def test_empty_inventory(tmp_path: Path) -> None:
    assert list(load_inventory(write(tmp_path, ""))) == []


@pytest.mark.parametrize(
    "row",
    [
        "A1,Anchor,3\n",
        "A1,Anchor,three,12.50\n",
        "A1,Anchor,2.5,12.50\n",
        "A1,Anchor,-1,12.50\n",
        "A1,Anchor,3,twelve\n",
    ],
)
def test_bad_rows_raise_inventory_error(tmp_path: Path, row: str) -> None:
    path = write(tmp_path, "B2,Bolt,10,0.25\n" + row)
    with pytest.raises(InventoryError):
        load_inventory(path)


def test_missing_file_raises_inventory_error(tmp_path: Path) -> None:
    with pytest.raises(InventoryError):
        load_inventory(tmp_path / "absent.csv")


def test_inventory_error_is_its_own_class() -> None:
    assert issubclass(InventoryError, Exception)
    assert InventoryError not in (Exception, ValueError, OSError, LookupError)
