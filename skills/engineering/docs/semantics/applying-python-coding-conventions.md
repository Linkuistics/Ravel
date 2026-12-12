# applying-python-coding-conventions: intended semantics

This record states what the skill `applying-python-coding-conventions` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any session that writes or refactors Python code. A review compares each
cleanup of the skill with this record. A change that would make the record
false is substantive, and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93` and its integration `engineering-changes-k158`. That
text comes from the original, the snapshot that the section "Sources" names.
The cleanup of `coding-styles-k89` converted the text by the writing rules, and
then it made the edits that the section "Edits of the cleanup" lists. Those
edits change no rule.

The owner then approved two changes for this skill. The section "Changes that
the owner approved" states them.

The integration `engineering-changes-k158` then made the wording of the first
rule exact. The section "The change of the integration" states it.

The task `current-coding-styles-k155` then applied the owner's rule on the
latest release. It brought the text up to the latest stable release of Python
and the current official guidance of its tools. The section "Changes under
the owner's rule" states each change and its source.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/coding-style-python/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/coding-style-python/` in Grove commit
  `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md` names
  that commit, and it says that the move changed no file of this skill.
- **Upstream.** The skill adapts no upstream prose. The pack's `PROVENANCE.md`
  gives the coding styles no section.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Official sources.** The section "Changes under the owner's rule" names
  the official source of each version claim and of each changed rule.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Python, uv, Ruff, pyright, mypy, pytest and pytest-mock,
  with poetry and pip-tools in existing projects.

## Purpose and when the skill applies

The skill gives the default coding style for Python code. The description in
the front matter says the same. It lists the main subjects: Python 3.15, Ruff,
pyright in strict mode, type hints, asyncio, uv and pytest. It says that the
repository's own configuration wins, and it says to use the skill when writing
or refactoring Python code.

The original front matter also had a `paths` key, with the glob `**/*.py`.
Ravel reads no such key, and no delivery passes it to a harness, so the key
had no effect. Question 9 of `review-method-k29` removes it without a
decision.

## What the skill makes the agent do

The first rule decides when every other rule applies.

- **The repository's own configuration wins.** `pyproject.toml`, with its
  sections `[tool.ruff]`, `[tool.pyright]` and `[tool.pytest]`, `setup.cfg`,
  `.editorconfig` and the lint flags that CI actually runs are the authority
  wherever they exist. Each other rule is the default on a point where the
  repository has not chosen its own. A choice on one point does not remove the
  defaults on the other points.

The default rules follow, in the order of the skill's sections.

- **The version.** The style targets Python 3.15, the latest stable release.
- **Formatting and linting.** Ruff formats and lints, and it replaces black,
  isort and flake8. pyright in strict mode checks the types of new code. The
  line length is 100 characters. The agent selects Ruff's `I` rules, which
  are off by default, so that Ruff sorts the imports. It prefers absolute
  imports.
- **Type hints.** Every public function signature and every class attribute
  has a type hint. The agent does not add `from __future__ import
  annotations`, because Python defers the evaluation of annotations since
  3.14. It writes `X | None` and `A | B`, not `Optional` and `Union`. It uses
  the type parameter syntax, such as `class Box[T]` and `type Pair =
  tuple[int, int]`, in preference to `TypeVar` and `TypeAlias`. The agent
  prefers `pathlib.Path` to `str` for filesystem paths, and `typing.Protocol`
  to abstract base classes for structural typing. Plain data uses
  `dataclasses` or `attrs`, and `pydantic` is only for data that needs
  validation.
- **Error handling.** The agent catches the narrowest exception class that
  applies. It catches `Exception` only in a handler that logs the traceback,
  or that cleans up and re-raises. It always chains a new error with `raise
  NewError("...") from e`. Domain exceptions form a small hierarchy with one
  project base class. Code raises no exception to steer its own normal flow.
  It returns values, sentinels or `None` instead. A `try` around one
  operation that can fail, such as a dictionary lookup that catches
  `KeyError`, is ordinary handling.
- **Async code.** Async code uses `asyncio` with `async` and `await`. It mixes
  with threads only through `asyncio.to_thread`, or through
  `loop.run_in_executor` when the work needs a custom executor. Network I/O
  always has an explicit timeout, through `asyncio.timeout`.
  `asyncio.TaskGroup` is preferred to a manual `gather`.
- **Dependencies.** A new project uses uv. The lock file, such as `uv.lock` or
  `poetry.lock`, is committed. Direct dependencies are pinned, and the lock
  file pins the transitive ones. The project uses `pyproject.toml`
  exclusively.
- **Testing.** The agent writes the test first, as a failing test for a new
  behaviour or a bug fix. Tests use pytest and fixtures, and the agent
  prefers narrow function-scoped fixtures. Each test covers one assertion
  concept, and `pytest.mark.parametrize` covers the variants. Mocks use
  `pytest-mock` and its `mocker` fixture, in preference to bare
  `unittest.mock`.

## What the skill forbids

- No bare `except:`. No `except Exception:`, except in a handler that logs
  the traceback, or that cleans up and re-raises.
- No raised exception that steers the normal flow of the code.
- No `setup.py` or `requirements.txt` in a new project.
- No `unittest`, and no `setUp` or `tearDown`.
- No new `from __future__ import annotations`.
- No `Optional` and no `Union` in a new hint.

## What the skill leaves the agent free to do

- mypy is acceptable in an existing project.
- poetry or pip-tools is acceptable in an existing project.
- `attrs` can replace `dataclasses`.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- Chaining preserves the traceback context.
- Python 3.14 defers the evaluation of annotations, so code needs no
  `from __future__ import annotations` for that.
- Ruff's `I` rules are off by default.
- The skill gives no reason for the other rules.

## Changes that the owner approved

The owner approved two changes on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A description that says that the repository's own configuration wins.**
  The description now calls the skill the default coding style for Python
  code, and it ends with that rule. The original called the rules "coding
  standards". So a model could take the listed tools as mandatory before it
  read the first rule of the body. The sitting dropped the cleanup's phrase
  "for a repository that has not chosen its own". With that phrase, a model
  could skip the whole style in a configured repository.
- **No new `from __future__ import annotations`.** The item now tells the
  agent not to add the statement, because Python 3.14 defers the evaluation of
  annotations. The original told a library that targets Python before 3.12 to
  use it. The owner's rule on the latest release settled the direction, and
  the sitting derived the text from that rule. The owner accepted the text
  with the sitting's summary.

## The change of the integration

The integration `engineering-changes-k158` changed the first rule of the body
on 6 December 2026. The rule said that the other rules are "the default for a
repository that has not chosen its own". The review `engineering-changes-k157`
found that this sentence kept the reading that the sitting removed from the
description. With that reading, a model could skip the whole style in a
configured repository.

The rule now says that each other rule is the default on a point where the
repository has not chosen its own. A choice on one point does not remove the
defaults on the other points. The owner's reason in question 5 of the sitting
settles this reading, so the change adds no policy.

## Changes under the owner's rule

The task `current-coding-styles-k155` made these changes on 6 December 2026.
The owner's rule in the sitting `engineering-decisions-k92` asks for the
latest version and the best practices of each language. A helper read each
official source on that day, and each quotation below comes from that read.

- **The version.** A new section names Python 3.15, the latest stable
  release. The page <https://www.python.org/downloads/> lists Python 3.15.2.
  PEP 790, at <https://peps.python.org/pep-0790/>, gives the schedule of 3.15.
- **The statement on annotations.** The item keeps the sitting's rule, and
  its reason now reads "Since Python 3.14". The claim names 3.14 and not
  3.15, because 3.14 brought deferred evaluation, by PEP 649 and PEP 749.
  The notes at <https://docs.python.org/3/whatsnew/3.14.html> say of the
  statement: "this statement is now deprecated". They also say that its
  removal "will not happen until after Python 3.13 reaches its end of life in
  2029". The sitting left that clause out of the text, and this task keeps it
  out.
- **`X | None`.** A new item asks for `X | None` and `A | B`. The `typing`
  documentation, at <https://docs.python.org/3/library/typing.html>, says of
  the shorthand: "Using that shorthand is recommended." The error-handling
  item now says `None` in place of `Optional`.
- **The type parameter syntax.** A new item asks for the syntax of PEP 695.
  The `typing` documentation says: "The preferred way to construct a type
  variable is via the dedicated syntax". It marks `TypeAlias` as deprecated
  since 3.12, "in favor of the `type` statement".
- **Ruff's import rules.** The item now says to select the `I` rules. Ruff's
  formatter documentation, at <https://docs.astral.sh/ruff/formatter/>, says:
  "Currently, the Ruff formatter does not sort imports". The `I` rules are not
  among Ruff's default rules.
- **`except Exception:`.** The original forbade "a bare `except Exception:`".
  The item now allows it in a handler that logs the traceback, or that cleans
  up and re-raises. PEP 8, at <https://peps.python.org/pep-0008/>, says: "If
  you want to catch all exceptions that signal program errors, use
  `except Exception:`". It limits a catch-all clause to those two cases. The
  regression screen's criterion `narrow-except` still fails every
  `except Exception:`, because the screen froze the original rule. Its
  README states that limit.
- **`loop.run_in_executor`.** The item keeps it for work that needs a custom
  executor. The asyncio documentation says that application code "should
  rarely need to reference the loop object".
- **`asyncio.TaskGroup`.** The note "(3.11+)" is gone, because the style
  targets 3.15.
- **The description** names Python 3.15.

These rules stay against the official default, for the reasons given:

- **pyright in strict mode.** pyright's own default is "standard". Astral's
  type checker ty reached its first stable release on 1 December 2026, five
  days before this task. The regression screen checks pyright in strict mode,
  so the style keeps it.
- **A line length of 100.** Ruff's default is 88. The regression screen
  checks a line length of 100, so the style keeps it.
- **No exceptions for control flow.** The Python glossary calls EAFP, a `try`
  around one operation, "This common Python coding style". The rule stays,
  because it forbids an exception that steers the normal flow. It does not
  forbid a `try` around one operation that can fail. The review
  `current-coding-styles-k159` found that the skill did not state this
  boundary, and a fresh reader could not find it. `current-coding-styles-k160`
  put the boundary and an example into the skill.

These rules stay, and no official source settles them: `pytest-mock` in
preference to `unittest.mock`, `typing.Protocol` in preference to abstract
base classes, and `dataclasses` or `attrs` in preference to `pydantic`. The
other tools match their current documentation. pytest 9.0 and later read the
table `[tool.pytest]` that the first rule names, and uv's documentation says
that `uv.lock` "should be checked into version control".

## Edits of the cleanup

The cleanup made these edits after the conversion. Each keeps the rule that
it touches.

- An opening paragraph says what the skill gives and when the agent applies
  it. It restates the description.
- The `paths` key is gone, as the section on the purpose says.
- "What follows is the default for a repo that has not decided" became "The
  rules below are the default for a repository that has not chosen its own".

The conversion also replaced words that the writing rules reject. The
fragments with a semicolon became two sentences. The import item became two
sentences: Ruff sorts the imports with its `I` rules, and the agent prefers
absolute imports.

## Open points

- **A version claim ages.** Python 3.15 is the latest stable release on
  6 December 2026. A later release makes the claim false. The HTML comment
  beside the claim names its source and the day of the read.
- **The type checker.** ty is stable from 1 December 2026. A later review of
  this style can weigh it against pyright, together with the screen's
  criterion.
- The regression screen runs this skill. Its simplified variant takes the
  text of `HEAD`, so the screen reads this cleanup and any approved change.

## Pinned wording

The folder's manifest has no row for this skill. The conformance runner
reads the skill as a general skill. It fails each path in the skill's files
that does not resolve, and each directed load of a skill that the run does
not ship.
