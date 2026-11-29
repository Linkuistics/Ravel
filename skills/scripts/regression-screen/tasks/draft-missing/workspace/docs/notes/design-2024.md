# tidyq design notes (March 2024)

These notes record why tidyq works the way it does.

A queue file is a plain text file with one entry on each line. Teams keep
queue files in their repositories, and the files drift: entries repeat, blank
lines collect and trailing spaces creep in. tidyq fixes that drift.

tidyq rewrites each file that it tidies in place. It does not keep a backup,
because the files live under version control. The `--check` option exists for
continuous integration: it lists the files that tidying would change, changes
no file, and exits with status 1 when any file would change.

Comments are lines that start with `#`. tidyq moves the comments that it keeps
to the top of the file, in their original order, so that a file's header
comment stays a header.

tidyq reads its configuration from `~/.tidyq.toml`. The configuration has
three settings, and each defaults to true: `sort`, `dedupe` and
`keep_comments`. The `--config` option names another file instead.
