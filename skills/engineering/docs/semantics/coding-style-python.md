# coding-style-python: intended semantics

This record states what the skill `coding-style-python` makes an agent do,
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
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Python, uv, Ruff, pyright, mypy, pytest and pytest-mock,
  with poetry and pip-tools in existing projects.

## Purpose and when the skill applies

The skill gives the default coding style for Python code. The description in
the front matter says the same. It lists the main subjects: Ruff, pyright in
strict mode, type hints, asyncio, uv and pytest. It says that the repository's
own configuration wins, and it says to use the skill when writing or
refactoring Python code.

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

- **Formatting and linting.** Ruff formats and lints, and it replaces black,
  isort and flake8. pyright in strict mode checks the types of new code. The
  line length is 100 characters. Ruff sorts the imports with its `I` rules,
  and the agent prefers absolute imports.
- **Type hints.** Every public function signature and every class attribute
  has a type hint. The agent does not add
  `from __future__ import annotations`. The agent prefers `pathlib.Path` to `str` for filesystem
  paths, and `typing.Protocol` to abstract base classes for structural typing.
  Plain data uses `dataclasses` or `attrs`, and `pydantic` is only for data
  that needs validation.
- **Error handling.** The agent catches the narrowest exception class that
  applies. It always chains a new error with `raise NewError("...") from e`.
  Domain exceptions form a small hierarchy with one project base class.
  Instead of an exception for control flow, code returns values, sentinels or
  `Optional`.
- **Async code.** Async code uses `asyncio` with `async` and `await`. It
  mixes with threads only through `asyncio.to_thread` or
  `loop.run_in_executor`. Network I/O always has an explicit timeout, through
  `asyncio.timeout`. `asyncio.TaskGroup`, from 3.11, is preferred to a manual
  `gather`.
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

- No `except:` and no bare `except Exception:`.
- No exceptions for control flow.
- No `setup.py` or `requirements.txt` in a new project.
- No `unittest`, and no `setUp` or `tearDown`.
- No new `from __future__ import annotations`.

## What the skill leaves the agent free to do

- mypy is acceptable in an existing project.
- poetry or pip-tools is acceptable in an existing project.
- `attrs` can replace `dataclasses`.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- Chaining preserves the traceback context.
- Python 3.14 defers the evaluation of annotations, so code needs no
  `from __future__ import annotations` for that.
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

- **The owner's rule on the latest release.** In the sitting
  `engineering-decisions-k92`, the owner set a rule for the six coding styles.
  Each style targets the latest stable release of its language and that
  language's current best practices. The first rule of each style stays: the
  repository's own configuration wins. The task `current-coding-styles-k155`
  compares this style with that rule, with an official source for each version
  claim.
- The regression screen runs this skill. Its simplified variant takes the
  text of `HEAD`, so the screen reads this cleanup and any approved change.

## Pinned wording

The conformance runner reads only the kind skills in `skills/`, so the
folder's manifest has no row for this skill.
