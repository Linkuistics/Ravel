"""Exercise the product sources in a disposable keg, with no project or user settings."""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

LAUNCHER = Path(__file__).resolve().parents[2] / "launcher"
SOURCES = {"communication", "design", "engineering", "looper", "process", "requirements", "research"}


def check_snapshot(root: Path) -> None:
    """A changed checkout must neither supply nor validate the bytes of an older revision."""
    subprocess.run(["jj", "git", "init", "--colocate", str(root)], check=True)
    tool = root / "launcher/scripts/release-payload.py"
    tool.parent.mkdir(parents=True)
    shutil.copyfile(LAUNCHER / "scripts/release-payload.py", tool)
    for name in SOURCES:
        folder = root / "skills" / name / "plugins" / name / "craft/test"
        folder.mkdir(parents=True)
        (folder / "SKILL.md").write_text(name)
    policy = root / "looper/assets/ravel-policy"
    policy.mkdir(parents=True)
    (policy / "README.md").write_text("policy")
    design = root / "skills/design/plugins/design/craft/test"
    resource = design / "file with spaces"
    resource.write_bytes(b"before\0\n")
    (design / "link").symlink_to(resource.name)
    snapshot = ["jj", "log", "--no-pager", "--no-graph", "-r", "@", "-T", "commit_id"]
    revision = subprocess.check_output(snapshot, cwd=root, text=True).strip()
    resource.write_bytes(b"after")
    (design / "untracked").touch()
    target = root.parent / "snapshot"
    command = [sys.executable, "-I", str(tool)]
    subprocess.run([*command, "stage", revision, target], check=True)
    copied = target / "libexec/skill-sources/design/craft/test"
    if (
        os.readlink(copied / "link") != resource.name
        or (copied / "link").read_bytes() != b"before\0\n"
        or (copied / "untracked").exists()
    ):
        sys.exit("staging changed the link or read the live checkout")
    other = subprocess.check_output(snapshot, cwd=root, text=True).strip()
    result = subprocess.run(
        [*command, "verify", other, target], capture_output=True, text=True, check=False
    )
    if result.returncode != 1 or resource.name not in result.stderr:
        sys.exit(f"verification failed to distinguish revisions: {result.stderr}")
    outside = root.parent / "outside"
    outside.mkdir()
    redirected = root.parent / "redirected"
    redirected.mkdir()
    (redirected / "libexec").symlink_to(outside)
    result = subprocess.run(
        [*command, "stage", revision, redirected], capture_output=True, text=True, check=False
    )
    if result.returncode != 1 or any(outside.iterdir()):
        sys.exit("staging wrote through a redirected libexec")
    print("pass   snapshot preserves internal links and refuses another revision")


def check_guide_links(directory: Path) -> None:
    if not (directory / "SKILL.md").is_file():
        sys.exit(f"missing launch guide in {directory}")
    for page in directory.rglob("*.md"):
        for link in re.findall(r"\]\(([^)]+)\)", page.read_text()):
            if link.startswith("https://"):
                continue
            target = (page.parent / link.split("#")[0]).resolve()
            if not target.is_relative_to(directory) or not target.is_file():
                sys.exit(f"unreachable in the installed skill: {page} -> {link}")


def check_launch_guide(keg: Path, home: Path, front: Path, env: dict[str, str]) -> None:
    name = "configuring-grove-session-launches"
    guide = (keg / "share/ravel/skills/looper/skills" / name).resolve()
    check_guide_links(guide)
    for filename in ("settings.json", "config.lua"):
        shutil.copyfile(guide / "references/examples" / filename, home / ".config/ravel" / filename)
    (home / "opencode").symlink_to("/usr/bin/false")
    preview = json.loads(
        subprocess.check_output(
            [front, "preview-session", "--kind", "impl", "--prompt", "probe", "--json"],
            cwd=home,
            env=env,
            timeout=60,
        )
    )
    delivery = preview["delivery"]
    record = json.loads(Path(delivery["recordPath"]).read_text())
    names = {item["id"] for item in record["bareNames"]}
    required = {
        "looper:grove",
        "engineering:grove-impl",
        "engineering:maintaining-a-taskfile",
        "engineering:supervising-delegated-work",
        "engineering:checking-a-repository-wide-claim",
        "engineering:taking-a-measurement",
        "communication:communicating-clearly",
        "communication:asking-a-person-to-decide",
        "communication:writing-documents",
        "communication:drawing-figures",
        "process:recording-decisions",
        "process:maintaining-the-glossary",
        "process:writing-specs",
    }
    if missing := required - names:
        sys.exit(f"missing Grove dependencies by bare name: {sorted(missing)}")
    writing = "communication:writing-in-controlled-english"
    events = {h["event"] for h in delivery["hooks"] if writing in h["skills"]}
    if delivery["mode"] != "opencode" or events != {
        "session-start",
        "delegate-start",
        "prompt",
        "after-write",
        "question",
        "reply",
        "delegate-reply",
    }:
        sys.exit(f"expected all writing hooks on OpenCode, got {delivery['mode']} {events}")
    captured = next(item for item in record["available"] if item["id"] == f"looper:{name}")
    check_guide_links(Path(captured["directory"]))
    print("pass   launch guide works from the installation and the captured source")


def exercise(keg: Path, home: Path, prefix: Path) -> None:
    aliases = keg / "share/ravel/skills"
    shared = prefix / "share/ravel/skills"
    for directory in (aliases, shared):
        if {path.name for path in directory.iterdir()} != SOURCES:
            sys.exit(f"wrong source set in {directory}")
    for name in SOURCES:
        if os.readlink(aliases / name) != f"../../../libexec/skill-sources/{name}":
            sys.exit(f"wrong alias for {name}")
        if (shared / name).resolve(strict=True) != keg / "libexec/skill-sources" / name:
            sys.exit(f"wrong source owner for {name}")
    front = prefix / "bin/ravel"
    config = home / ".config/ravel"
    config.mkdir(parents=True)
    home.chmod(0o700)
    config.parent.chmod(0o700)
    config.chmod(0o700)
    script = config / "config.lua"
    script.write_text("""return {
      contract = 1, version = "payload",
      available = {"design:*"},
      kinds = { probe = { program = "true", args = { ravel.prompt },
                provider = "none", model = "none", effort = "none" } },
    }
""")
    env = {"HOME": str(home), "PATH": str(front.parent)}
    report = json.loads(subprocess.check_output(
        [front, "inspect-config", "--json"], cwd=home, env=env, timeout=60
    ))
    skills = report["skills"]
    if report["invalid"] or {s["namespace"] for s in skills} != SOURCES:
        sys.exit("default discovery failed")
    method = "design:decomposition-design"
    design = {s["identifier"]: s["description"] for s in skills if s["namespace"] == "design"}
    selected = report["kinds"][0]["skills"]["delivers"]["available"]
    if sorted(selected) != sorted(design) or "experimental" not in design.get(method, "").lower():
        sys.exit("design:* did not offer the experimental method with the other design skills")
    print(f"pass   default discovery of {len(skills)} skills and selection of {method}")

    script.unlink()
    wrapper = home / "my-codex-wrapper"
    env["PATH"] = os.pathsep.join((str(home), str(front.parent)))
    wrapper.write_text('#!/bin/sh\nexec ravel end-session imported\n')
    wrapper.chmod(0o755)
    policy = keg / "libexec/ravel-policy/examples/grove-static.rhai"
    result = subprocess.check_output(
        [front, "start-session", "--config", policy, "--kind", "impl", "--prompt", "probe"],
        cwd=home, env=env, timeout=60,
    )
    if result.strip() != b"imported":
        sys.exit(f"unexpected example result {result!r}")
    print("pass   installed policy imports its sibling and selects the stand-in")

    codex = home / "codex"
    codex.write_text("#!/bin/sh\nexec ravel end-session sample\n")
    codex.chmod(0o755)
    (home / ".ravel-choice").write_text("codex-led high-effort\n")
    sample = keg / "libexec/ravel-policy/sample/config.rhai"
    result = subprocess.check_output(
        [front, "start-session", "--config", sample, "--kind", "impl", "--prompt", "probe"],
        cwd=home, env=env, timeout=60,
    )
    if result.strip() != b"sample":
        sys.exit(f"unexpected sample result {result!r}")
    print("pass   installed Rhai sample routes the checkout choice to Codex")
    check_launch_guide(keg, home, front, env)


def check(keg: Path, revision: str) -> None:
    tool = [sys.executable, "-I", str(LAUNCHER / "scripts/release-payload.py")]
    subprocess.run([*tool, "stage", revision, keg], check=True)
    verify = [*tool, "verify", revision, keg]
    subprocess.run(verify, check=True)
    prefix = keg.parent / "prefix"
    shared = prefix / "share/ravel/skills"
    shared.mkdir(parents=True)
    for name in SOURCES:
        (shared / name).symlink_to(keg / "share/ravel/skills" / name)
    (keg / "share/ravel/installation.json").write_text(
        json.dumps({"schemaVersion": 1, "skillDirectory": str(shared)})
    )
    (keg / "bin").mkdir()
    shutil.copy2(LAUNCHER / "target/debug/ravel", keg / "bin/ravel")
    (prefix / "bin").symlink_to(keg / "bin")
    exercise(keg, keg.parent / "home", prefix)

    def refused(path: Path) -> None:
        result = subprocess.run(verify, capture_output=True, text=True, check=False)
        if result.returncode != 1 or str(path.relative_to(keg)) not in result.stderr:
            sys.exit(f"expected rejection naming {path}, got {result.stderr}")
        print(f"pass   refused damage to {path.relative_to(keg)}")

    sources = keg / "libexec/skill-sources"
    aliases = keg / "share/ravel/skills"
    missing = sources / "process"
    missing.rename(keg.parent / "saved")
    refused(missing)
    (keg.parent / "saved").rename(missing)
    duplicate = aliases / "grove-core"
    duplicate.symlink_to(os.readlink(aliases / "looper"))
    refused(duplicate)
    duplicate.unlink()
    resource = sources / "design/craft/decomposition-design/references/campaign.md"
    data = resource.read_bytes()
    resource.write_bytes(data[::-1])
    refused(resource)
    resource.write_bytes(data)
    hook = sources / "communication/craft/writing-in-controlled-english/scripts/tc-hook"
    hook.chmod(0o644)
    refused(hook)
    hook.chmod(0o755)
    alias = aliases / "design"
    alias.unlink()
    alias.symlink_to("missing")
    refused(alias)
    alias.unlink()
    alias.symlink_to("../../../libexec/skill-sources/design")
    policy = keg / "libexec/ravel-policy/examples/static.rhai"
    policy.unlink()
    refused(policy)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="payload-") as scratch:
        if sys.argv[1] == "--installed":
            exercise(Path(sys.argv[2]), Path(scratch).resolve() / "home", Path(sys.argv[3]))
        else:
            check_snapshot(Path(scratch) / "repo")
            check(Path(scratch).resolve() / "keg", sys.argv[1])
