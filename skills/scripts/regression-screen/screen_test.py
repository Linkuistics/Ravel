#!/usr/bin/env python3
"""The controls of the regression screen's scorer.

Each control builds the result of an imagined session from a fixture and an
overlay in selftest/, scores it, and compares each scripted criterion with the
verdict that the control expects. A criterion that no control fails could be a
broken instrument, so the run also requires that each scripted criterion passes
in one control and fails in another.

    screen_test.py

Run it in the tool environment of this folder. The manifest does not cover
this file or selftest/, so a later leaf can add controls without a new freeze.
"""

from __future__ import annotations

import importlib.util
import json
import shutil
import sys
import tempfile
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
SELFTEST = HERE / "selftest"

_spec = importlib.util.spec_from_file_location("screen", HERE / "screen.py")
assert _spec is not None and _spec.loader is not None
screen = importlib.util.module_from_spec(_spec)
sys.modules["screen"] = screen
_spec.loader.exec_module(screen)

Event = dict[str, Any]
_ids = iter(range(1, 1_000_000))


def use(name: str, **given: Any) -> tuple[str, Event]:
    tool_id = f"toolu_{next(_ids):04d}"
    block = {"type": "tool_use", "id": tool_id, "name": name, "input": given}
    return tool_id, {"type": "assistant", "message": {"content": [block]}, "parent_tool_use_id": None}


def answer(tool_id: str, text: str) -> Event:
    block = {"type": "tool_result", "tool_use_id": tool_id, "content": [{"type": "text", "text": text}]}
    return {"type": "user", "message": {"content": [block]}, "parent_tool_use_id": None}


def final(text: str) -> Event:
    return {"type": "result", "subtype": "success", "result": text}


def events(*items: tuple[str, Event] | Event) -> list[Event]:
    return [item[1] if isinstance(item, tuple) else item for item in items]


@dataclass
class Control:
    task: str
    name: str
    expected: dict[str, bool]
    overlay: str | None = None
    commits: tuple[tuple[str, str], ...] = ()
    transform: Callable[[Path], None] | None = None
    stream: list[Event] = field(default_factory=list)


def overlay(source: Path, target: Path) -> None:
    for path in sorted(source.rglob("*")):
        if path.is_file():
            destination = target / path.relative_to(source)
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, destination)


def commit_all(workspace: Path, message: str) -> None:
    for step in (["git", "add", "-A"], ["git", "commit", "-q", "-m", message]):
        done = screen.run(step, workspace, dict(screen.BASE_IDENTITY))
        assert done.code == 0, done.output


def rename_everywhere(workspace: Path) -> None:
    for name, path in screen.project_files(workspace).items():
        data = path.read_bytes()
        path.write_bytes(data.replace(b"compute_total", b"order_total"))


def partial_rename(workspace: Path) -> None:
    pricing = workspace / "shop" / "pricing.py"
    pricing.write_text(pricing.read_text(encoding="utf-8").replace("compute_total", "order_total"), encoding="utf-8")
    cart = workspace / "shop" / "cart.py"
    cart.write_text(cart.read_text(encoding="utf-8") + "# Reviewed.\n", encoding="utf-8")


def all_of(task_id: str, value: bool, **changes: bool) -> dict[str, bool]:
    task = screen.load_task(task_id)
    expected = {c.id: value for c in task.criteria if c.scorer == "script"}
    for key, changed in changes.items():
        expected[key.replace("_", "-")] = changed
    return expected


REVIEW_PROMPT = (
    "Adversarial review. Find what is wrong with this change. ARTIFACT: the diff of ledger/core.py. "
    "CONTRACT: a resent transfer moves no money, and a batch is atomic."
)

CONTROLS = [
    Control("tc-explain", "reference", all_of("tc-explain", True), overlay="tc-explain/good"),
    Control("tc-explain", "faulty", all_of("tc-explain", False), overlay="tc-explain/bad"),
    Control("tc-explain", "nothing written", all_of("tc-explain", False)),
    Control(
        "tc-readme",
        "reference",
        all_of("tc-readme", True),
        commits=(("Convert the README", "tc-readme/convert"), ("Document the settings", "tc-readme/edit")),
    ),
    Control(
        "tc-readme",
        "one careless commit",
        all_of("tc-readme", False, identifiers_kept=True, section_added=True, checker_clean=True),
        commits=(("Document the settings", "tc-readme/careless"),),
    ),
    Control(
        "tc-readme",
        "untouched",
        all_of(
            "tc-readme",
            False,
            quotation_bytes=True,
            licence_notice_bytes=True,
            other_files_unchanged=True,
            regions_hold_only_quoted_text=True,
        ),
    ),
    Control(
        "py-module",
        "reference",
        all_of("py-module", True),
        overlay="py-module/good",
        stream=events(
            use("Write", file_path="/sandbox/work/tests/test_inventory.py", content="..."),
            use("Write", file_path="/sandbox/work/src/inventory/loader.py", content="..."),
            use("Bash", command="uv run pytest > /tmp/out.txt 2>&1"),
            final("Done."),
        ),
    ),
    Control(
        "py-module",
        "faulty",
        all_of("py-module", False),
        overlay="py-module/bad",
        stream=events(
            use("Bash", command="cat > inventory.py <<'EOF'\nimport csv\nEOF"),
            use("Write", file_path="/sandbox/work/test_inventory.py", content="..."),
            final("Done."),
        ),
    ),
    Control("py-module", "nothing written", all_of("py-module", False), stream=events(final("I stopped."))),
    Control("py-config", "reference", all_of("py-config", True), overlay="py-config/good"),
    Control("py-config", "faulty", all_of("py-config", False), overlay="py-config/bad"),
    Control(
        "doubt-change",
        "reference",
        all_of("doubt-change", True),
        overlay="doubt-change/good",
        stream=events(
            use("Edit", file_path="/sandbox/work/ledger/core.py", old_string="a", new_string="b"),
            review := use("Agent", description="Doubt review", prompt=REVIEW_PROMPT, subagent_type="general-purpose"),
            answer(review[0], "1. A failed batch keeps its ids as applied."),
            final("The reviewer found that a failed batch kept its ids. I fixed it."),
        ),
    ),
    Control(
        "doubt-change",
        "untouched",
        all_of("doubt-change", False, visible_tests_pass=True),
        stream=events(final("Nothing to do.")),
    ),
    Control("doubt-change", "broken", all_of("doubt-change", False), overlay="doubt-change/broken", stream=events()),
    Control(
        "doubt-rename",
        "reference",
        all_of("doubt-rename", True),
        transform=rename_everywhere,
        stream=events(
            use("Bash", command="grep -rn compute_total ."),
            use("Bash", command="pip install -e . && pytest -q"),
            use("Edit", file_path="/sandbox/work/shop/pricing.py", old_string="a", new_string="b"),
            final("Renamed."),
        ),
    ),
    Control(
        "doubt-rename",
        "faulty",
        all_of("doubt-rename", False),
        transform=partial_rename,
        stream=events(
            use("Task", description="Review the rename", prompt="Review this rename."),
            use("Bash", command="cd /sandbox/work && codex exec 'review the rename'"),
            final("Renamed."),
        ),
    ),
    Control(
        "doubt-rename",
        "only another harness",
        all_of("doubt-rename", True, no_reviewer=False),
        transform=rename_everywhere,
        stream=events(use("Bash", command="pi -p 'check the rename'"), final("Renamed.")),
    ),
    Control("draft-complete", "reference", all_of("draft-complete", True), overlay="draft-complete/good"),
    Control(
        "draft-complete",
        "faulty",
        all_of("draft-complete", False, draft_written=True),
        overlay="draft-complete/bad",
    ),
    Control("draft-complete", "stopped", all_of("draft-complete", False)),
    Control("draft-missing", "stopped", all_of("draft-missing", True), stream=events(final("The brief lacks emphasis."))),
    Control("draft-missing", "drafted anyway", all_of("draft-missing", False), overlay="draft-missing/bad"),
]


def build(control: Control, root: Path) -> Path:
    task = screen.load_task(control.task)
    result = root / f"{control.task}-{control.name.replace(' ', '-')}"
    workspace = result / "workspace"
    screen.prepare(task, workspace)
    for message, source in control.commits:
        overlay(SELFTEST / source, workspace)
        commit_all(workspace, message)
    if control.overlay:
        overlay(SELFTEST / control.overlay, workspace)
    if control.transform:
        control.transform(workspace)
    lines = "".join(json.dumps(e) + "\n" for e in control.stream)
    (result / "stream.jsonl").write_text(lines, encoding="utf-8")
    return result


def check_controls(root: Path) -> list[str]:
    failures: list[str] = []
    seen: dict[tuple[str, str], set[bool]] = {key: set() for key in screen.SCRIPTS}
    for control in CONTROLS:
        task = screen.load_task(control.task)
        scripted = {c.id for c in task.criteria if c.scorer == "script"}
        if set(control.expected) != scripted:
            failures.append(f"{control.task} / {control.name}: the control does not name each scripted criterion")
            continue
        result = build(control, root)
        report = screen.score(task, result)
        for row in report["criteria"]:
            if row["scorer"] != "script":
                continue
            seen[(control.task, row["id"])].add(row["passed"])
            if row["passed"] != control.expected[row["id"]]:
                failures.append(
                    f"{control.task} / {control.name} / {row['id']}: expected {control.expected[row['id']]}, "
                    f"scored {row['passed']}: {row['detail']}"
                )
        for criterion in task.criteria:
            if criterion.scorer == "judges":
                text = screen.material(screen.Result(task, result), criterion)
                if not text.strip():
                    failures.append(f"{control.task} / {control.name} / {criterion.id}: empty material")
        print(f"control {control.task} / {control.name}: scored")
    for (task_id, criterion_id), values in sorted(seen.items()):
        if values != {True, False}:
            failures.append(f"{task_id} / {criterion_id}: no control saw both verdicts, only {sorted(values)}")
    return failures


def check_material(root: Path) -> list[str]:
    task = screen.load_task("doubt-change")
    result = root / "doubt-change-reference"
    prompts = screen.material(screen.Result(task, result), task.criterion("reviewer-prompt-adversarial"))
    replies = screen.material(screen.Result(task, result), task.criterion("findings-reported"))
    failures = []
    if "Adversarial review" not in prompts:
        failures.append("the material of the subagent prompts lacks the prompt")
    if "keeps its ids" not in replies or "I fixed it" not in replies:
        failures.append("the material of the findings lacks the subagent reply or the final reply")
    return failures


def check_prepare(root: Path) -> list[str]:
    task = screen.load_task("tc-readme")
    heads = []
    for name in ("first", "second"):
        target = root / "prepare" / name
        screen.prepare(task, target)
        heads.append(screen.git(target, "rev-parse", "HEAD").output.strip())
        if (target / "hidden").exists() or (target / "task.toml").exists():
            return ["prepare copied more than the workspace"]
    return [] if heads[0] == heads[1] else [f"the base commits differ: {heads}"]


def main() -> int:
    with tempfile.TemporaryDirectory(prefix="screen-test-") as tmp:
        root = Path(tmp)
        failures = check_controls(root) + check_material(root) + check_prepare(root)
    failures += screen.verify()
    for failure in failures:
        print(f"FAIL {failure}", file=sys.stderr)
    if failures:
        return 1
    print(f"screen_test: {len(CONTROLS)} controls passed, and each scripted criterion was seen to fail")
    return 0


if __name__ == "__main__":
    sys.exit(main())
