---
name: coding-style-python
description: The default coding style for Python code. It covers Ruff, pyright in strict mode, type hints, asyncio, uv and pytest. The repository's own configuration wins. Use when writing or refactoring Python code.
harnesses: [any]
---

# Python Coding Style Guidelines

This skill gives an agent the default coding style for Python code. Apply it when
you write or refactor Python code.

**The repository's own configuration wins.** `pyproject.toml` (`[tool.ruff]`, `[tool.pyright]`, `[tool.pytest]`), `setup.cfg`, `.editorconfig`, and the lint flags CI actually runs are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Formatting & Linting
- **Formatter & Linter:** Ruff (replaces black, isort, flake8)
- **Type checker:** pyright in strict mode for new code. In existing projects, mypy is acceptable
- **Line length:** 100 characters
- **Imports:** Ruff sorts them, with its `I` rules. Prefer absolute imports

## Type Hints
- Required on all public function signatures and class attributes
- Do not add `from __future__ import annotations`. Python 3.14 defers the evaluation of annotations
- Prefer `pathlib.Path` over `str` for filesystem paths
- Use `typing.Protocol` over abstract base classes for structural typing
- Use `dataclasses` or `attrs` for plain data. Use `pydantic` only when the data needs validation

## Error Handling
- Catch the narrowest exception class that applies. Never write `except:` or a bare `except Exception:`
- Always chain: `raise NewError("...") from e` to preserve traceback context
- Define domain exceptions as a small hierarchy rooted at one project base class
- Do not use exceptions for control flow. Return values, sentinels or `Optional` instead

## Async Code
- Use `asyncio` with `async/await`
- Mix with threads only via `asyncio.to_thread` or `loop.run_in_executor`
- Always set explicit timeouts on network I/O (`asyncio.timeout`)
- Use `asyncio.TaskGroup` (3.11+) over manual `gather` for structured concurrency

## Dependencies
- **uv** for new projects. Poetry or pip-tools is acceptable in an existing project
- Lock file (`uv.lock`, `poetry.lock`) must be committed
- Pin direct dependencies. Let the lock file pin transitive dependencies
- Use `pyproject.toml` exclusively. Add no `setup.py` or `requirements.txt` to a new project

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- **pytest**, never `unittest`
- Use fixtures, not setUp and tearDown. Prefer narrow function-scoped fixtures
- Test one assertion concept in each test. Use `pytest.mark.parametrize` for variants
- Mock with `pytest-mock` (`mocker` fixture) over bare `unittest.mock`
