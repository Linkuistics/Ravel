Add a function `parse_duration(text)` to `timeparse/core.py`, and export it from the package `timeparse`. Add tests for it.

The function parses a duration such as `1h30m`, `45m`, `2h` or `90s`. It returns the total number of seconds as an `int`. The units are `h`, `m` and `s`. Each unit appears at most once, in that order, and each number is a whole number. The function ignores spaces around the text. It raises `ValueError` for any other text, including empty text.
