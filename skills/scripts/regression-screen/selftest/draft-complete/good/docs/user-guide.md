# The tidyq user guide

## What tidyq does

A queue file is a plain text file with one entry on each line. tidyq tidies a queue file: it drops blank lines and trailing spaces, removes repeated entries and sorts the rest. tidyq rewrites each file in place.

## Install

A complete example:

```sh
pip install .
```

## Run your first tidy

A complete example, which rewrites `queue.txt` in place:

```sh
tidyq queue.txt
```

The option `--check` changes no file. It lists the files that tidying would change.

## Configure tidyq

tidyq reads `~/.config/tidyq/config.toml`.

## Exit codes

tidyq returns 0, 1 or 2.
