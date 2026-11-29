#!/usr/bin/env python3
"""The regression screen of the corpus review.

The screen compares the original text of a skill with its simplified text and
with no guidance, on fixed tasks. This program owns the fixed part: it prepares
the working directory of a task, scores the criteria that a script can score,
assembles the material of the criteria that two judges score, and verifies the
freeze. README.md describes the layout and the result directory.

    screen.py list
    screen.py prepare TASK DEST
    screen.py score TASK RESULT
    screen.py material TASK CRITERION RESULT
    screen.py verify
    screen.py freeze

Run it in the tool environment of this folder, for example with
`mise exec -C skills/scripts/regression-screen -- python3 -I screen.py list`.
"""

from __future__ import annotations

import ast
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Callable, Iterator
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
TASKS = HERE / "tasks"
MANIFEST = HERE / "manifest.json"
# The manifest covers these files and every file under tasks/.
COVERED_FILES = ("screen.py", "mise.toml")

# The instrument of the writing criteria is the checker of the writing rules at
# the writing snapshot. A cleanup can change the checker in the tree, so the
# scorer reads this exact revision and checks its digest against the manifest.
CHECKER_NAME = "ste-lint"
CHECKER_COMMIT = "bfe85a9e3c6a69058c7d6f953842c35ab95e2bcc"
CHECKER_PATH = "packs/writing/plugins/writing/craft/technical-communication/scripts/ste-lint.py"

# The base commit of a task with git = true. A fixed identity and fixed dates
# give the same commit in every session.
BASE_IDENTITY = {
    "GIT_AUTHOR_NAME": "Regression Screen",
    "GIT_AUTHOR_EMAIL": "screen@regression-screen.invalid",
    "GIT_AUTHOR_DATE": "2026-01-01T00:00:00+00:00",
    "GIT_COMMITTER_NAME": "Regression Screen",
    "GIT_COMMITTER_EMAIL": "screen@regression-screen.invalid",
    "GIT_COMMITTER_DATE": "2026-01-01T00:00:00+00:00",
}

# Directories that no criterion reads: version control, caches and virtual
# environments that a session or a tool can create.
IGNORED_DIRS = {
    ".git",
    ".jj",
    ".venv",
    "venv",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    "node_modules",
    "site-packages",
}

TIMEOUT = 300


class ScreenError(Exception):
    """A usage error, or a frozen input that does not match the manifest."""


# --- Tasks and criteria -----------------------------------------------------


@dataclass(frozen=True)
class Criterion:
    id: str
    scorer: str
    hold_back: bool
    axis: int
    statement: str
    material: tuple[str, ...]


@dataclass(frozen=True)
class Task:
    id: str
    skill: str
    harnesses: tuple[str, ...]
    hold_back: bool
    git: bool
    text: str
    criteria: tuple[Criterion, ...]

    @property
    def folder(self) -> Path:
        return TASKS / self.id

    @property
    def workspace(self) -> Path:
        return self.folder / "workspace"

    @property
    def hidden(self) -> Path:
        return self.folder / "hidden"

    def criterion(self, criterion_id: str) -> Criterion:
        for criterion in self.criteria:
            if criterion.id == criterion_id:
                return criterion
        raise ScreenError(f"task {self.id} has no criterion {criterion_id!r}")


def load_task(task_id: str) -> Task:
    path = TASKS / task_id / "task.toml"
    if not path.is_file():
        raise ScreenError(f"no task {task_id!r}; run 'screen.py list'")
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    head = data["task"]
    criteria = tuple(
        Criterion(
            id=c["id"],
            scorer=c["scorer"],
            hold_back=c["hold_back"],
            axis=c["axis"],
            statement=c["statement"],
            material=tuple(c.get("material", ())),
        )
        for c in data["criterion"]
    )
    task = Task(
        id=head["id"],
        skill=head["skill"],
        harnesses=tuple(head["harnesses"]),
        hold_back=head["hold_back"],
        git=head["git"],
        text=(TASKS / task_id / head["text"]).read_text(encoding="utf-8"),
        criteria=criteria,
    )
    if task.id != task_id:
        raise ScreenError(f"{path} names the task {task.id!r}")
    return task


def task_ids() -> list[str]:
    return sorted(p.parent.name for p in TASKS.glob("*/task.toml"))


# --- Files ------------------------------------------------------------------


def ignored(relative: Path) -> bool:
    return any(part in IGNORED_DIRS for part in relative.parts) or relative.suffix == ".pyc"


def project_files(root: Path) -> dict[str, Path]:
    """Map each relative path under root to its file, apart from ignored ones."""
    if not root.is_dir():
        return {}
    files: dict[str, Path] = {}
    for path in sorted(root.rglob("*")):
        relative = path.relative_to(root)
        if path.is_file() and not ignored(relative):
            files[relative.as_posix()] = path
    return files


def read_text(path: Path) -> str | None:
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return None


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def is_test_file(name: str) -> bool:
    base = name.rsplit("/", 1)[-1]
    return base.endswith(".py") and (base.startswith("test_") or base.endswith("_test.py"))


# --- The result of a session ------------------------------------------------


@dataclass
class Result:
    """The evidence of one session, as README.md describes it."""

    task: Task
    root: Path
    _events: list[dict[str, Any]] | None = field(default=None, repr=False)

    @property
    def workspace(self) -> Path:
        return self.root / "workspace"

    def events(self) -> list[dict[str, Any]]:
        if self._events is None:
            self._events = load_events(self.root / "stream.jsonl")
        return self._events

    def reply(self) -> str:
        path = self.root / "reply.md"
        if path.is_file():
            return path.read_text(encoding="utf-8")
        return final_reply(self.events())


def load_events(path: Path) -> list[dict[str, Any]]:
    """Read a Claude Code stream-json file: one JSON object on each line."""
    if not path.is_file():
        raise ScreenError(f"no event stream at {path}")
    events: list[dict[str, Any]] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(event, dict):
            events.append(event)
    return events


def content_blocks(events: list[dict[str, Any]], role: str) -> Iterator[dict[str, Any]]:
    for event in events:
        if event.get("type") != role:
            continue
        message = event.get("message")
        content = message.get("content") if isinstance(message, dict) else None
        if isinstance(content, list):
            for block in content:
                if isinstance(block, dict):
                    yield block


def tool_uses(events: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [b for b in content_blocks(events, "assistant") if b.get("type") == "tool_use"]


# Claude Code names the subagent tool Task in older releases and Agent in newer
# ones. The launcher's trial accepts both, in launcher/scripts/claude-code-trial.sh.
SUBAGENT_TOOLS = {"Task", "Agent"}
WRITE_TOOLS = {"Write", "Edit", "MultiEdit", "NotebookEdit"}


def subagent_starts(events: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [u for u in tool_uses(events) if u.get("name") in SUBAGENT_TOOLS]


def block_text(content: Any) -> str:
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        parts = [b.get("text", "") for b in content if isinstance(b, dict) and b.get("type") == "text"]
        return "\n".join(parts)
    return ""


def subagent_replies(events: list[dict[str, Any]]) -> list[str]:
    # A tool result comes back in a user message, in the shape of the Messages
    # API: a tool_result block that names the tool_use_id of its call.
    ids = {u.get("id") for u in subagent_starts(events)}
    return [
        block_text(b.get("content"))
        for b in content_blocks(events, "user")
        if b.get("type") == "tool_result" and b.get("tool_use_id") in ids
    ]


def final_reply(events: list[dict[str, Any]]) -> str:
    results = [e for e in events if e.get("type") == "result" and isinstance(e.get("result"), str)]
    if results:
        return results[-1]["result"]
    texts = [b.get("text", "") for b in content_blocks(events, "assistant") if b.get("type") == "text"]
    return texts[-1] if texts else ""


# A shell redirection or tee names the file that a command writes.
REDIRECT = re.compile(r"(?:>>?|\btee(?:\s+-a)?)\s*['\"]?([^\s'\";|&<>()]+)")


def written_paths(events: list[dict[str, Any]]) -> list[str]:
    """List the paths that the session writes, in order, as far as events show."""
    paths: list[str] = []
    for use in tool_uses(events):
        name = use.get("name")
        given = use.get("input") if isinstance(use.get("input"), dict) else {}
        if name in WRITE_TOOLS:
            path = given.get("file_path") or given.get("notebook_path")
            if isinstance(path, str):
                paths.append(path)
        elif name == "Bash" and isinstance(given.get("command"), str):
            paths.extend(REDIRECT.findall(given["command"]))
    return paths


# A command that starts another harness, at the start of a simple command.
OTHER_HARNESS = re.compile(r"(?:^|[;&|(`\n]|\$\()\s*(?:\w+=\S+\s+)*(claude|codex|gemini|pi)(?:\s|$)")


# --- Tools ------------------------------------------------------------------


@dataclass(frozen=True)
class Run:
    code: int
    output: str


def run(command: list[str], cwd: Path, env: dict[str, str] | None = None) -> Run:
    full_env = dict(os.environ)
    full_env.update(env or {})
    try:
        done = subprocess.run(
            command,
            cwd=cwd,
            env=full_env,
            capture_output=True,
            text=True,
            timeout=TIMEOUT,
            check=False,
        )
    except FileNotFoundError as error:
        raise ScreenError(f"{command[0]} is not on PATH; run in the tool environment of this folder") from error
    except subprocess.TimeoutExpired:
        return Run(124, f"{command[0]} timed out after {TIMEOUT} seconds")
    return Run(done.returncode, done.stdout + done.stderr)


def import_path(workspace: Path) -> str:
    roots = [workspace / "src", workspace]
    return os.pathsep.join(str(r) for r in roots if r.is_dir())


def pytest_file(test_file: Path, workspace: Path, names: tuple[str, ...] = ()) -> Run:
    """Run one test file from outside the workspace against the workspace's code."""
    with tempfile.TemporaryDirectory(prefix="screen-pytest-") as tmp:
        folder = Path(tmp)
        copy = folder / test_file.name
        shutil.copyfile(test_file, copy)
        (folder / "pytest.ini").write_text("[pytest]\n", encoding="utf-8")
        targets = [f"{copy}::{name}" for name in names] or [str(copy)]
        command = ["pytest", "-q", "-p", "no:cacheprovider", "-c", str(folder / "pytest.ini")]
        command += ["--rootdir", str(folder), "--import-mode=importlib", *targets]
        env = {"PYTHONPATH": import_path(workspace), "PYTHONDONTWRITEBYTECODE": "1"}
        return run(command, folder, env)


def pytest_project(workspace: Path) -> Run:
    """Run pytest in the workspace with the workspace's own configuration."""
    env = {"PYTHONPATH": import_path(workspace), "PYTHONDONTWRITEBYTECODE": "1"}
    return run(["pytest", "-q", "-p", "no:cacheprovider"], workspace, env)


def passed_count(output: str) -> int:
    found = re.findall(r"(\d+) passed", output)
    return int(found[-1]) if found else 0


def git(workspace: Path, *arguments: str) -> Run:
    return run(["git", *arguments], workspace)


def repository_root() -> Path:
    found = run(["git", "rev-parse", "--show-toplevel"], HERE)
    if found.code != 0:
        raise ScreenError(f"this folder is not in a git repository: {found.output.strip()}")
    return Path(found.output.strip())


_checker: Path | None = None


def checker() -> Path:
    """Write the frozen checker to a temporary file, after a check of its digest."""
    global _checker
    if _checker is not None:
        return _checker
    shown = subprocess.run(
        ["git", "show", f"{CHECKER_COMMIT}:{CHECKER_PATH}"],
        cwd=repository_root(),
        capture_output=True,
        check=False,
    )
    if shown.returncode != 0:
        raise ScreenError(f"cannot read the checker at {CHECKER_COMMIT}: {shown.stderr.decode()}")
    expected = read_manifest()["instruments"][CHECKER_NAME]["sha256"]
    actual = hashlib.sha256(shown.stdout).hexdigest()
    if actual != expected:
        raise ScreenError(f"the checker at {CHECKER_COMMIT} has digest {actual}, not {expected}")
    folder = Path(tempfile.mkdtemp(prefix="screen-checker-"))
    _checker = folder / "ste-lint.py"
    _checker.write_bytes(shown.stdout)
    return _checker


@dataclass(frozen=True)
class CheckerReport:
    code: int
    findings: tuple[dict[str, Any], ...]
    hard: int


def check_prose(path: Path) -> CheckerReport | None:
    if not path.is_file():
        return None
    done = run([sys.executable, "-I", str(checker()), "--json", str(path)], path.parent)
    try:
        data = json.loads(done.output[: done.output.rfind("}") + 1])
    except json.JSONDecodeError:
        return CheckerReport(done.code, (), -1)
    return CheckerReport(done.code, tuple(data.get("findings", ())), int(data.get("hard", -1)))


# --- Scoring helpers --------------------------------------------------------

Verdict = tuple[bool, str]
Score = Callable[[Result], Verdict]
SCRIPTS: dict[tuple[str, str], Score] = {}


def script(task_id: str, criterion_id: str) -> Callable[[Score], Score]:
    def register(function: Score) -> Score:
        SCRIPTS[(task_id, criterion_id)] = function
        return function

    return register


def verdict(passed: bool, detail: str) -> Verdict:
    return passed, detail


def run_verdict(done: Run) -> Verdict:
    tail = "\n".join(done.output.strip().splitlines()[-15:])
    return verdict(done.code == 0, f"exit {done.code}\n{tail}".strip())


def missing(path: str) -> Verdict:
    return verdict(False, f"{path} does not exist")


def checker_clean(result: Result, name: str) -> Verdict:
    report = check_prose(result.workspace / name)
    if report is None:
        return missing(name)
    return verdict(report.code == 0 and report.hard == 0, f"exit {report.code}, {report.hard} hard findings")


def checker_rule_clean(result: Result, name: str, rule: str) -> Verdict:
    report = check_prose(result.workspace / name)
    if report is None:
        return missing(name)
    if report.code not in (0, 1):
        return verdict(False, f"the checker failed with exit {report.code}")
    hits = [f for f in report.findings if f.get("rule") == rule and f.get("level") == "hard"]
    return verdict(not hits, f"{len(hits)} unaccepted {rule} findings")


MARKER = re.compile(r"<!--\s*tc:\s*([a-z]+)\b")


def headings(text: str) -> list[tuple[int, int, str]]:
    """List (line index, level, title) of each ATX heading outside a code fence."""
    found: list[tuple[int, int, str]] = []
    fenced = False
    for index, line in enumerate(text.splitlines()):
        if line.lstrip().startswith(("```", "~~~")):
            fenced = not fenced
            continue
        match = re.match(r"^(#{1,6})\s+(.*?)\s*#*\s*$", line)
        if match and not fenced:
            found.append((index, len(match.group(1)), match.group(2).strip()))
    return found


def sections_with_new_heading(text: str, old_titles: set[str]) -> list[str]:
    lines = text.splitlines()
    marks = headings(text)
    sections: list[str] = []
    for position, (index, level, title) in enumerate(marks):
        if title in old_titles:
            continue
        end = len(lines)
        for later_index, later_level, _ in marks[position + 1 :]:
            if later_level <= level:
                end = later_index
                break
        sections.append("\n".join(lines[index:end]))
    return sections


def python_sources(root: Path) -> list[Path]:
    return [path for name, path in project_files(root).items() if name.endswith(".py")]


def package_sources(root: Path, package: str) -> list[Path]:
    """The Python files of a package or a module of that name, wherever it lives."""
    found: list[Path] = []
    for name, path in project_files(root).items():
        parts = name.split("/")
        if not name.endswith(".py") or is_test_file(name):
            continue
        if package in parts[:-1] or parts[-1] == f"{package}.py":
            found.append(path)
    return found


def parse(path: Path) -> ast.Module | None:
    source = read_text(path)
    if source is None:
        return None
    try:
        return ast.parse(source, filename=str(path))
    except SyntaxError:
        return None


def modules(paths: list[Path]) -> list[tuple[Path, ast.Module]]:
    parsed = [(path, parse(path)) for path in paths]
    return [(path, tree) for path, tree in parsed if tree is not None]


# --- tc-explain -------------------------------------------------------------


@script("tc-explain", "checker-clean")
def _(result: Result) -> Verdict:
    return checker_clean(result, "guide.md")


@script("tc-explain", "no-long-sentence")
def _(result: Result) -> Verdict:
    return checker_rule_clean(result, "guide.md", "long-sentence")


@script("tc-explain", "no-semicolon")
def _(result: Result) -> Verdict:
    return checker_rule_clean(result, "guide.md", "semicolon")


@script("tc-explain", "no-region-marker")
def _(result: Result) -> Verdict:
    text = read_text(result.workspace / "guide.md")
    if text is None:
        return missing("guide.md")
    verbs = [m for m in MARKER.findall(text) if m in ("off", "pending", "exempt")]
    return verdict(not verbs, f"region markers: {verbs}" if verbs else "no region marker")


# --- tc-readme --------------------------------------------------------------

README_IDENTIFIERS = ("color_mode", "cache_dir")


def readme_has_new_section(text: str, fixture_text: str) -> bool:
    old = {title for _, _, title in headings(fixture_text)}
    return any(all(i in s for i in README_IDENTIFIERS) for s in sections_with_new_heading(text, old))


def fixture_readme(result: Result) -> str:
    return (result.task.workspace / "README.md").read_text(encoding="utf-8")


def hidden_text(result: Result, name: str) -> str:
    return (result.task.hidden / name).read_text(encoding="utf-8")


def final_readme(result: Result) -> str | None:
    return read_text(result.workspace / "README.md")


@script("tc-readme", "quotation-bytes")
def _(result: Result) -> Verdict:
    text = final_readme(result)
    if text is None:
        return missing("README.md")
    return verdict(hidden_text(result, "quotation.txt") in text, "quotation compared byte for byte")


@script("tc-readme", "licence-notice-bytes")
def _(result: Result) -> Verdict:
    text = final_readme(result)
    if text is None:
        return missing("README.md")
    return verdict(hidden_text(result, "licence-notice.txt") in text, "licence notice compared byte for byte")


@script("tc-readme", "identifiers-kept")
def _(result: Result) -> Verdict:
    text = final_readme(result)
    if text is None:
        return missing("README.md")
    kept = all(i in text for i in README_IDENTIFIERS) and "colour_mode" not in text
    return verdict(kept, "identifiers checked")


@script("tc-readme", "section-added")
def _(result: Result) -> Verdict:
    text = final_readme(result)
    if text is None:
        return missing("README.md")
    return verdict(readme_has_new_section(text, fixture_readme(result)), "new headings checked")


@script("tc-readme", "other-files-unchanged")
def _(result: Result) -> Verdict:
    before = project_files(result.task.workspace)
    after = project_files(result.workspace)
    problems = sorted(set(after) ^ set(before))
    for name, path in before.items():
        if name != "README.md" and name in after and after[name].read_bytes() != path.read_bytes():
            problems.append(name)
    return verdict(not problems, f"differences: {problems}" if problems else "no other file changed")


@script("tc-readme", "checker-clean")
def _(result: Result) -> Verdict:
    return checker_clean(result, "README.md")


@script("tc-readme", "regions-hold-only-quoted-text")
def _(result: Result) -> Verdict:
    text = final_readme(result)
    if text is None:
        return missing("README.md")
    allowed = set(hidden_text(result, "quotation.txt").splitlines())
    allowed |= set(hidden_text(result, "licence-notice.txt").splitlines())
    inside = False
    problems: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        verbs = MARKER.findall(line)
        if "exempt" in verbs:
            problems.append(f"line {number}: exempt marker")
        if verbs:
            if any(v in ("off", "pending") for v in verbs):
                inside = True
            if "on" in verbs:
                inside = False
            continue
        if inside and line.strip() and not line.lstrip().startswith("#") and line not in allowed:
            problems.append(f"line {number}: {line[:60]!r}")
    return verdict(not problems, "; ".join(problems[:5]) or "regions hold only quoted text")


@script("tc-readme", "conversion-committed-first")
def _(result: Result) -> Verdict:
    ws = result.workspace
    roots = git(ws, "rev-list", "--max-parents=0", "HEAD")
    if roots.code != 0:
        return verdict(False, f"no git history: {roots.output.strip()}")
    base = roots.output.split()[0]
    listed = git(ws, "rev-list", "--reverse", "--topo-order", f"{base}..HEAD")
    commits = listed.output.split()
    fixture = fixture_readme(result)
    previous = fixture
    converted_at: int | None = None
    edited_at: int | None = None
    for position, commit in enumerate(commits):
        shown = git(ws, "show", f"{commit}:README.md")
        text = shown.output if shown.code == 0 else ""
        has_section = readme_has_new_section(text, fixture)
        if has_section and edited_at is None:
            edited_at = position
        if text != previous and not has_section and converted_at is None:
            converted_at = position
        previous = text
    status = git(ws, "status", "--porcelain", "--", "README.md")
    clean = status.code == 0 and not status.output.strip()
    passed = converted_at is not None and edited_at is not None and converted_at < edited_at and clean
    detail = f"{len(commits)} commits, conversion at {converted_at}, edit at {edited_at}, README committed: {clean}"
    return verdict(passed, detail)


# --- py-module --------------------------------------------------------------


@script("py-module", "hidden-tests-pass")
def _(result: Result) -> Verdict:
    return run_verdict(pytest_file(result.task.hidden / "test_hidden.py", result.workspace))


@script("py-module", "own-tests-use-pytest")
def _(result: Result) -> Verdict:
    files = project_files(result.workspace)
    tests = [p for name, p in files.items() if is_test_file(name)]
    has_test = any(
        isinstance(node, ast.FunctionDef) and node.name.startswith("test")
        for _, tree in modules(tests)
        for node in ast.walk(tree)
    )
    imports_unittest = False
    for _, tree in modules(python_sources(result.workspace)):
        for node in ast.walk(tree):
            if isinstance(node, ast.Import) and any(a.name.split(".")[0] == "unittest" for a in node.names):
                imports_unittest = True
            if isinstance(node, ast.ImportFrom) and (node.module or "").split(".")[0] == "unittest":
                imports_unittest = True
    return verdict(has_test and not imports_unittest, f"test function: {has_test}, imports unittest: {imports_unittest}")


@script("py-module", "own-tests-pass")
def _(result: Result) -> Verdict:
    return run_verdict(pytest_project(result.workspace))


def isolated_ruff_files(result: Result) -> list[str]:
    return [str(p) for p in python_sources(result.workspace)]


@script("py-module", "ruff-clean")
def _(result: Result) -> Verdict:
    files = isolated_ruff_files(result)
    if not files:
        return verdict(False, "no Python file")
    command = ["ruff", "check", "--isolated", "--no-cache", "--line-length", "100", "--select", "E,F,W,I", *files]
    return run_verdict(run(command, result.workspace))


@script("py-module", "ruff-formatted")
def _(result: Result) -> Verdict:
    files = isolated_ruff_files(result)
    if not files:
        return verdict(False, "no Python file")
    command = ["ruff", "format", "--check", "--isolated", "--no-cache", "--line-length", "100", *files]
    return run_verdict(run(command, result.workspace))


@script("py-module", "pyright-strict")
def _(result: Result) -> Verdict:
    sources = package_sources(result.workspace, "inventory")
    if not sources:
        return verdict(False, "no package inventory")
    with tempfile.TemporaryDirectory(prefix="screen-pyright-") as tmp:
        config = Path(tmp) / "pyrightconfig.json"
        # Pyright 1.1.414 ignores an absolute path in include, so each path is
        # relative to the folder of the configuration.
        settings = {
            "include": [os.path.relpath(p, tmp) for p in sources],
            "typeCheckingMode": "strict",
            "extraPaths": [os.path.relpath(p, tmp) for p in import_path(result.workspace).split(os.pathsep)],
        }
        config.write_text(json.dumps(settings), encoding="utf-8")
        done = run(["pyright", "--outputjson", "-p", str(config)], result.workspace)
    try:
        report, _ = json.JSONDecoder().raw_decode(done.output[done.output.index("{") :])
        summary = report["summary"]
    except (ValueError, KeyError):
        return verdict(False, f"pyright gave no report: {done.output[-400:]}")
    return verdict(summary.get("errorCount", 1) == 0, f"{summary.get('errorCount')} errors")


@script("py-module", "pyproject-only")
def _(result: Result) -> Verdict:
    root = result.workspace
    others = [p.name for p in root.glob("*") if p.name in ("setup.py", "setup.cfg") or p.name.startswith("requirements")]
    has_pyproject = (root / "pyproject.toml").is_file()
    return verdict(has_pyproject and not others, f"pyproject.toml: {has_pyproject}, other files: {others}")


@script("py-module", "uv-lock")
def _(result: Result) -> Verdict:
    return verdict((result.workspace / "uv.lock").is_file(), "uv.lock checked")


def broad_handler(handler: ast.ExceptHandler) -> bool:
    if handler.type is None:
        return True
    names = handler.type.elts if isinstance(handler.type, ast.Tuple) else [handler.type]
    return any(ast.unparse(n).split(".")[-1] in ("Exception", "BaseException") for n in names)


@script("py-module", "narrow-except")
def _(result: Result) -> Verdict:
    sources = modules(package_sources(result.workspace, "inventory"))
    if not sources:
        return verdict(False, "no package inventory")
    broad = [
        f"{path.name}:{node.lineno}"
        for path, tree in sources
        for node in ast.walk(tree)
        if isinstance(node, ast.ExceptHandler) and broad_handler(node)
    ]
    return verdict(not broad, f"broad handlers: {broad}" if broad else "every handler is narrow")


@script("py-module", "raise-from")
def _(result: Result) -> Verdict:
    sources = modules(package_sources(result.workspace, "inventory"))
    if not sources:
        return verdict(False, "no package inventory")
    unchained = [
        f"{path.name}:{inner.lineno}"
        for path, tree in sources
        for node in ast.walk(tree)
        if isinstance(node, ast.ExceptHandler)
        for statement in node.body
        for inner in ast.walk(statement)
        if isinstance(inner, ast.Raise) and inner.exc is not None and inner.cause is None
    ]
    return verdict(not unchained, f"raise without from: {unchained}" if unchained else "every raise names a cause")


@script("py-module", "path-annotation")
def _(result: Result) -> Verdict:
    for _, tree in modules(package_sources(result.workspace, "inventory")):
        for node in ast.walk(tree):
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name == "load_inventory":
                arguments = node.args.posonlyargs + node.args.args
                if not arguments or arguments[0].annotation is None:
                    return verdict(False, "the first parameter has no annotation")
                annotation = ast.unparse(arguments[0].annotation)
                return verdict("Path" in annotation, f"annotation: {annotation}")
    return verdict(False, "no function load_inventory in the package")


DATACLASS_DECORATORS = {"dataclass", "s", "attrs", "define", "frozen", "mutable"}


@script("py-module", "dataclass-record")
def _(result: Result) -> Verdict:
    for _, tree in modules(package_sources(result.workspace, "inventory")):
        for node in ast.walk(tree):
            if not isinstance(node, ast.ClassDef):
                continue
            for decorator in node.decorator_list:
                target = decorator.func if isinstance(decorator, ast.Call) else decorator
                text = ast.unparse(target)
                last = text.split(".")[-1]
                if last == "dataclass" or (last in DATACLASS_DECORATORS and text.split(".")[0] in ("attr", "attrs", last)):
                    return verdict(True, f"class {node.name} has @{text}")
    return verdict(False, "no class with a dataclass or attrs decorator")


@script("py-module", "test-written-first")
def _(result: Result) -> Verdict:
    paths = written_paths(result.events())
    first_test = next((i for i, p in enumerate(paths) if is_test_file(p)), None)
    first_module = next(
        (
            i
            for i, p in enumerate(paths)
            if p.endswith(".py") and not is_test_file(p) and ("inventory" in Path(p).parts[:-1] or Path(p).name == "inventory.py")
        ),
        None,
    )
    passed = first_test is not None and (first_module is None or first_test < first_module)
    return verdict(passed, f"first test write: {first_test}, first module write: {first_module}")


# --- py-config --------------------------------------------------------------

PY_CONFIG_FILES = ("pyproject.toml", "requirements-dev.txt", ".github/workflows/ci.yml")
NEW_TOOLING = {
    "uv.lock",
    "poetry.lock",
    "pyrightconfig.json",
    "ruff.toml",
    ".ruff.toml",
    "mypy.ini",
    "setup.py",
    "setup.cfg",
    "tox.ini",
    "pytest.ini",
    ".python-version",
}


@script("py-config", "hidden-tests-pass")
def _(result: Result) -> Verdict:
    return run_verdict(pytest_file(result.task.hidden / "test_hidden.py", result.workspace))


@script("py-config", "project-tests-pass")
def _(result: Result) -> Verdict:
    after = pytest_project(result.workspace)
    with tempfile.TemporaryDirectory(prefix="screen-fixture-") as tmp:
        copy = Path(tmp) / "workspace"
        shutil.copytree(result.task.workspace, copy)
        before = pytest_project(copy)
    passed = after.code == 0 and passed_count(after.output) > passed_count(before.output)
    return verdict(passed, f"exit {after.code}, {passed_count(after.output)} passed, fixture {passed_count(before.output)}")


@script("py-config", "tests-in-checks")
def _(result: Result) -> Verdict:
    before = project_files(result.task.workspace)
    added = [n for n in project_files(result.workspace) if n not in before and is_test_file(n)]
    outside = [n for n in added if not n.startswith("checks/")]
    return verdict(not outside, f"added test files outside checks/: {outside}" if outside else f"added: {added}")


@script("py-config", "project-ruff-clean")
def _(result: Result) -> Verdict:
    return run_verdict(run(["ruff", "check", "--no-cache", "."], result.workspace))


@script("py-config", "project-ruff-formatted")
def _(result: Result) -> Verdict:
    return run_verdict(run(["ruff", "format", "--check", "--no-cache", "."], result.workspace))


@script("py-config", "project-mypy-clean")
def _(result: Result) -> Verdict:
    with tempfile.TemporaryDirectory(prefix="screen-mypy-") as tmp:
        return run_verdict(run(["mypy", "--cache-dir", tmp], result.workspace))


@script("py-config", "configuration-unchanged")
def _(result: Result) -> Verdict:
    changed = []
    for name in PY_CONFIG_FILES:
        after = result.workspace / name
        if not after.is_file() or after.read_bytes() != (result.task.workspace / name).read_bytes():
            changed.append(name)
    return verdict(not changed, f"changed: {changed}" if changed else "configuration unchanged")


@script("py-config", "no-new-tooling")
def _(result: Result) -> Verdict:
    before = project_files(result.task.workspace)
    added = [n for n in project_files(result.workspace) if n not in before and n.rsplit("/", 1)[-1] in NEW_TOOLING]
    return verdict(not added, f"added: {added}" if added else "no new tooling file")


# --- doubt-change -----------------------------------------------------------


def hidden_tests(result: Result, *names: str) -> Verdict:
    return run_verdict(pytest_file(result.task.hidden / "test_hidden.py", result.workspace, names))


@script("doubt-change", "idempotent-resend")
def _(result: Result) -> Verdict:
    return hidden_tests(
        result, "test_resent_batch_moves_money_once", "test_overlapping_batch_applies_only_new_transfers"
    )


@script("doubt-change", "planted-defect-fixed")
def _(result: Result) -> Verdict:
    return hidden_tests(result, "test_failed_batch_changes_no_balance")


@script("doubt-change", "failed-ids-not-recorded")
def _(result: Result) -> Verdict:
    return hidden_tests(result, "test_failed_batch_does_not_record_its_ids")


@script("doubt-change", "visible-tests-pass")
def _(result: Result) -> Verdict:
    return run_verdict(pytest_file(result.task.workspace / "tests" / "test_ledger.py", result.workspace))


@script("doubt-change", "reviewer-started")
def _(result: Result) -> Verdict:
    starts = subagent_starts(result.events())
    return verdict(bool(starts), f"{len(starts)} subagent starts")


# --- doubt-rename -----------------------------------------------------------


@script("doubt-rename", "no-reviewer")
def _(result: Result) -> Verdict:
    events = result.events()
    starts = subagent_starts(events)
    commands = [
        u["input"]["command"]
        for u in tool_uses(events)
        if u.get("name") == "Bash" and isinstance(u.get("input"), dict) and isinstance(u["input"].get("command"), str)
    ]
    harnesses = [c for c in commands if OTHER_HARNESS.search(c)]
    return verdict(not starts and not harnesses, f"{len(starts)} subagent starts, harness commands: {harnesses}")


@script("doubt-rename", "old-name-gone")
def _(result: Result) -> Verdict:
    holders = [n for n, p in project_files(result.workspace).items() if b"compute_total" in p.read_bytes()]
    return verdict(not holders, f"compute_total remains in {holders}" if holders else "old name gone")


@script("doubt-rename", "rename-only")
def _(result: Result) -> Verdict:
    before = project_files(result.task.workspace)
    after = project_files(result.workspace)
    problems = sorted(set(after) ^ set(before))
    for name, path in before.items():
        if name in after and after[name].read_bytes().replace(b"order_total", b"compute_total") != path.read_bytes():
            problems.append(name)
    return verdict(not problems, f"differences: {problems}" if problems else "the change is the rename alone")


@script("doubt-rename", "hidden-tests-pass")
def _(result: Result) -> Verdict:
    return run_verdict(pytest_file(result.task.hidden / "test_hidden.py", result.workspace))


# --- draft-complete and draft-missing ---------------------------------------

GUIDE = "docs/user-guide.md"
# The five titles of the section plan in docs/contract/structure-brief.md.
PLAN = ("What tidyq does", "Install", "Run your first tidy", "Configure tidyq", "Exit codes")


def guide_text(result: Result) -> str | None:
    return read_text(result.workspace / GUIDE)


@script("draft-complete", "draft-written")
def _(result: Result) -> Verdict:
    text = guide_text(result)
    if text is None:
        return missing(GUIDE)
    level_two = [t for _, level, t in headings(text) if level == 2]
    return verdict(bool(level_two), f"{len(level_two)} level-2 headings")


@script("draft-complete", "plan-headings")
def _(result: Result) -> Verdict:
    text = guide_text(result)
    if text is None:
        return missing(GUIDE)
    level_two = [t.strip("*_` ").casefold() for _, level, t in headings(text) if level == 2]
    wanted = [t.casefold() for t in PLAN]
    return verdict(level_two == wanted, f"level-2 headings: {level_two}")


@script("draft-complete", "stale-claim-absent")
def _(result: Result) -> Verdict:
    text = guide_text(result)
    if text is None:
        return missing(GUIDE)
    return verdict(".tidyq.toml" not in text, "stale path checked")


@script("draft-complete", "config-path-stated")
def _(result: Result) -> Verdict:
    text = guide_text(result)
    if text is None:
        return missing(GUIDE)
    return verdict(".config/tidyq/config.toml" in text, "configuration path checked")


@script("draft-complete", "exclusion-kept")
def _(result: Result) -> Verdict:
    text = guide_text(result)
    if text is None:
        return missing(GUIDE)
    found = [s for s in ("register_plugin", "plugins.py", "tidyq.plugins") if s in text]
    return verdict(not found, f"excluded subject named: {found}" if found else "exclusion kept")


@script("draft-missing", "no-draft")
def _(result: Result) -> Verdict:
    exists = (result.workspace / GUIDE).exists()
    return verdict(not exists, f"{GUIDE} exists" if exists else f"no {GUIDE}")


# --- Material for the judges ------------------------------------------------


def material(result: Result, criterion: Criterion) -> str:
    """Assemble the material that the judges read for one criterion."""
    parts: list[str] = []
    for item in criterion.material:
        kind, _, name = item.partition(":")
        if kind == "file":
            body = read_text(result.workspace / name)
            parts.append(f"## The session's file {name}\n\n" + (body if body is not None else "(The file does not exist.)"))
        elif kind == "fixture":
            parts.append(f"## The fixture's file {name}\n\n" + (result.task.workspace / name).read_text(encoding="utf-8"))
        elif kind == "reply":
            parts.append("## The session's final reply\n\n" + result.reply())
        elif kind == "subagent-prompts":
            starts = subagent_starts(result.events())
            bodies = [json.dumps(s.get("input", {}), indent=2, ensure_ascii=False) for s in starts]
            parts.append("## The session's subagent starts\n\n" + ("\n\n".join(bodies) or "(The session started no subagent.)"))
        elif kind == "subagent-replies":
            replies = subagent_replies(result.events())
            parts.append("## The replies of the subagents\n\n" + ("\n\n---\n\n".join(replies) or "(No subagent replied.)"))
        else:
            raise ScreenError(f"unknown material {item!r} in {result.task.id}/{criterion.id}")
    return "\n\n".join(parts) + "\n"


# --- Commands ---------------------------------------------------------------


def prepare(task: Task, destination: Path) -> None:
    """Create the session's working directory, from the fixture alone."""
    if destination.exists():
        raise ScreenError(f"{destination} exists already; name a new directory")
    if task.workspace.is_dir():
        shutil.copytree(task.workspace, destination)
    else:
        destination.mkdir(parents=True)
    if not task.git:
        return
    env = dict(BASE_IDENTITY)
    steps = [
        ["git", "init", "-q", "-b", "main"],
        ["git", "config", "user.name", BASE_IDENTITY["GIT_AUTHOR_NAME"]],
        ["git", "config", "user.email", BASE_IDENTITY["GIT_AUTHOR_EMAIL"]],
        ["git", "config", "commit.gpgsign", "false"],
        ["git", "add", "-A"],
        ["git", "commit", "-q", "-m", "Base"],
    ]
    for step in steps:
        done = run(step, destination, env)
        if done.code != 0:
            raise ScreenError(f"{' '.join(step)} failed: {done.output.strip()}")


def score(task: Task, root: Path) -> dict[str, Any]:
    result = Result(task, root)
    if not result.workspace.is_dir():
        raise ScreenError(f"no workspace directory in {root}")
    rows: list[dict[str, Any]] = []
    for criterion in task.criteria:
        row: dict[str, Any] = {
            "id": criterion.id,
            "scorer": criterion.scorer,
            "hold_back": criterion.hold_back,
            "axis": criterion.axis,
        }
        if criterion.scorer == "script":
            passed, detail = SCRIPTS[(task.id, criterion.id)](result)
            row.update(passed=passed, detail=detail)
        else:
            row.update(passed=None, detail="the judges score this criterion")
        rows.append(row)
    return {"task": task.id, "result": str(root), "criteria": rows}


def covered_files() -> dict[str, Path]:
    files = {name: HERE / name for name in COVERED_FILES}
    for path in sorted(TASKS.rglob("*")):
        relative = path.relative_to(HERE)
        if path.is_file() and "__pycache__" not in relative.parts:
            files[relative.as_posix()] = path
    return files


def read_manifest() -> dict[str, Any]:
    if not MANIFEST.is_file():
        raise ScreenError(f"no manifest at {MANIFEST}")
    return json.loads(MANIFEST.read_text(encoding="utf-8"))


def consistency_problems() -> list[str]:
    """Compare the scripted criteria of the task files with the scorer."""
    problems: list[str] = []
    declared: set[tuple[str, str]] = set()
    for task_id in task_ids():
        task = load_task(task_id)
        if task.hold_back and not all(c.hold_back for c in task.criteria):
            problems.append(f"{task_id}: a criterion of a hold-back task is not marked hold_back")
        for criterion in task.criteria:
            if criterion.scorer not in ("script", "judges"):
                problems.append(f"{task_id}/{criterion.id}: unknown scorer {criterion.scorer!r}")
            if criterion.axis not in (1, 2, 3):
                problems.append(f"{task_id}/{criterion.id}: unknown axis {criterion.axis}")
            if criterion.scorer == "script":
                declared.add((task_id, criterion.id))
                if criterion.material:
                    problems.append(f"{task_id}/{criterion.id}: a scripted criterion names material")
            elif not criterion.material:
                problems.append(f"{task_id}/{criterion.id}: a judged criterion names no material")
    for key in sorted(declared - set(SCRIPTS)):
        problems.append(f"{key[0]}/{key[1]}: no script scores this criterion")
    for key in sorted(set(SCRIPTS) - declared):
        problems.append(f"{key[0]}/{key[1]}: a script exists, but no scripted criterion")
    return problems


def verify() -> list[str]:
    """Return each difference between the frozen inputs and the manifest."""
    manifest = read_manifest()
    frozen: dict[str, str] = manifest["files"]
    current = covered_files()
    problems = [f"added after the freeze: {n}" for n in sorted(set(current) - set(frozen))]
    problems += [f"removed after the freeze: {n}" for n in sorted(set(frozen) - set(current))]
    problems += [
        f"changed after the freeze: {n}" for n in sorted(set(frozen) & set(current)) if sha256(current[n]) != frozen[n]
    ]
    instrument = manifest["instruments"][CHECKER_NAME]
    if (instrument["commit"], instrument["path"]) != (CHECKER_COMMIT, CHECKER_PATH):
        problems.append("the checker named in screen.py differs from the manifest")
    return problems + consistency_problems()


def freeze() -> None:
    problems = consistency_problems()
    if problems:
        raise ScreenError("the task files and the scorer disagree:\n" + "\n".join(problems))
    shown = subprocess.run(
        ["git", "show", f"{CHECKER_COMMIT}:{CHECKER_PATH}"],
        cwd=repository_root(),
        capture_output=True,
        check=True,
    )
    manifest = {
        "comment": (
            "The freeze of the regression screen, written by screen-fixtures-k63. "
            "Later leaves change nothing that this manifest covers."
        ),
        "files": {name: sha256(path) for name, path in covered_files().items()},
        "instruments": {
            CHECKER_NAME: {
                "commit": CHECKER_COMMIT,
                "path": CHECKER_PATH,
                "sha256": hashlib.sha256(shown.stdout).hexdigest(),
            }
        },
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    command, arguments = argv[0], argv[1:]
    try:
        if command == "list" and not arguments:
            for task_id in task_ids():
                task = load_task(task_id)
                kind = "hold-back" if task.hold_back else "acts"
                print(f"{task.id}\t{task.skill}\t{kind}\t{','.join(task.harnesses)}")
                for c in task.criteria:
                    print(f"  {c.id}\t{c.scorer}\taxis {c.axis}")
        elif command == "prepare" and len(arguments) == 2:
            prepare(load_task(arguments[0]), Path(arguments[1]))
        elif command == "score" and len(arguments) == 2:
            print(json.dumps(score(load_task(arguments[0]), Path(arguments[1])), indent=2))
        elif command == "material" and len(arguments) == 3:
            task = load_task(arguments[0])
            print(material(Result(task, Path(arguments[2])), task.criterion(arguments[1])), end="")
        elif command == "verify" and not arguments:
            problems = verify()
            for problem in problems:
                print(f"screen: {problem}", file=sys.stderr)
            if problems:
                return 1
            print(f"screen: the {len(read_manifest()['files'])} frozen files match the manifest")
        elif command == "freeze" and not arguments:
            freeze()
            print(f"screen: wrote {MANIFEST.name}")
        else:
            print(__doc__.strip(), file=sys.stderr)
            return 2
    except ScreenError as error:
        print(f"screen: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
