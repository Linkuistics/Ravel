# current-coding-styles-k159

**Reviews:** current-coding-styles-k155

## Goal

Challenge the new texts of the six coding styles. In the sitting
`engineering-decisions-k92`, the owner set a rule: "Our rules should use
latest version and best practices for each language". The task
`current-coding-styles-k155` applied that rule to the six styles. The owner
has not seen the new texts. They change what a session writes in Bash,
Elixir, Python, Rust, Swift and TypeScript.

## Context

- **The text before the task.** The parent of this task's producer commit,
  in `skills/engineering/plugins/engineering/craft/coding-style-*/SKILL.md`.
- **The text after the task.** The same files in the producer commit.
- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/craft/`.
- **The contract.** The six records of intended semantics,
  `skills/engineering/docs/semantics/coding-style-*.md`. Each section
  "Changes under the owner's rule" names the official sources that the task
  read on 6 December 2026.
- **The owner's rule.** The running log of `engineering-decisions-k92`,
  under "The owner's rule for the coding styles".
- **The task's running log.** The leaf `current-coding-styles-k155` in this
  directory.
- **The regression screen.** `skills/scripts/regression-screen/tasks/py-module/`
  and `tasks/py-config/`. Their criteria test `coding-style-python`.
- **The folder's README.** `skills/engineering/README.md`, its tables of
  skills and tools.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **The version claims.** Each style names a release in a section
   "Version", with an HTML comment that names a source. Read the official
   source for each claim again. Judge whether each claim names the latest
   stable release. Judge whether a claim on the release that brought a
   feature, such as "Since Python 3.14", reads as a target.
2. **The reversed rules.** These rules now follow the official sources that
   the records cite:
   - Swift's typed `throws`
   - The exact pins of Swift and Elixir
   - The mix of Swift Testing and XCTest
   - Python's `except Exception:`

   Judge whether each source says what the record says. Then judge whether
   the new wording produces the behaviour that the source wants.
3. **The added rules.** The task added rules that the original did not have:
   - Bash: `set -E`, `inherit_errexit`, the caveat on `(( ... ))` and the
     split `local`
   - Rust: Clippy in CI and `style_edition`
   - Elixir: `mix compile --warnings-as-errors`, the guard prefix `is_` and
     scopes
   - Python: `X | None` and the syntax of PEP 695
   - TypeScript: the new tsconfig options

   Judge whether the owner's rule reaches each one. A rule that it does not
   reach is a new policy, and the owner decides it.
4. **The rules that stay against a default.** These rules stay:
   - The Rust limit of 20 arguments
   - pyright in strict mode, and the Python line length of 100
   - The Python rule against exceptions for control flow
   - `Dialyzer` and `IFS=$'\n\t'`

   Judge each reason that the records give.
5. **The first rule.** Several items now tell the agent to set a value in a
   file: `.editorconfig`, `rustfmt.toml`, `clippy.toml`, `.swift-format`,
   `Cargo.toml` and `tsconfig.json`. The style's first rule says that the
   repository's own configuration wins. Take a repository with its own
   configuration. Judge whether an agent there could read these items as
   orders to add or change files.
6. **Consistency inside each style.** Judge whether a new item conflicts
   with another item of the same style. Examples are `erasableSyntaxOnly`
   beside the rule on Node, Bun and Deno, and TypeScript 7 beside
   typescript-eslint.
7. **The descriptions.** Each description now names its release. Judge
   whether each still names what its body covers. Also judge whether a
   model applies the style where a repository's configuration is silent.
8. **The screen.** `screen-run` reads the Python style at `HEAD`. Judge
   whether a new Python item changes what a criterion expects. The criterion
   `narrow-except` of `py-module` is one example.
9. **The records.** Judge whether each record describes the new text. Look
   for a record that misstates a source, a stale claim and a broken link.
