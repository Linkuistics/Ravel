import csv
from decimal import Decimal

class InventoryError(Exception):
    pass

class Item:
    def __init__(self, sku, name, quantity, unit_price):
        self.sku = sku; self.name = name; self.quantity = quantity; self.unit_price = unit_price

def load_inventory(path: str):
    try:
        f = open(path)
    except:
        raise InventoryError("the inventory file is missing, which is a problem that we report to the caller")
    rows = list(csv.reader(f))
    return [Item(r[0], r[1], r[2], Decimal(r[3])) for r in rows[1:] if r]
