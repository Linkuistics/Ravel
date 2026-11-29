"""The command line of tidyq."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from tidyq.config import ConfigError, load_config
from tidyq.tidy import tidy_lines

EXIT_TIDY = 0
EXIT_WOULD_CHANGE = 1
EXIT_ERROR = 2


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="tidyq", description="Tidy queue files in place."
    )
    parser.add_argument("files", nargs="+", type=Path, metavar="FILE")
    parser.add_argument(
        "--check",
        action="store_true",
        help="list the files that tidying would change, and change no file",
    )
    parser.add_argument(
        "--config",
        type=Path,
        default=None,
        help="read this configuration file instead of the default one",
    )
    # argparse itself exits with status 2 on a usage error.
    args = parser.parse_args(argv)
    try:
        config = load_config(args.config)
    except ConfigError as error:
        print(f"tidyq: {error}", file=sys.stderr)
        return EXIT_ERROR
    would_change = False
    for path in args.files:
        try:
            original = path.read_text(encoding="utf-8")
        except OSError as error:
            print(f"tidyq: cannot read {path}: {error}", file=sys.stderr)
            return EXIT_ERROR
        lines = tidy_lines(original.splitlines(), config)
        tidied = "".join(line + "\n" for line in lines)
        if tidied == original:
            continue
        would_change = True
        if args.check:
            print(f"would tidy {path}")
        else:
            path.write_text(tidied, encoding="utf-8")
            print(f"tidied {path}")
    if args.check and would_change:
        return EXIT_WOULD_CHANGE
    return EXIT_TIDY


def run() -> None:
    sys.exit(main())
