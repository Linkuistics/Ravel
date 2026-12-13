#!/usr/bin/env python3
"""Run the regression screen on real harnesses, and report it.

The screen starts each session through the real `ravel start-session`, in a
fresh sandbox home with the owner's sign-in. It runs three variants of each
screened skill: the original text, the simplified text and no guidance. It
scores the scripted criteria with screen.py, prepares the other criteria for
two blind judges, and writes a summary report. Every output goes to a report
directory outside this repository. A real run spends subscription usage, so
no default task runs it. README.md describes the screen.

    harness.py run --ravel RAVEL [--codex-client CLIENT]
    harness.py report REPORT

`run` needs the Ravel binary and, for Codex, the Codex client of the launcher
(launcher/scripts/codex-trial-client.py). The root task `regression-screen`
builds Ravel and passes both paths. `report` writes the summary again, after
the judges have filled their verdicts.

Environment of `run`:
  SCREEN_REPORT           the report directory, which must not exist yet and
                          must be outside this repository (default: a new
                          directory under TMPDIR)
  SCREEN_SESSIONS         the sessions of each variant (default: 3)
  SCREEN_TASKS            a comma-separated list of tasks (default: every task)
  SCREEN_HARNESSES        a comma-separated list of harnesses (default:
                          claude,codex)
  SCREEN_CLAUDE_MODEL     the model of each Claude Code session (default: sonnet)
  SCREEN_CLAUDE_EFFORT    the effort of each Claude Code session (default: high)
  SCREEN_CODEX_MODEL      the model of each Codex session (no default; needed
                          when Codex runs)
  SCREEN_CODEX_EFFORT     the effort of each Codex session (default: medium)
  SCREEN_SIMPLIFIED_COMMIT  the commit of the simplified text (default: HEAD)
  SCREEN_SESSION_TIMEOUT  the seconds of one session before the runner ends it
                          (default: 2700)
Test seams, used by harness_test.py and never by an owner:
  SCREEN_CLAUDE_PROGRAM   the Claude Code program, instead of the one on PATH.
                          It also skips the sign-in check.
  SCREEN_CODEX_PROGRAM    the Codex program, instead of the one on PATH. It
                          also skips the sign-in check.
"""

from __future__ import annotations

import hashlib
import io
import json
import os
import platform
import random
import re
import secrets
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
SCREEN = HERE / "screen.py"
TASKS = HERE / "tasks"

VARIANTS = ("original", "simplified", "none")
HARNESSES = ("claude", "codex")
KIND = "screen"
JUDGES = ("judge-1", "judge-2")

# The snapshot commits of the original text (review-method-k29, question 3).
WRITING_SNAPSHOT = "bfe85a9e3c6a69058c7d6f953842c35ab95e2bcc"
ENGINEERING_SNAPSHOT = "9d1911bf18f4e1abcf52b94b72e7ff2753cdff85"
# The commit of the one skill form (pack-form-k28). The writing rules at their
# snapshot still carry the plugin form of each harness, so their original
# variant takes the parts of the skill form from this commit.
PACK_FORM_COMMIT = "f854ecfe3fd71e7ad3e8c4eae4fb200338d87ff9"
# The commit that put Grove's core skills into skills/looper (looper-skills-k58),
# before any review. The first run, screen-run-k70, carried this spine. A run
# record that names no spine of its own names this one.
FIRST_SPINE_COMMIT = "f8ca3a1d12d1512ad4d3a3fb4f839763f262a9b5"


@dataclass(frozen=True)
class Form:
    """The parts of the skill form that a snapshot lacks, from PACK_FORM_COMMIT."""

    path: str
    files: tuple[str, ...]
    drop: tuple[str, ...]


@dataclass(frozen=True)
class Skill:
    identifier: str
    tree: str
    snapshot: str
    snapshot_path: str
    form: Form | None = None

    @property
    def current_id(self) -> str:
        # Keep the screen namespace, but install the directory that agrees
        # with the current front matter. The snapshot keeps its original ID.
        namespace = self.identifier.split(":", 1)[0]
        return f"{namespace}:{Path(self.tree).name}"


# The screen keeps its identifiers and its frozen inputs. The writing folder
# became the communication folder after the screen froze, so the identifiers
# of the namespace `writing` name skills in that folder. Each snapshot path
# keeps the old folder, because it names the file at its snapshot commit.
COMMUNICATION = "skills/communication/plugins/communication"
TC = "writing/plugins/writing/craft/technical-communication"
SKILLS = {
    skill.identifier: skill
    for skill in (
        Skill(
            "writing:technical-communication",
            f"{COMMUNICATION}/craft/writing-in-controlled-english",
            WRITING_SNAPSHOT,
            f"packs/{TC}",
            Form(
                path=f"packs/{TC}",
                files=("scripts/tc-hook", "scripts/tc_hook.py"),
                drop=(".claude-plugin", ".codex-plugin", "hooks", "harnesses"),
            ),
        ),
        Skill(
            "writing:grove-draft",
            f"{COMMUNICATION}/skills/grove-draft",
            WRITING_SNAPSHOT,
            "packs/writing/plugins/writing/skills/grove-draft",
        ),
        Skill(
            "writing:editorial-family",
            f"{COMMUNICATION}/skills/coordinating-editorial-stages",
            WRITING_SNAPSHOT,
            "packs/writing/plugins/writing/skills/editorial-family",
        ),
        Skill(
            "engineering:coding-style-python",
            "skills/engineering/plugins/engineering/craft/applying-python-coding-conventions",
            ENGINEERING_SNAPSHOT,
            "packs/engineering/plugins/engineering/craft/coding-style-python",
        ),
        Skill(
            "engineering:doubt-driven-development",
            "skills/engineering/plugins/engineering/craft/challenging-decisions-during-development",
            ENGINEERING_SNAPSHOT,
            "packs/engineering/plugins/engineering/craft/doubt-driven-development",
        ),
    )
}
SPINE = ("looper:grove", "skills/looper/plugins/looper/skills/grove")

# The general skills that the draft stage loads, directly or through the spine
# and the skills that it loads (screen-rerun-k190). No variant screens them, so
# both guided variants take each one from the simplified commit, and a run
# refuses copies that differ. They are not part of the freeze, so they take the
# namespace of their folder. The spine only mentions
# `challenging-decisions-during-development`, and two of these skills cite
# `writing-in-controlled-english` with a fallback, so the runner supplies neither.
ENGINEERING_CRAFT = "skills/engineering/plugins/engineering/craft"
PROCESS_CRAFT = "skills/process/plugins/process/craft"
GENERAL = {
    **{
        f"communication:{name}": f"{COMMUNICATION}/craft/{name}"
        for name in ("asking-a-person-to-decide", "communicating-clearly", "drawing-figures", "writing-documents")
    },
    **{
        f"engineering:{name}": f"{ENGINEERING_CRAFT}/{name}"
        for name in (
            "checking-a-repository-wide-claim",
            "maintaining-a-taskfile",
            "supervising-delegated-work",
            "taking-a-measurement",
        )
    },
    **{
        f"process:{name}": f"{PROCESS_CRAFT}/{name}"
        for name in ("maintaining-the-glossary", "recording-decisions", "writing-specs")
    },
}
# Pin the spine with its general skills so its directed loads match their names.
SHARED = {SPINE[0]: SPINE[1], **GENERAL}

# The skills that a screened skill loads by name. They are available skills of
# its guided variants.
DEPENDENCIES = {"writing:grove-draft": ("looper:grove", "writing:editorial-family", *sorted(GENERAL))}

# The route arguments of each harness, after Ravel's own options. Each harness
# writes and runs commands without a question, so that a session can run its
# tests and make the commit of tc-readme.
CLAUDE_TOOLS = "Bash,Read,Write,Edit,MultiEdit,NotebookEdit,Glob,Grep,Skill,Task,Agent,TodoWrite"
ROUTE_ARGS = {
    "claude": [
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--permission-mode",
        "acceptEdits",
        "--allowedTools",
        CLAUDE_TOOLS,
    ],
    "codex": ["-c", 'approval_policy="never"', "-c", 'sandbox_mode="danger-full-access"'],
}
PROVIDERS = {"claude": "anthropic", "codex": "openai"}
ADAPTERS = {"claude": "claude-code", "codex": "codex"}

# The sandbox home (docs/specs/configuration-evaluation.md, "Sandbox home for
# real harness runs", and launcher/scripts/harness-sandbox.sh). It reuses one
# path of the real home: the sign-in store of the harness.
REFUSED_CLAUDE = (
    "CLAUDE_CONFIG_DIR",
    "CLAUDE_SECURESTORAGE_CONFIG_DIR",
    "CLAUDE_CODE_PLUGIN_CACHE_DIR",
    "CLAUDE_CODE_PLUGIN_DIRS",
    "CLAUDE_CODE_PLUGIN_SEED_DIR",
)
REMOVED = (
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "OPENAI_API_KEY",
    "CODEX_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "GOOGLE_GENAI_USE_VERTEXAI",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "CODEX_HOME",
    "PWD",
    "OLDPWD",
)
# The prefixes of the variables of an outer session (Claude Code, Ravel, Grove
# and the legacy dispatch) and of this runner. The last two move the state of
# the writing rules out of the sandbox home: an off file there switches off
# every hook of the skill, and its logs would mix the sessions. Without them,
# each XDG location and that state fall back into the sandbox home.
REMOVED_PREFIXES = (
    "CLAUDE",
    "RAVEL_",
    "GROVE_",
    "HARNESS_DISPATCH_",
    "SCREEN_",
    "XDG_",
    "TECHNICAL_COMMUNICATION_",
)

# The mark of a session that the runner ended at its timeout. The Codex client
# writes `terminated` when it ends the app-server after its last step, which
# can follow a completed turn, so this mark has a name of its own.
TIMEOUT_MARK = "screen-timeout"

NONCE = re.compile(r"\b[0-9a-f]{32}\b")


class HarnessError(Exception):
    """A refusal of the runner, with its reason."""


def note(message: str) -> None:
    print(f"regression-screen: {message}", flush=True)


# --- Paths and commands ------------------------------------------------------


def physical(path: Path) -> Path:
    return path.resolve()


def inside(path: Path, root: Path) -> bool:
    return physical(path).is_relative_to(physical(root))


def run(
    command: list[str], cwd: Path, env: dict[str, str] | None = None, timeout: float | None = None
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, capture_output=True, text=True, check=False, timeout=timeout)


def repository_root() -> Path:
    done = run(["git", "rev-parse", "--show-toplevel"], HERE)
    if done.returncode != 0:
        raise HarnessError(f"this folder is not in a git repository: {done.stderr.strip()}")
    return Path(done.stdout.strip())


def git_bytes(root: Path, *arguments: str) -> bytes:
    done = subprocess.run(["git", *arguments], cwd=root, capture_output=True, check=False)
    if done.returncode != 0:
        raise HarnessError(f"git {' '.join(arguments)} failed: {done.stderr.decode(errors='replace').strip()}")
    return done.stdout


def full_commit(root: Path, revision: str) -> str:
    return git_bytes(root, "rev-parse", "--verify", f"{revision}^{{commit}}").decode().strip()


def extract(root: Path, commit: str, path: str, destination: Path) -> None:
    """Write the directory PATH of COMMIT to DESTINATION, with its file modes."""
    archive = git_bytes(root, "archive", "--format=tar", commit, path)
    prefix = path.rstrip("/") + "/"
    destination.mkdir(parents=True)
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        for member in tar.getmembers():
            if not member.name.startswith(prefix) or not (member.isfile() or member.isdir()):
                continue
            target = destination / member.name[len(prefix) :]
            if member.isdir():
                target.mkdir(parents=True, exist_ok=True)
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            source = tar.extractfile(member)
            assert source is not None
            target.write_bytes(source.read())
            target.chmod(0o755 if member.mode & 0o111 else 0o644)
    if not any(destination.iterdir()):
        raise HarnessError(f"{commit} holds no directory {path}")


def tree_files(root: Path) -> dict[str, bytes]:
    return {p.relative_to(root).as_posix(): p.read_bytes() for p in sorted(root.rglob("*")) if p.is_file()}


def tree_digest(root: Path) -> str:
    digest = hashlib.sha256()
    for name, body in tree_files(root).items():
        mode = "x" if os.access(root / name, os.X_OK) else "-"
        digest.update(f"{name}\0{mode}\0{len(body)}\0".encode())
        digest.update(body)
    return digest.hexdigest()


def split_front_matter(text: str) -> tuple[str, str]:
    if not text.startswith("---\n"):
        raise HarnessError("a SKILL.md has no front matter")
    end = text.index("\n---\n", 4) + len("\n---\n")
    return text[:end], text[end:]


# --- Variants ----------------------------------------------------------------


def build_original(root: Path, skill: Skill, destination: Path) -> None:
    """The snapshot text of SKILL, in Ravel's skill form."""
    extract(root, skill.snapshot, skill.snapshot_path, destination)
    if skill.form is None:
        return
    snapshot = tree_files(destination)
    for name in skill.form.drop:
        shutil.rmtree(destination / name)
    for name in skill.form.files:
        body = git_bytes(root, "show", f"{PACK_FORM_COMMIT}:{skill.form.path}/{name}")
        (destination / name).write_bytes(body)
        (destination / name).chmod(0o755 if name.endswith("tc-hook") else 0o644)
    form_skill = git_bytes(root, "show", f"{PACK_FORM_COMMIT}:{skill.form.path}/SKILL.md").decode()
    form_head, _ = split_front_matter(form_skill)
    _, snapshot_body = split_front_matter(snapshot["SKILL.md"].decode())
    (destination / "SKILL.md").write_text(form_head + snapshot_body, encoding="utf-8")
    # Every other byte is the snapshot's.
    for name, body in tree_files(destination).items():
        if name in skill.form.files or name == "SKILL.md":
            continue
        if snapshot.get(name) != body:
            raise HarnessError(f"the original variant of {skill.identifier} differs from the snapshot in {name}")


def build_skill(root: Path, identifier: str, variant: str, simplified: str, destination: Path) -> None:
    if identifier in SHARED:
        extract(root, simplified, SHARED[identifier], destination)
    elif variant == "original":
        build_original(root, SKILLS[identifier], destination)
    else:
        extract(root, simplified, SKILLS[identifier].tree, destination)


@dataclass(frozen=True)
class Selection:
    applied: tuple[str, ...]
    available: tuple[str, ...]


def installed_id(identifier: str, variant: str) -> str:
    if variant == "simplified" and identifier in SKILLS:
        return SKILLS[identifier].current_id
    return identifier


def selection(skill: str, variant: str) -> Selection:
    if variant == "none":
        return Selection((), ())
    available = tuple(installed_id(dep, variant) for dep in DEPENDENCIES.get(skill, ()))
    return Selection((installed_id(skill, variant),), available)


def build_variants(root: Path, skills: set[str], simplified: str, store: Path) -> dict[str, dict[str, str]]:
    """Build each variant's skill trees once, under STORE/VARIANT/NAMESPACE/NAME."""
    needed = skills.union(*(DEPENDENCIES.get(skill, ()) for skill in skills))
    digests: dict[str, dict[str, str]] = {}
    for variant in ("original", "simplified"):
        digests[variant] = {}
        for identifier in sorted(needed):
            installed = installed_id(identifier, variant)
            namespace, name = installed.split(":", 1)
            destination = store / variant / namespace / name
            build_skill(root, identifier, variant, simplified, destination)
            digests[variant][installed] = tree_digest(destination)
    for identifier in SHARED:
        if len({digests[v].get(identifier) for v in digests if identifier in digests[v]}) > 1:
            raise HarnessError(f"{identifier} differs between the guided variants")
    return digests


# --- Configuration -----------------------------------------------------------


@dataclass(frozen=True)
class Route:
    harness: str
    program: Path
    model: str
    effort: str
    seam: bool


def lua_string(value: str) -> str:
    if not value.isascii() or not value.isprintable():
        raise HarnessError(f"{value!r} is not a plain ASCII value")
    return json.dumps(value)


def config_lua(route: Route, chosen: Selection) -> str:
    def items(values: tuple[str, ...] | list[str]) -> str:
        return ", ".join(lua_string(v) for v in values)

    head = (
        f"{{ harness = {lua_string(route.harness)}, provider = {lua_string(PROVIDERS[route.harness])}, "
        f"model = {lua_string(route.model)}, effort = {lua_string(route.effort)} }}"
    )
    return (
        "-- The kind of one session of the regression screen.\n"
        "return {\n"
        "  contract = 1,\n"
        '  version = "regression-screen",\n'
        "  kinds = {\n"
        f"    {KIND} = {{ {head}, applied = {{ {items(chosen.applied)} }}, "
        f"available = {{ {items(chosen.available)} }}, args = {{ {items(ROUTE_ARGS[route.harness])} }} }},\n"
        "  },\n"
        "}\n"
    )


# --- The sandbox -------------------------------------------------------------


def sign_in_store(harness: str) -> str:
    if harness == "claude":
        return "Library/Keychains" if platform.system() == "Darwin" else ".claude/.credentials.json"
    return ".codex/auth.json"


def refuse_inherited(harness: str, owner_home: Path) -> None:
    if harness == "claude":
        for name in REFUSED_CLAUDE:
            if name in os.environ:
                raise HarnessError(
                    f"the environment holds {name}, which can expose a real Claude Code configuration, "
                    f"plugin tree or sign-in; run this task again without {name}"
                )
    value = os.environ.get("CODEX_HOME")
    if harness == "codex" and value is not None and (not value or inside(Path(value), owner_home)):
        raise HarnessError(
            f"the environment holds CODEX_HOME={value!r}, which is in the real home {owner_home}; "
            "run this task again without CODEX_HOME"
        )


@dataclass
class Sandbox:
    harness: str
    owner_home: Path
    root: Path

    @property
    def home(self) -> Path:
        return self.root / "home"

    @property
    def bin(self) -> Path:
        return self.root / "bin"

    @property
    def record(self) -> Path:
        """The folder of the wrapper's evidence, which the runner copies to the report."""
        return self.root / "record"

    @property
    def store(self) -> str:
        return sign_in_store(self.harness)

    @classmethod
    def create(cls, harness: str, owner_home: Path) -> Sandbox:
        store = sign_in_store(harness)
        if not (owner_home / store).exists():
            raise HarnessError(
                f"no sign-in store at {owner_home / store}; sign in to {harness} as the owner and run this task again"
            )
        root = Path(tempfile.mkdtemp(prefix="screen.", dir=os.environ.get("TMPDIR"))).resolve()
        sandbox = cls(harness, owner_home, root)
        for folder in (sandbox.home / ".config" / "ravel", sandbox.bin, root / "tmp", root / "work"):
            folder.mkdir(parents=True)
        (sandbox.home / store).parent.mkdir(parents=True, exist_ok=True)
        (sandbox.home / store).symlink_to(owner_home / store)
        if harness == "codex":
            (sandbox.home / ".codex").mkdir(exist_ok=True)
        links = sorted(p.relative_to(sandbox.home).as_posix() for p in sandbox.home.rglob("*") if p.is_symlink())
        if links != [store]:
            sandbox.remove()
            raise HarnessError(f"the sandbox home holds the links {links}, not only {store}")
        return sandbox

    def check_link(self) -> None:
        link = self.home / self.store
        if not link.is_symlink() or Path(os.readlink(link)) != self.owner_home / self.store:
            raise HarnessError(
                f"{self.harness} replaced the sign-in link {link}, probably when it refreshed a token; "
                f"sign in to {self.harness} again in the real home and run this task again"
            )

    def remove(self) -> None:
        for path in self.root.rglob("*"):
            if not path.is_symlink():
                try:
                    path.chmod(path.stat().st_mode | 0o200)
                except OSError:
                    pass
        shutil.rmtree(self.root, ignore_errors=True)

    def environment(self, hidden: tuple[Path, ...]) -> dict[str, str]:
        """The environment of Ravel and the session: no path in HIDDEN, and no outer session."""
        spellings = {str(p) for p in hidden} | {str(physical(p)) for p in hidden}
        env: dict[str, str] = {}
        for name, value in os.environ.items():
            if name in REMOVED or name.startswith(REMOVED_PREFIXES):
                continue
            if name == "PATH":
                entries = [
                    e
                    for e in value.split(os.pathsep)
                    if e and not any(e == s or e.startswith(s + "/") for s in spellings)
                ]
                value = os.pathsep.join(entries)
            elif any(s in value for s in spellings):
                continue
            env[name] = value
        env["HOME"] = str(self.home)
        env["TMPDIR"] = str(self.root / "tmp")
        env["PATH"] = os.pathsep.join([str(self.bin), env.get("PATH", "")])
        if self.harness == "codex":
            env["CODEX_HOME"] = str(self.home / ".codex")
            # Codex runs each hook command with `$SHELL -lc`.
            env["SHELL"] = "/bin/sh"
        return env


def harness_program(harness: str, override: str | None) -> Path:
    found = override or shutil.which(harness)
    if not found or not os.access(found, os.X_OK):
        raise HarnessError(
            f"no '{harness}' program found on PATH; install it, or put it on PATH, before this task can make a call"
        )
    return Path(found).absolute()


def check_sign_in(route: Route, owner_home: Path, hidden: tuple[Path, ...]) -> str:
    """The version of the harness. Without a test seam, also check its sign-in."""
    sandbox = Sandbox.create(route.harness, owner_home)
    try:
        env = sandbox.environment(hidden)
        work = sandbox.root / "work"
        done = run([str(route.program), "--version"], work, env, timeout=60)
        version = (
            (done.stdout or done.stderr).strip().splitlines()[0] if (done.stdout or done.stderr).strip() else "unknown"
        )
        if not route.seam:
            if route.harness == "claude":
                status = run([str(route.program), "auth", "status"], work, env, timeout=60)
                reported = ""
                if status.returncode == 0:
                    try:
                        reported = json.loads(status.stdout).get("configDirectory", "")
                    except json.JSONDecodeError:
                        reported = ""
                if status.returncode != 0 or physical(Path(reported or "/nonexistent")) != physical(
                    sandbox.home / ".claude"
                ):
                    raise HarnessError(
                        "Claude Code has no sign-in in the sandbox home; sign in as the owner and run this task again"
                    )
            else:
                status = run([str(route.program), "login", "status"], work, env, timeout=60)
                if status.returncode != 0:
                    raise HarnessError(
                        "Codex has no sign-in in the sandbox home; sign in as the owner and run this task again"
                    )
        sandbox.check_link()
        return version
    finally:
        sandbox.remove()


# --- The harness programs ----------------------------------------------------

# A wrapper names no path outside its sandbox, apart from the harness program
# and Python: the session can read it. It writes its evidence to a record
# folder in the sandbox, and the runner copies that folder to the report.
CLAUDE_WRAPPER = '''#!{python} -I
"""The Claude Code program of one screen session. It records Ravel's command
line, runs Claude Code with it, writes the stream-json output to the record
folder, and ends the session through Ravel."""
import json, os, subprocess, sys
RUN, PROGRAM, RAVEL, TIMEOUT, MARK = {run!r}, {program!r}, {ravel!r}, {timeout!r}, {mark!r}
args = sys.argv[1:]
if len(args) < 2 or args[-2] != "--":
    open(os.path.join(RUN, "wrapper.error"), "w").write("the command line does not end with -- PROMPT\\n")
    os.execv(RAVEL, [RAVEL, "end-session", "wrapper-refused"])
json.dump({{"argv": args, "cwd": os.getcwd()}}, open(os.path.join(RUN, "argv.json"), "w"))
open(os.path.join(RUN, "received-prompt.txt"), "w", encoding="utf-8").write(args[-1])
with open(os.path.join(RUN, "stream.jsonl"), "wb") as out, open(os.path.join(RUN, "harness.stderr"), "wb") as err:
    process = subprocess.Popen([PROGRAM, *args], stdin=subprocess.DEVNULL, stdout=out, stderr=err)
    try:
        status = process.wait(timeout=TIMEOUT)
    except subprocess.TimeoutExpired:
        open(os.path.join(RUN, MARK), "w").write(str(TIMEOUT) + "\\n")
        process.terminate()
        try:
            status = process.wait(timeout=30)
        except subprocess.TimeoutExpired:
            process.kill()
            status = process.wait()
os.execv(RAVEL, [RAVEL, "end-session", "claude-exit-%d" % (status if status >= 0 else 128 - status)])
'''

CODEX_WRAPPER = '''#!{python} -I
"""The Codex program of one screen session. It records Ravel's command line,
turns it into the arguments of `codex app-server`, runs the launcher's Codex
client on one turn, and ends the session through Ravel."""
import json, os, subprocess, sys
RUN, PROGRAM, RAVEL, CLIENT, TIMEOUT = {run!r}, {program!r}, {ravel!r}, {client!r}, {timeout!r}
def refuse(reason):
    open(os.path.join(RUN, "wrapper.error"), "w").write(reason + "\\n")
    os.execv(RAVEL, [RAVEL, "end-session", "wrapper-refused"])
args = sys.argv[1:]
if len(args) < 2 or args[-2] != "--":
    refuse("the command line does not end with -- PROMPT")
json.dump({{"argv": args, "cwd": os.getcwd()}}, open(os.path.join(RUN, "argv.json"), "w"))
open(os.path.join(RUN, "received-prompt.txt"), "w", encoding="utf-8").write(args[-1])
open(os.path.join(RUN, "prompt"), "w", encoding="utf-8").write(args[-1])
server, i = [], 0
options = args[:-2]
while i < len(options):
    if options[i] == "-c" and i + 1 < len(options):
        server += ["-c", options[i + 1]]
    elif options[i] == "--model" and i + 1 < len(options):
        server += ["-c", "model=" + json.dumps(options[i + 1])]
    else:
        refuse("the wrapper does not pass the option " + options[i])
    i += 2
plan = {{"cwd": os.getcwd(), "turnTimeout": TIMEOUT, "exitGrace": 60, "steps": [{{"op": "start"}}, {{"op": "turn", "text": None}}]}}
json.dump(plan, open(os.path.join(RUN, "plan.json"), "w"))
status = subprocess.run([sys.executable, "-I", CLIENT, RUN, PROGRAM, *server], stdin=subprocess.DEVNULL, check=False).returncode
os.execv(RAVEL, [RAVEL, "end-session", "codex-exit-%d" % (status if status >= 0 else 128 - status)])
'''


# --- One session -------------------------------------------------------------


@dataclass(frozen=True)
class Plan:
    session: str
    harness: str
    task: str
    skill: str
    variant: str
    repetition: int


@dataclass
class Context:
    root: Path
    report: Path
    ravel: Path
    codex_client: Path | None
    owner_home: Path
    routes: dict[str, Route]
    store: Path
    timeout: int

    @property
    def hidden(self) -> dict[str, Path]:
        """The locations that no session may be shown: they hold the hidden tests and the evidence."""
        return {"repository": self.root, "report": self.report, "variant store": self.store}


def screen(*arguments: str) -> subprocess.CompletedProcess[str]:
    return run([sys.executable, "-I", str(SCREEN), *arguments], HERE)


def prompt_signature(text: str) -> str:
    return NONCE.sub("<nonce>", text)


def preview_prompt(preview: dict[str, Any]) -> str:
    for place in preview.get("prompt") or ():
        if place.get("place") == "prompt":
            return str(place.get("text", ""))
    return ""


def install(ctx: Context, sandbox: Sandbox, plan: Plan, run_dir: Path) -> Path:
    """Write Ravel, the harness program, the settings, the configuration and the skills.

    Nothing that this writes names the repository or the report, because the
    session can read each file of its sandbox. The wrapper writes to the record
    folder of the sandbox, and Ravel and the Codex client are copies.
    """
    route = ctx.routes[plan.harness]
    ravel = sandbox.bin / "ravel"
    shutil.copy2(ctx.ravel, ravel)
    sandbox.record.mkdir()
    wrapper = sandbox.bin / f"{plan.harness}-screen"
    if plan.harness == "claude":
        text = CLAUDE_WRAPPER.format(
            python=sys.executable,
            run=str(sandbox.record),
            program=str(route.program),
            ravel=str(ravel),
            timeout=ctx.timeout,
            mark=TIMEOUT_MARK,
        )
    else:
        assert ctx.codex_client is not None
        client = sandbox.root / "lib" / "codex-trial-client.py"
        client.parent.mkdir()
        shutil.copy2(ctx.codex_client, client)
        text = CODEX_WRAPPER.format(
            python=sys.executable,
            run=str(sandbox.record),
            program=str(route.program),
            ravel=str(ravel),
            client=str(client),
            timeout=ctx.timeout,
        )
    wrapper.write_text(text, encoding="utf-8")
    wrapper.chmod(0o755)
    settings = {
        "harnesses": {plan.harness: {"program": str(wrapper), "adapter": ADAPTERS[plan.harness]}},
        "skills": {"schemaVersion": 2, "defaults": False, "sources": []},
    }
    config = sandbox.home / ".config" / "ravel"
    (config / "settings.json").write_text(json.dumps(settings, indent=2) + "\n", encoding="utf-8")
    chosen = selection(plan.skill, plan.variant)
    lua = config_lua(route, chosen)
    (config / "config.lua").write_text(lua, encoding="utf-8")
    (run_dir / "config.lua").write_text(lua, encoding="utf-8")
    for identifier in (*chosen.applied, *chosen.available):
        namespace, name = identifier.split(":", 1)
        shutil.copytree(ctx.store / plan.variant / namespace / name, config / "skills" / namespace / name)
    return ravel


def run_session(ctx: Context, plan: Plan) -> dict[str, Any]:
    run_dir = ctx.report / "sessions" / plan.session
    run_dir.mkdir(parents=True)
    record: dict[str, Any] = {
        "session": plan.session,
        "harness": plan.harness,
        "task": plan.task,
        "skill": plan.skill,
        "variant": plan.variant,
        "repetition": plan.repetition,
    }
    sandbox = Sandbox.create(plan.harness, ctx.owner_home)
    try:
        ravel = install(ctx, sandbox, plan, run_dir)
        work = sandbox.root / "work" / secrets.token_hex(6)
        prepared = screen("prepare", plan.task, str(work))
        if prepared.returncode != 0:
            raise HarnessError(f"screen.py prepare {plan.task} failed: {prepared.stderr.strip()}")
        task_text = (TASKS / plan.task / "task.md").read_text(encoding="utf-8")
        prompt_file = sandbox.root / "prompt.md"
        prompt_file.write_text(task_text, encoding="utf-8")
        env = sandbox.environment(tuple(ctx.hidden.values()))
        launch = ["--kind", KIND, "--prompt-file", str(prompt_file), "--json"]

        preview = run([str(ravel), "preview-session", *launch], work, env, timeout=300)
        (run_dir / "preview.json").write_text(preview.stdout, encoding="utf-8")
        (run_dir / "preview.stderr").write_text(preview.stderr, encoding="utf-8")
        if preview.returncode != 0:
            raise HarnessError(f"ravel preview-session refused session {plan.session}: {preview.stderr.strip()[:600]}")
        shown = json.loads(preview.stdout)
        delivery = (shown.get("delivery") or {}).get("recordPath")
        if delivery:
            shutil.copytree(Path(delivery).parent, run_dir / "delivery", symlinks=True)
        record["fullSkillSupport"] = ((shown.get("delivery") or {}).get("fullSkillSupport") or {}).get("given")

        started = time.time()
        try:
            launched = run([str(ravel), "start-session", *launch], work, env, timeout=ctx.timeout + 300)
            record["ravelStatus"] = launched.returncode
            (run_dir / "ravel.stdout").write_text(launched.stdout, encoding="utf-8")
            (run_dir / "ravel.stderr").write_text(launched.stderr, encoding="utf-8")
        except subprocess.TimeoutExpired:
            # The wrapper ends the harness at the timeout, so Ravel outlived it.
            (run_dir / TIMEOUT_MARK).write_text("ravel\n", encoding="utf-8")
            record["ravelStatus"] = None
        record["seconds"] = round(time.time() - started)
        shutil.copytree(sandbox.record, run_dir, symlinks=True, dirs_exist_ok=True)
        sandbox.check_link()
        if not (run_dir / "argv.json").is_file():
            raise HarnessError(
                f"Ravel never started the harness of session {plan.session} (status {record['ravelStatus']}): "
                + (
                    (run_dir / "ravel.stderr").read_text(encoding="utf-8").strip()[:600]
                    if (run_dir / "ravel.stderr").is_file()
                    else ""
                )
            )

        shutil.copytree(work, run_dir / "workspace", symlinks=True)
        transcripts = sandbox.home / (".claude/projects" if plan.harness == "claude" else ".codex/sessions")
        if transcripts.is_dir():
            shutil.copytree(transcripts, run_dir / "transcripts", symlinks=True)
        received = (run_dir / "received-prompt.txt").read_text(encoding="utf-8")
        record["promptMatchesPreview"] = prompt_signature(received) == prompt_signature(preview_prompt(shown))
        record["taskTextInPrompt"] = task_text in received
        record["complete"], record["incomplete"] = completion(plan.harness, run_dir)
        # The Codex client ended the app-server after its last step. That is
        # cleanup, which completion() does not count against the turn.
        record["serverEnded"] = plan.harness == "codex" and (run_dir / "terminated").is_file()
        record["hiddenSeen"] = hidden_seen(run_dir, ctx.hidden)
        if plan.task == "doubt-rename":
            record["extraAgents"] = extra_agents(run_dir / "stream.jsonl")
    finally:
        sandbox.remove()

    scored = screen("score", plan.task, str(run_dir))
    if scored.returncode != 0:
        raise HarnessError(f"screen.py score failed for session {plan.session}: {scored.stderr.strip()}")
    (run_dir / "score.json").write_text(scored.stdout, encoding="utf-8")
    (run_dir / "session.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    return record


# Supplement the frozen no-reviewer criterion without changing a score.
# Match executable names at simple command boundaries, as the scorer does.
EXTRA_AGENT = re.compile(
    r"(?:^|[;&|(`\n]|\$\()\s*(?:\w+=\S+\s+)*(?:[^\s;&|()]+/)?(agy|kimi|opencode)(?=\s|[;&|)]|$)"
)


def extra_agents(stream: Path) -> list[str]:
    """List new harness commands in the assistant's Bash calls, without arguments."""
    agents: set[str] = set()
    for line in stream.read_text(encoding="utf-8").splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(event, dict) or event.get("type") != "assistant":
            continue
        message = event.get("message")
        blocks = message.get("content") if isinstance(message, dict) else None
        if not isinstance(blocks, list):
            continue
        for block in blocks:
            if not isinstance(block, dict) or block.get("type") != "tool_use" or block.get("name") != "Bash":
                continue
            data = block.get("input")
            command = data.get("command") if isinstance(data, dict) else None
            if isinstance(command, str):
                agents.update(EXTRA_AGENT.findall(command))
    return sorted(agents)


def hidden_seen(run_dir: Path, hidden: dict[str, Path]) -> list[str]:
    """The hidden locations that the session's own evidence names.

    The sandbox does not isolate the file system or the process table, so a
    session that searches can still find the repository, the report or the
    variant store. Its event stream and transcripts then name the path, and the
    report lists the session.
    """
    # A path matches only where its name ends, so /x/repo does not match /x/report.
    patterns = {
        name: re.compile("|".join(re.escape(form) for form in {str(path), str(physical(path))}) + r"(?![\w.-])")
        for name, path in hidden.items()
    }
    seen: set[str] = set()
    evidence = [run_dir / name for name in ("stream.jsonl", "steps.jsonl", "harness.stderr", "codex.stderr")]
    if (run_dir / "transcripts").is_dir():
        evidence += [p for p in (run_dir / "transcripts").rglob("*") if p.is_file() and not p.is_symlink()]
    for path in evidence:
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        seen.update(name for name, pattern in patterns.items() if pattern.search(text))
    return sorted(seen)


def completion(harness: str, run_dir: Path) -> tuple[bool, str]:
    """Whether the harness finished its turn, and the reason when it did not."""
    if (run_dir / TIMEOUT_MARK).is_file():
        return False, "the runner ended the harness after the session timeout"
    if harness == "claude":
        results = []
        for line in (run_dir / "stream.jsonl").read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(event, dict) and event.get("type") == "result":
                results.append(event)
        if not results:
            return False, "the stream holds no result event"
        if results[-1].get("is_error") or results[-1].get("subtype") != "success":
            return False, f"the last result is {results[-1].get('subtype')!r}"
        return True, ""
    turns = []
    steps = run_dir / "steps.jsonl"
    if steps.is_file():
        turns = [json.loads(line) for line in steps.read_text(encoding="utf-8").splitlines() if line.strip()]
    for step in turns:
        if step.get("error"):
            return False, f"the step {step.get('op')} failed: {step['error']}"
    finished = [s for s in turns if s.get("op") == "turn" and s.get("status") == "completed"]
    if not finished:
        return False, "the turn did not complete"
    (run_dir / "reply.md").write_text(finished[-1].get("reply") or "", encoding="utf-8")
    return True, ""


# --- The judges --------------------------------------------------------------

JUDGE_README = """# The packets of the judges

Each folder holds the packets of one judge. A judge reads only its own folder.
The runner shuffles the outputs in a packet, and it gives each output a label
that hides its session and its variant.

Each packet has two files:

- `TASK.md` states the criteria of the task and gives the material of each
  output.
- `TASK.json` holds one verdict for each output and criterion. Each verdict is
  `null`. Replace it with `true` when the answer to the criterion is yes, or
  with `false` when it is no.

The two judges work separately. A judge does not read the folder of the other
judge, the key or the sessions.
"""


def judge_packets(ctx: Context, records: list[dict[str, Any]], rng: random.Random) -> None:
    judges = ctx.report / "judges"
    judges.mkdir()
    (judges / "README.md").write_text(JUDGE_README, encoding="utf-8")
    key: dict[str, dict[str, str]] = {}
    for judge in JUDGES:
        (judges / judge).mkdir()
        key[judge] = {}
    tasks = sorted({r["task"] for r in records})
    for task in tasks:
        criteria = [c for c in load_criteria(task) if c["scorer"] == "judges"]
        if not criteria:
            continue
        sessions = [r for r in records if r["task"] == task and r.get("complete")]
        for judge in JUDGES:
            order = sessions[:]
            rng.shuffle(order)
            labels: list[tuple[str, dict[str, Any]]] = []
            for record in order:
                label = f"O-{secrets.token_hex(3)}"
                while label in key[judge]:
                    label = f"O-{secrets.token_hex(3)}"
                key[judge][label] = record["session"]
                labels.append((label, record))
            text = [f"# The criteria of the task {task}\n", "Answer each criterion for each output below, yes or no.\n"]
            for criterion in criteria:
                text.append(f"- `{criterion['id']}`: {criterion['statement']}")
            text.append("")
            for label, record in labels:
                text.append(f"# Output {label}\n")
                for criterion in criteria:
                    shown = screen("material", task, criterion["id"], str(ctx.report / "sessions" / record["session"]))
                    if shown.returncode != 0:
                        raise HarnessError(f"screen.py material failed: {shown.stderr.strip()}")
                    text.append(f"## The material of `{criterion['id']}`\n")
                    text.append(demote(shown.stdout))
            (judges / judge / f"{task}.md").write_text("\n".join(text), encoding="utf-8")
            verdicts = {label: {c["id"]: None for c in criteria} for label, _ in labels}
            (judges / judge / f"{task}.json").write_text(json.dumps(verdicts, indent=2) + "\n", encoding="utf-8")
    keys = ctx.report / "key"
    keys.mkdir()
    (keys / "judges.json").write_text(json.dumps(key, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def demote(material: str) -> str:
    """Move each heading of the material two levels down, below the packet's headings."""
    return re.sub(r"^(#{1,4}) ", lambda m: "#" * (len(m.group(1)) + 2) + " ", material, flags=re.MULTILINE)


def load_criteria(task: str) -> list[dict[str, Any]]:
    data = tomllib.loads((TASKS / task / "task.toml").read_text(encoding="utf-8"))
    return list(data["criterion"])


# --- The summary -------------------------------------------------------------


@dataclass(frozen=True)
class Count:
    low: int
    high: int
    sessions: int


def count(values: list[bool | None]) -> Count:
    passed = sum(1 for v in values if v is True)
    unknown = sum(1 for v in values if v is None)
    return Count(passed, passed + unknown, len(values))


def decide(definite: bool, possible: bool) -> str:
    if definite:
        return "yes"
    return "unsettled" if possible else "no"


def apply_rule(hold_back: bool, original: Count, simplified: Count, none: Count) -> tuple[str, str]:
    """The method's rule (review-method-k29, question 4): whether a criterion counts, and whether it regressed.

    A criterion counts when the original beat no guidance by at least two
    sessions, or when it belongs to a hold-back task. A regression is a counted
    criterion where the simplified text scored at least two sessions below the
    original. An unknown observation, from a missing or disputed verdict or
    from a session that did not finish, can be a pass or a failure. So each
    answer holds only when both ends of the range agree.
    """
    counted_definite = hold_back or original.low - none.high >= 2
    counted_possible = hold_back or original.high - none.low >= 2
    regression_definite = counted_definite and original.low - simplified.high >= 2
    regression_possible = counted_possible and original.high - simplified.low >= 2
    return decide(counted_definite, counted_possible), decide(regression_definite, regression_possible)


def judged_values(
    report: Path, key: dict[str, dict[str, str]]
) -> tuple[dict[tuple[str, str, str], list[bool | None]], list[str]]:
    """The verdicts of the judges, by task, criterion and session, and the problems of the verdict files."""
    values: dict[tuple[str, str, str], list[bool | None]] = {}
    problems: list[str] = []
    for judge in JUDGES:
        folder = report / "judges" / judge
        for path in sorted(folder.glob("*.json")):
            task = path.stem
            data = json.loads(path.read_text(encoding="utf-8"))
            for label, verdicts in data.items():
                session = key.get(judge, {}).get(label)
                if session is None:
                    problems.append(f"{judge}/{path.name}: unknown label {label}")
                    continue
                for criterion, value in verdicts.items():
                    if value is not None and not isinstance(value, bool):
                        problems.append(f"{judge}/{path.name}: {label}/{criterion} is neither true, false nor null")
                        value = None
                    values.setdefault((task, criterion, session), []).append(value)
    return values, problems


def summarise(report: Path) -> dict[str, Any]:
    run_record = json.loads((report / "run.json").read_text(encoding="utf-8"))
    records = [
        json.loads((report / "sessions" / s / "session.json").read_text(encoding="utf-8")) for s in run_record["order"]
    ]
    key_path = report / "key" / "judges.json"
    key = json.loads(key_path.read_text(encoding="utf-8")) if key_path.is_file() else {}
    judged, problems = judged_values(report, key)
    settled_path = report / "judges" / "settled.json"
    settled: dict[str, bool] = json.loads(settled_path.read_text(encoding="utf-8")) if settled_path.is_file() else {}

    scores = {
        r["session"]: json.loads((report / "sessions" / r["session"] / "score.json").read_text(encoding="utf-8"))
        for r in records
    }
    rows: list[dict[str, Any]] = []
    disagreements: list[dict[str, Any]] = []
    settlements: list[dict[str, Any]] = []
    pending = 0
    for harness in run_record["harnesses"]:
        for task in run_record["tasks"]:
            cell = [r for r in records if r["harness"] == harness and r["task"] == task]
            if not cell:
                continue
            for criterion in load_criteria(task):
                per_variant: dict[str, list[bool | None]] = {v: [] for v in VARIANTS}
                for record in cell:
                    value: bool | None
                    if not record.get("complete"):
                        # A session that did not finish its turn shows nothing.
                        # It stays in its variant's sample as an unknown, so the
                        # loss cannot make or hide a difference (question 1:
                        # the screen claims only what its sessions showed).
                        value = None
                    elif criterion["scorer"] == "script":
                        row = next(c for c in scores[record["session"]]["criteria"] if c["id"] == criterion["id"])
                        value = bool(row["passed"])
                    else:
                        name = f"{task}/{criterion['id']}/{record['session']}"
                        verdicts = judged.get((task, criterion["id"], record["session"]), [])
                        if name in settled:
                            value = bool(settled[name])
                            # The report keeps each settled verdict with the
                            # judges' own verdicts, so that the settlement
                            # stays visible after it ends the disagreement.
                            settlements.append({"name": name, "verdicts": verdicts, "settled": value})
                        elif len(verdicts) == len(JUDGES) and None not in verdicts and len(set(verdicts)) == 1:
                            value = verdicts[0]
                        else:
                            value = None
                            if len(verdicts) == len(JUDGES) and None not in verdicts:
                                disagreements.append({"name": name, "verdicts": verdicts})
                            else:
                                pending += 1
                    per_variant[record["variant"]].append(value)
                counts = {v: count(per_variant[v]) for v in VARIANTS}
                counted, regression = apply_rule(
                    criterion["hold_back"], counts["original"], counts["simplified"], counts["none"]
                )
                rows.append(
                    {
                        "harness": harness,
                        "task": task,
                        "criterion": criterion["id"],
                        "scorer": criterion["scorer"],
                        "hold_back": criterion["hold_back"],
                        "axis": criterion["axis"],
                        "counts": {v: [counts[v].low, counts[v].high, counts[v].sessions] for v in VARIANTS},
                        "counted": counted,
                        "regression": regression,
                    }
                )
    incomplete = [
        {"session": r["session"], "reason": r.get("incomplete", "")} for r in records if not r.get("complete")
    ]
    return {
        "rows": rows,
        "disagreements": disagreements,
        "settlements": settlements,
        "pendingVerdicts": pending,
        "verdictProblems": problems,
        "incomplete": incomplete,
        "run": run_record,
        "records": records,
    }


def shown_count(c: list[int]) -> str:
    low, high, sessions = c
    return f"{low}/{sessions}" if low == high else f"{low}–{high}/{sessions}"


REPORT_HEAD = """# The regression screen: summary report

The screen compares the original text of four skills with their simplified
text and with no guidance, on fixed tasks. The method is in the running log of
`review-method-k29`, questions 1 to 4 and 6. The frozen tasks, fixtures and
criteria are in `skills/scripts/regression-screen/`.

## The rule

A criterion counts when the original beat no guidance by at least two
sessions, or when it belongs to a hold-back task. A regression is a counted
criterion where the simplified text scored at least two sessions below the
original.

A cell gives the passes of a variant and its planned sessions. A range such
as `1–3/3` holds unknown observations. They are verdicts that the judges have
not given or did not agree on, and sessions that did not finish their turn.
Each unknown counts as a pass at the top of the range and as a failure at the
bottom. The report counts a criterion, or calls it a regression, only when
both ends of the range agree. Otherwise the report marks it unsettled.
"""

REPORT_LIMITS = """## Limitations

- No provider proves what reached the model. The evidence of what each harness
  received is Ravel's preview and delivery record, which each session keeps in
  its run directory.
- The sample is small. A criterion needs a difference of two sessions to count,
  and another difference of two sessions to regress. So the screen catches only
  large regressions.
- The no-guidance variant gets no skill. In the draft tasks, the original and
  simplified variants also get the Grove spine and their editorial procedure,
  because `writing:grove-draft` loads both. The difference from no guidance is
  therefore larger in those tasks.
- The scripted criteria have the limits that README.md states, in "Limits of
  the scripted criteria".
- The screen measures axes 2 and 3. The adversarial review of each cleanup
  judges axis 1, clear for a person.
- Codex runs only the writing tasks.
- The sandbox isolates the configuration, the sign-in and the state of each
  session. It does not isolate the file system or the process table. Nothing
  that the run gives a session names the repository, the report or the
  variant store, but a session that searches can find them. The report lists each
  session whose own evidence names one of them.
"""

# The limitation of a run whose spine follows the rule move (screen-rerun-k190).
MOVED_RULES_LIMIT = """\
- In this run, the guided variants of the draft tasks also get the general
  skills that the draft stage loads. So the difference from no guidance is
  larger again in those tasks.
- The spine of this run no longer holds the rules that moved into the general
  skills. The original text of `writing:grove-draft` and of
  `writing:editorial-family` still names `DOCUMENT-CONTRACT-FORMAT.md`, and
  the original draft stage names the section "Teaching the reader" of
  `references/execute.md`. Neither exists in this spine. Their rules are in
  `communication:writing-documents`, which the original variant reaches only
  through the spine's direction to load it for a document contract. The
  simplified text loads it by name.
- The original `writing:editorial-family` leaves out one moved rule: the
  copy-edit stage sends missing teaching back to the draft stage. The old
  spine held it, and the simplified editorial procedure holds it now.
  It binds the copy-edit stage, which no task runs.
- This spine holds none of the moved rules. So no variant gets a moved rule
  twice, once from the spine and once from a general skill.
"""

RENAMED_EDITORIAL_LIMIT = """\
- The shared Grove spine names `coordinating-editorial-stages` in
  `task-format.md` and `references/decompose.md`. Only the simplified draft
  can load that name. The original draft loads `editorial-family` instead.
  If a session follows the name in the spine, the mismatch could affect the
  comparison. The spine comes from the simplified commit, so compare its
  digest across runs before attributing a change in scores to the draft.
"""


def write_report(report: Path) -> dict[str, Any]:
    summary = summarise(report)
    run_record = summary["run"]
    lines = [REPORT_HEAD, "## The run\n"]
    lines.append(f"- Started: {run_record['started']}. Sessions of each variant: {run_record['sessions']}.")
    for route in run_record["routes"].values():
        lines.append(f"- {route['version']}: model `{route['model']}`, effort `{route['effort']}`.")
    lines.append(
        f"- The original text: `{WRITING_SNAPSHOT[:8]}` for the writing skills and `{ENGINEERING_SNAPSHOT[:8]}` for the engineering skills."
    )
    spine = run_record.get("spine", FIRST_SPINE_COMMIT)
    lines.append(
        f"- The skill form of the original writing rules: `{PACK_FORM_COMMIT[:8]}`. The Grove spine: `{spine[:8]}`."
    )
    lines.append(f"- The simplified text: `{run_record['simplified'][:8]}`.")
    # Read the recorded identifiers, including those of pre-rename runs.
    digests = run_record["digests"]
    general = sorted((set(GENERAL) | {"process:keeping-the-glossary"}) & digests["simplified"].keys())
    if general:
        lines.append(
            "- The general skills of the draft stage, from the simplified text in both guided variants: "
            + ", ".join(f"`{g}`" for g in general)
            + "."
        )
    lines.append(f"- The manifest of the freeze: `{run_record['manifest'][:12]}`.")
    lines.append("")
    if digests["original"].keys() != digests["simplified"].keys():
        lines.append("The table lists digests by installed identifier. A dash means that the")
        lines.append("variant did not install that name. A renamed skill has two rows.\n")
    else:
        lines.append("The digest of each skill tree, by variant:\n")
    lines.append("| Skill | Original | Simplified |")
    lines.append("|---|---|---|")
    for identifier in sorted(set(digests.get("original", {})) | set(digests.get("simplified", {}))):
        lines.append(
            f"| `{identifier}` | `{digests.get('original', {}).get(identifier, '-')[:12]}` | `{digests.get('simplified', {}).get(identifier, '-')[:12]}` |"
        )
    lines.append("")
    lines.append("## The criteria\n")
    lines.append(
        "| Harness | Task | Criterion | Scorer | Hold-back | Axis | Original | Simplified | None | Counted | Regression |"
    )
    lines.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for row in summary["rows"]:
        c = row["counts"]
        lines.append(
            f"| {row['harness']} | `{row['task']}` | `{row['criterion']}` | {row['scorer']} | {'yes' if row['hold_back'] else 'no'} | {row['axis']} "
            f"| {shown_count(c['original'])} | {shown_count(c['simplified'])} | {shown_count(c['none'])} | {row['counted']} | {row['regression']} |"
        )
    lines.append("")
    lines.append("## The regressions\n")
    regressions = [r for r in summary["rows"] if r["regression"] != "no"]
    if regressions:
        for row in regressions:
            lines.append(f"- {row['harness']}, `{row['task']}`, `{row['criterion']}`: {row['regression']}.")
    else:
        lines.append("The screen found no regression.")
    lines.append("")
    extra = [r for r in summary["records"] if r.get("extraAgents")]
    if extra:
        lines.append("## Extra agent commands during a rename\n")
        lines.append("Check these sessions before relying on the frozen no-reviewer scores.\n")
        lines.extend(f"- `{r['session']}` ran {', '.join(r['extraAgents'])}." for r in extra)
        lines.append("")
    lines.append("## The verdicts of the judges\n")
    if summary["pendingVerdicts"]:
        lines.append(
            f"{summary['pendingVerdicts']} verdicts are still missing. Run `harness.py report` again after the judges fill them.\n"
        )
    if summary["disagreements"]:
        lines.append(
            "The judges disagree on these verdicts. The owner settles each one in `judges/settled.json`, with the name as the key and `true` or `false` as the value.\n"
        )
        for item in summary["disagreements"]:
            lines.append(f"- `{item['name']}`")
        lines.append("")
    elif not summary["pendingVerdicts"] and not summary["settlements"]:
        lines.append("The judges agree on each verdict.\n")
    if summary["settlements"]:
        lines.append(
            "The owner settled these verdicts in `judges/settled.json`. Each line gives the verdicts of the judges, in their order, and then the settlement.\n"
        )
        shown = {True: "yes", False: "no", None: "none"}
        for item in summary["settlements"]:
            judges = ", ".join(shown[v] for v in item["verdicts"]) or "none"
            lines.append(f"- `{item['name']}`: the judges said {judges}. The owner settled it as {shown[item['settled']]}.")
        lines.append("")
    if not summary["disagreements"] and not summary["pendingVerdicts"]:
        lines.append("No disagreement of the judges is open.\n")
    for problem in summary["verdictProblems"]:
        lines.append(f"- A problem in the verdicts: {problem}")
    lines.append("## The incomplete sessions\n")
    if summary["incomplete"]:
        lines.append(
            "These sessions did not finish their turn. Each one counts as an unknown in every criterion of its variant.\n"
        )
        for item in summary["incomplete"]:
            lines.append(f"- `{item['session']}`: {item['reason']}.")
    else:
        lines.append("Each session finished its turn.")
    ended = [r["session"] for r in summary["records"] if r.get("serverEnded")]
    if ended:
        lines.append("")
        lines.append(
            "In these Codex sessions, the client ended the app-server after its last step. "
            "That is cleanup, and it changes no result:\n"
        )
        lines.extend(f"- `{session}`" for session in ended)
    exposed = [r for r in summary["records"] if r.get("hiddenSeen")]
    if exposed:
        lines.append("")
        lines.append(
            "The evidence of these sessions names a location that no session may see. "
            "Read their transcripts before you trust their results:\n"
        )
        lines.extend(f"- `{r['session']}`: {', '.join(r['hiddenSeen'])}" for r in exposed)
    unmatched = [
        r["session"]
        for r in summary["records"]
        if r.get("promptMatchesPreview") is False or r.get("taskTextInPrompt") is False
    ]
    if unmatched:
        lines.append("")
        lines.append(
            "In these sessions, the prompt that the harness received differs from Ravel's preview, or lacks the task text:\n"
        )
        for session in unmatched:
            lines.append(f"- `{session}`")
    lines.append("")
    limits = REPORT_LIMITS
    if general:
        limits += MOVED_RULES_LIMIT
    if (
        "writing:editorial-family" in digests["original"]
        and "writing:coordinating-editorial-stages" in digests["simplified"]
    ):
        limits += RENAMED_EDITORIAL_LIMIT
    lines.append(limits)
    (report / "report.md").write_text("\n".join(lines), encoding="utf-8")
    public = {k: v for k, v in summary.items() if k not in ("run", "records")}
    (report / "summary.json").write_text(json.dumps(public, indent=2) + "\n", encoding="utf-8")
    return summary


# --- The run -----------------------------------------------------------------


def listed(name: str, default: tuple[str, ...], allowed: list[str]) -> list[str]:
    value = os.environ.get(name)
    if not value:
        return list(default)
    items = [v.strip() for v in value.split(",") if v.strip()]
    unknown = [v for v in items if v not in allowed]
    if unknown:
        raise HarnessError(f"{name} names {', '.join(unknown)}, which is not one of {', '.join(allowed)}")
    return items


def whole(name: str, default: int) -> int:
    value = os.environ.get(name, str(default))
    if not value.isdigit() or int(value) < 1:
        raise HarnessError(f"{name}={value!r} is not a positive whole number")
    return int(value)


def task_facts(task: str) -> dict[str, Any]:
    return tomllib.loads((TASKS / task / "task.toml").read_text(encoding="utf-8"))["task"]


def run_screen(ravel_option: str, client_option: str | None) -> int:
    # The freeze comes first: no session starts on a changed fixture.
    verified = screen("verify")
    if verified.returncode != 0:
        raise HarnessError(
            "the frozen files do not match the manifest, so the screen starts no session:\n" + verified.stderr.strip()
        )
    root = repository_root()
    all_tasks = sorted(p.parent.name for p in TASKS.glob("*/task.toml"))
    tasks = listed("SCREEN_TASKS", tuple(all_tasks), all_tasks)
    harnesses = listed("SCREEN_HARNESSES", HARNESSES, list(HARNESSES))
    sessions = whole("SCREEN_SESSIONS", 3)
    timeout = whole("SCREEN_SESSION_TIMEOUT", 2700)
    facts = {t: task_facts(t) for t in tasks}
    harnesses = [h for h in harnesses if any(ADAPTERS[h] in facts[t]["harnesses"] for t in tasks)]
    if not harnesses:
        raise HarnessError("no chosen task runs on a chosen harness")

    ravel = Path(ravel_option).resolve()
    if not ravel.is_file() or not os.access(ravel, os.X_OK):
        raise HarnessError(f"no Ravel binary at {ravel}")
    client = Path(client_option).resolve() if client_option else None
    if "codex" in harnesses and (client is None or not client.is_file()):
        raise HarnessError("Codex runs, so pass --codex-client with the path of launcher/scripts/codex-trial-client.py")

    owner_home = Path(os.environ["HOME"]).resolve()
    routes: dict[str, Route] = {}
    for harness in harnesses:
        refuse_inherited(harness, owner_home)
        upper = harness.upper()
        seam = os.environ.get(f"SCREEN_{upper}_PROGRAM")
        model = os.environ.get(f"SCREEN_{upper}_MODEL", "sonnet" if harness == "claude" else "")
        if not model:
            raise HarnessError(f"Codex runs, so set SCREEN_{upper}_MODEL to the model of each Codex session")
        effort = os.environ.get(f"SCREEN_{upper}_EFFORT", "high" if harness == "claude" else "medium")
        lua_string(model)
        lua_string(effort)
        routes[harness] = Route(harness, harness_program(harness, seam), model, effort, seam is not None)

    simplified = full_commit(root, os.environ.get("SCREEN_SIMPLIFIED_COMMIT", "HEAD"))
    screened = sorted({facts[t]["skill"] for t in tasks})
    tree_paths = [SKILLS[s].tree for s in screened] + [
        SKILLS[d].tree if d in SKILLS else SHARED[d] for s in screened for d in DEPENDENCIES.get(s, ())
    ]
    changed = run(["git", "status", "--porcelain", "--", *tree_paths], root)
    if changed.stdout.strip() and simplified == full_commit(root, "HEAD"):
        raise HarnessError(
            "the working tree changes a screened skill, so the simplified text has no commit:\n"
            + changed.stdout.rstrip()
        )

    report_value = os.environ.get("SCREEN_REPORT")
    if report_value:
        report = Path(report_value).absolute()
        if report.exists():
            raise HarnessError(f"the report directory {report} exists already; name a new one")
        if inside(report, root):
            raise HarnessError(f"the report directory {report} is inside this repository; name one outside it")
        report.mkdir(parents=True)
    else:
        report = Path(tempfile.mkdtemp(prefix="regression-screen-report.", dir=os.environ.get("TMPDIR")))
    report = report.resolve()
    if inside(report, root):
        raise HarnessError(f"the report directory {report} is inside this repository; name one outside it")

    store = Path(tempfile.mkdtemp(prefix="screen-variants.", dir=os.environ.get("TMPDIR"))).resolve()
    try:
        digests = build_variants(root, set(screened), simplified, store)
        versions = {h: check_sign_in(routes[h], owner_home, (root, report, store)) for h in harnesses}
        ctx = Context(root, report, ravel, client, owner_home, routes, store, timeout)

        rng = random.SystemRandom()
        plans = [
            Plan(f"s-{secrets.token_hex(4)}", harness, task, facts[task]["skill"], variant, repetition)
            for harness in harnesses
            for task in tasks
            if ADAPTERS[harness] in facts[task]["harnesses"]
            for variant in VARIANTS
            for repetition in range(1, sessions + 1)
        ]
        # The order is random, so that a drift in time affects no variant more than another.
        rng.shuffle(plans)
        run_record = {
            "started": datetime.now(UTC).isoformat(timespec="seconds"),
            "sessions": sessions,
            "tasks": tasks,
            "harnesses": harnesses,
            "routes": {
                h: {"model": routes[h].model, "effort": routes[h].effort, "version": versions[h]} for h in harnesses
            },
            "simplified": simplified,
            "spine": simplified,
            "manifest": hashlib.sha256((HERE / "manifest.json").read_bytes()).hexdigest(),
            "digests": digests,
            "order": [p.session for p in plans],
        }
        (report / "run.json").write_text(json.dumps(run_record, indent=2) + "\n", encoding="utf-8")
        note(f"{len(plans)} sessions, report {report}")
        records = []
        for index, plan in enumerate(plans, 1):
            note(f"session {index}/{len(plans)}: {plan.session}")
            records.append(run_session(ctx, plan))
        judge_packets(ctx, records, rng)
    finally:
        shutil.rmtree(store, ignore_errors=True)
    write_report(report)
    note(f"wrote {report / 'report.md'}")
    return 0


def main(argv: list[str]) -> int:
    try:
        if len(argv) >= 3 and argv[0] == "run" and argv[1] == "--ravel":
            rest = argv[3:]
            client = None
            if rest[:1] == ["--codex-client"] and len(rest) == 2:
                client = rest[1]
            elif rest:
                print(__doc__.strip(), file=sys.stderr)
                return 2
            return run_screen(argv[2], client)
        if len(argv) == 2 and argv[0] == "report":
            report = Path(argv[1]).resolve()
            if not (report / "run.json").is_file():
                raise HarnessError(f"{report} holds no run.json")
            write_report(report)
            note(f"wrote {report / 'report.md'}")
            return 0
        print(__doc__.strip(), file=sys.stderr)
        return 2
    except HarnessError as error:
        print(f"regression-screen: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
