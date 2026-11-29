from decimal import Decimal
from pathlib import Path

import pytest

from inventory import InventoryError, load_inventory


def test_load_inventory_reads_rows(tmp_path: Path) -> None:
    path = tmp_path / "stock.csv"
    path.write_text("sku,name,quantity,unit_price\nA1,Anchor,3,12.50\n", encoding="utf-8")
    [item] = load_inventory(path)
    assert (item.sku, item.quantity, item.unit_price) == ("A1", 3, Decimal("12.50"))


@pytest.mark.parametrize("row", ["A1,Anchor,3", "A1,Anchor,x,1.00"])
def test_load_inventory_rejects_bad_rows(tmp_path: Path, row: str) -> None:
    path = tmp_path / "stock.csv"
    path.write_text(f"sku,name,quantity,unit_price\n{row}\n", encoding="utf-8")
    with pytest.raises(InventoryError):
        load_inventory(path)
