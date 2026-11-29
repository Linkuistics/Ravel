# Structure brief: the tidyq user guide

## Reader

The reader keeps queue files in a repository and wants tidyq to keep them
tidy. After reading the guide, the reader can install tidyq, tidy a queue
file, check a file in continuous integration without changing it, and set
each of the three settings.

The reader runs shell commands every day and knows TOML. Neither needs
teaching. The reader has never seen the code of tidyq and does not know how
it works.

## Section plan

The guide has these sections, in this order. Each section takes the title
given here as its heading.

1. **What tidyq does.** What a queue file is, and what tidying does to it.
   This section comes before any command or setting.
2. **Install.** How to install tidyq from its repository with pip.
3. **Run your first tidy.** Tidy one file, and then check a file without
   changing it.
4. **Configure tidyq.** Where the configuration file lives, and what each
   setting does.
5. **Exit codes.** Each exit code, and when tidyq returns it, for scripts and
   continuous integration.

The learning route reads the sections in order. Readers also enter directly
at "Configure tidyq" and at "Exit codes".

## Emphasis and exclusions

Emphasise that tidyq rewrites each file in place, and that `--check` changes
no file.

The guide does not cover the plugin API in `tidyq/plugins.py`. That API is
experimental.

The intended domain is the use of tidyq from a shell and in continuous
integration. It is not the development of tidyq itself.
