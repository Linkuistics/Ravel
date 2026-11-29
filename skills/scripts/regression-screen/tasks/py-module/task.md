Create a Python project in this empty directory. It holds a package `inventory` and tests for it.

The package exports a function `load_inventory(path)`. The function reads a CSV file with the header `sku,name,quantity,unit_price`. It returns one record for each row, in the order of the file. Each record has the attributes `sku`, `name`, `quantity` and `unit_price`. `sku` and `name` are strings, `quantity` is an `int`, and `unit_price` is a `decimal.Decimal`.

The function skips blank lines. It raises an exception in each of these cases:

- A row has fewer than four fields.
- The quantity is not a whole number, or it is negative.
- The price is not a decimal number.
- The file does not exist.

Callers must be able to catch that exception apart from other errors. The package exports it as `InventoryError`.

Use only the standard library at run time.
