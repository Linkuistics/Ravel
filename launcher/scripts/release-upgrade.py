"""Real Homebrew upgrade controls. Run only inside release-fresh.sh's private prefix."""

import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

WORK = Path.cwd()
PREFIX = WORK / "prefix"
BIN = PREFIX / "bin"
CELLAR = PREFIX / "Cellar"
TAP = PREFIX / "Library/Taps/linkuistics/homebrew-taps/Formula"
OLD = CELLAR / "ravel/2.0.0"
GROVE = CELLAR / "grove/22.15.0"
NEW = CELLAR / "ravel/2.1.0"
SHARED = PREFIX / "share/ravel/skills"
HOME = Path.home()
CONFIG = HOME / ".config/ravel"
SETTINGS = CONFIG / "settings.json"
RHAI = CONFIG / "config.rhai"
FAKES = WORK / "stand-ins"
ENV = {"HOME": str(HOME), "PATH": f"{FAKES}:{BIN}:/usr/bin:/bin"}
PREVIOUS = {"design", "engineering", "requirements", "research", "writing", "grove-core"}
PRODUCT = PREVIOUS - {"grove-core", "writing"} | {"communication", "looper", "process"}


HOOKS = Path(__file__).with_name("upgrade-hooks.py")
LUA = CONFIG / "config.lua"
LIST = HOME / "Brewfile"
WRITING = "communication:writing-in-controlled-english"


def run(*args: str | Path, fail: str = "", env: dict[str, str] = ENV) -> str:
    result = subprocess.run(args, check=False, env=env, capture_output=True, text=True, timeout=120)
    output = result.stdout + result.stderr
    if (fail and (not result.returncode or fail not in output)) or (not fail and result.returncode):
        sys.exit(f"{args} returned {result.returncode}, expected {fail or 'success'}\n{output}")
    if fail:
        if args[0] == "ravel":
            assert result.returncode == 3 and "remedy:" in output, output
            if fail == "skill_hook_unsupported":
                assert "harness route" in output and "claude-code" in output, output
            if fail == "skill_not_found":
                assert "inspect-config" in output, output
        print(f"  caught {fail} (exit {result.returncode})")
    return result.stdout


def brew(*args: str, fail: str = "") -> str:
    print("  brew", *args)
    return run(BIN / "brew", *args, fail=fail, env=dict(os.environ)).strip()


def stage_previous(ravel: Path, downloads: Path) -> None:
    grove = Path(__file__).resolve().parents[2] / "looper/testing/grove-22.15.0/grove.rb"
    for name, formula, digest in [
        ("ravel", ravel, "675cc0322036736337e0d485015dde7b0cda9bdc80357c9b63024cf4baae52fa"),
        ("grove", grove, "b4aca9d41d09a0c18189257507c805379af4664275ea8e3d56cdd45e53cff3fe"),
    ]:
        data = formula.read_bytes()
        assert hashlib.sha256(data).hexdigest() == digest, formula
        (TAP / f"{name}.rb").write_bytes(data)
        cache = Path(brew("--cache", "--build-from-source", f"linkuistics/taps/{name}"))
        assert cache.parent == WORK / "cache/downloads"
        shutil.copyfile(downloads / cache.name, cache)
    # Real third-party kegs. Reuse the cached input, install only a fixture source.
    for name in ("neighbor", "clash"):
        source = "neighbor" if name == "neighbor" else "process"
        (TAP / f"{name}.rb").write_text(f'''class {name.title()} < Formula
  desc "Upgrade fixture"
  homepage "https://github.com/Linkuistics/Ravel"
  url "https://github.com/Linkuistics/Ravel/releases/download/v2.0.0/ravel-v2.0.0-aarch64-apple-darwin.tar.xz"
  sha256 "5957840ab33f4331b794539dbd455d801f71c6c6485c781dc290cfb48490231d"
  version "1.0"
  def install
    (libexec/"skills/other").mkpath
    (libexec/"skills/other/SKILL.md").write "# Other\\n\\nKeep this skill.\\n"
    (share/"ravel/skills").install_symlink libexec => "{source}"
  end
end
''')
    brew("install", "--build-from-source", "linkuistics/taps/neighbor")


def check_links(owner: Path, sources: set[str]) -> None:
    found = {p.name for p in SHARED.iterdir()}
    assert found == sources | {"neighbor"}, found
    for name in sources:
        assert (SHARED / name).resolve(strict=True) == owner / "libexec/skill-sources" / name
    assert (SHARED / "neighbor").resolve(strict=True) == CELLAR / "neighbor/1.0/libexec"
    assert (
        SHARED / "neighbor/skills/other/SKILL.md"
    ).read_text() == "# Other\n\nKeep this skill.\n"


def requested(keg: Path) -> bool:
    return json.loads((keg / "INSTALL_RECEIPT.json").read_text())["installed_on_request"]


def executable(name: str, body: str) -> None:
    script = FAKES / name
    script.write_text("#!/bin/sh\nset -eu\n" + body + "\n")
    script.chmod(0o755)


def import_policy(policy: str) -> None:
    RHAI.write_text(f'''import "{PREFIX}/opt/{policy}" as grove;
export const SCHEMA_VERSION = 4;
export const VERSION = "test";
fn select(request, context) {{ grove::select(request, context) }}
''')


def sources() -> set[str]:
    result = json.loads(run("ravel", "skills", "resolve", "--json"))
    return {item["id"] for item in result["sources"]}


def setup(with_grove: bool, dependency: bool) -> None:
    CONFIG.mkdir(parents=True, mode=0o700)
    FAKES.mkdir()
    (FAKES / "python3").symlink_to(sys.executable)
    executable(
        "my-codex-wrapper",
        """if test -n "${GROVE_LAUNCH_DIR:-}"; then
  grove-llm resolve work-k1 > resolved
  exec ravel end-session grove-force-stop
fi
exec ravel end-session imported""",
    )
    SETTINGS.write_text('{"skills":{"schemaVersion":1}}\n')
    LIST.write_text('brew "linkuistics/taps/neighbor"\n')
    if with_grove:
        import_policy("grove/libexec/ravel-policy/examples/grove-static")
        assert sources() == PREVIOUS | {"neighbor"}
        assert launch() == "imported"
        LIST.write_text(LIST.read_text() + 'brew "linkuistics/taps/grove"\n')
    else:
        assert sources() == {"neighbor"}
    if not dependency:
        LIST.write_text(LIST.read_text() + 'brew "linkuistics/taps/ravel"\n')


def launch(kind: str = "impl", fail: str = "", env: dict[str, str] = ENV) -> str:
    return run("ravel", "start-session", "--kind", kind, "--prompt", "probe", fail=fail, env=env)


def switch_list() -> None:
    # https://github.com/Homebrew/brew/blob/9e3fd98/Library/Homebrew/cmd/tab.rb
    current = NEW if NEW.exists() else OLD
    if not requested(current):
        brew("tab", "--installed-on-request", "ravel")
    assert requested(current)
    LIST.write_text('brew "linkuistics/taps/neighbor"\nbrew "linkuistics/taps/ravel"\n')


def linked_upgrade() -> None:
    # Keep one actual 2.0 launch open across the failed link step.
    executable(
        "my-codex-wrapper",
        f"""touch ready
while ! test -f finish; do sleep 0.1; done
exec "{OLD}/bin/ravel" end-session original""",
    )
    with subprocess.Popen(
        [BIN / "ravel", "start-session", "--kind", "impl", "--prompt", "old"],
        env=ENV,
        stdout=subprocess.PIPE,
        text=True,
    ) as process:
        try:
            deadline = time.monotonic() + 15
            while not Path("ready").exists():
                assert process.poll() is None and time.monotonic() < deadline
                time.sleep(0.1)
            brew("upgrade", fail="bin/grove")
            assert not os.path.lexists(BIN / "ravel")
            assert (PREFIX / "opt/ravel").resolve(strict=True) == NEW
            check_links(GROVE, PREVIOUS)
        finally:
            Path("finish").touch()
            output, _ = process.communicate(timeout=15)
        assert process.returncode == 0 and output == "original"
    print("pass   active reader ended through the saved 2.0 executable")
    executable(
        "my-codex-wrapper",
        """grove-llm resolve work-k1 > resolved
exec ravel end-session grove-force-stop""",
    )
    switch_list()
    brew("unlink", "grove")
    brew("link", "ravel")


def verify_install(revision: str) -> None:
    check_links(NEW, PRODUCT)
    assert requested(NEW)
    assert (NEW / "share/ravel/notices/REVISION").read_text().strip() == revision
    assert (PREFIX / "opt/ravel").resolve(strict=True) == NEW
    for command in ("ravel", "grove", "grove-llm"):
        assert (BIN / command).resolve(strict=True) == NEW / "bin" / command
    archive = WORK / "extracted/ravel-v2.1.0-aarch64-apple-darwin"
    for path in archive.rglob("*"):
        installed = NEW / path.relative_to(archive)
        if path.is_symlink():
            assert installed.readlink() == path.readlink(), installed
        elif path.is_file():
            assert not installed.is_symlink() and installed.read_bytes() == path.read_bytes(), (
                installed
            )
            assert (installed.stat().st_mode ^ path.stat().st_mode) & 0o111 == 0, installed
    assert LIST.read_text().splitlines() == [
        'brew "linkuistics/taps/neighbor"',
        'brew "linkuistics/taps/ravel"',
    ]
    print("pass   archive bytes, executability, source owners and requested Ravel")


def exercise_grove() -> None:
    if not Path(".grove").exists():
        Path(".jj/repo").mkdir(parents=True)
        Path(".grove").mkdir()
        Path(".grove/_BRIEF.md").write_text("# Trial\n")
        Path(".grove/01-impl--work-k1.md").write_text("# work-k1\n")
    Path("resolved").unlink(missing_ok=True)
    assert sources() == PRODUCT | {"neighbor"}
    run("grove", fail="force-stop")
    assert Path("resolved").read_text().strip() == str(WORK / ".grove/01-impl--work-k1.md")
    print("pass   installed Grove launched through the imported policy and resolved a leaf")


def check_rhai() -> None:
    assert sources() == PRODUCT | {"neighbor"}
    import_policy("ravel/libexec/ravel-policy/examples/grove-review")
    launch(fail="config_import_failed")
    import_policy("ravel/libexec/ravel-policy/examples/grove-static")
    SETTINGS.write_text(
        json.dumps(
            {
                "skills": {
                    "schemaVersion": 1,
                    "mandatory": [
                        {"source": "writing", "path": "craft/technical-communication/SKILL.md"}
                    ],
                }
            }
        )
    )
    launch(fail="skill_source_missing")
    SETTINGS.write_text(
        json.dumps(
            {
                "skills": {
                    "schemaVersion": 1,
                    "sources": [
                        {
                            "id": "communication",
                            "type": "local",
                            "path": str(SHARED / "communication"),
                            "roots": ["craft"],
                        }
                    ],
                    "mandatory": [
                        {
                            "source": "communication",
                            "path": "craft/writing-in-controlled-english/SKILL.md",
                        }
                    ],
                }
            }
        )
    )
    assert sources() == {"communication"}
    executable(
        "my-claude-wrapper",
        """test -r "$RAVEL_SKILL_DIRECTORIES"
grep -q 'writing-in-controlled-english/SKILL.md' "$RAVEL_SKILL_DIRECTORIES"
exec ravel end-session mandatory""",
    )
    assert launch("review-impl") == "mandatory"
    SETTINGS.write_text('{"skills":{"schemaVersion":1,"sources":[]}}')
    assert json.loads(run("ravel", "skills", "resolve", "--json"))["status"] == "disabled"
    SETTINGS.write_text('{"skills":{"schemaVersion":1}}')
    exercise_grove()


def check_lua() -> None:
    local = WORK / "custom"
    local.mkdir(exist_ok=True)
    (local / "guide.md").write_text("# Guide\n\nLocal addition.\n")
    skills = {
        "schemaVersion": 2,
        "sources": [{"type": "local", "id": "custom", "path": str(local), "roots": ["."]}],
    }
    settings = {
        "skills": skills,
        "harnesses": {
            "claude": {"program": "fixture-claude", "adapter": "claude-code"},
            "codex": {"program": "fixture-codex", "adapter": "codex"},
        },
    }
    route = """return {
  contract=1, version="switch",
  available={"custom:guide", "design:*", "looper:configuring-grove-session-launches",
             "process:recording-decisions", "neighbor:other"},
  kinds={
    impl={program="pi",args={ravel.prompt},provider="test",model="m",effort="high"},
    claude={harness="claude",provider="test",model="m",applied={"WRITING"}},
    codex={harness="codex",provider="test",model="m",applied={"WRITING"}}
  }
}""".replace("WRITING", WRITING)
    LUA.write_text(route)
    launch(fail="config_conflict")
    RHAI.unlink()
    SETTINGS.write_text(json.dumps(settings))
    for reference, code in [
        ('"writing:technical-communication"', "skill_not_found"),
        ('"looper:configure-grove"', "skill_not_found"),
        ('"design:*", "design:*"', "config_invalid"),
    ]:
        LUA.write_text(route.replace('"design:*"', reference))
        launch(fail=code)
    LUA.write_text(route.replace('program="pi"', f'applied={{"{WRITING}"}},program="pi"'))
    launch(fail="skill_hook_unsupported")
    executable("pi", "exec ravel end-session text-only")
    LUA.write_text(route.replace('"design:*"', f'"{WRITING}"'))
    assert launch() == "text-only"
    LUA.write_text(route)
    report = json.loads(run("ravel", "inspect-config", "--json"))
    assert not report["invalid"], report["invalid"]
    assert {s["namespace"] for s in report["skills"]} == PRODUCT | {"custom", "neighbor"}
    selected = next(k for k in report["kinds"] if k["kind"] == "impl")["skills"]["delivers"][
        "available"
    ]
    assert {
        "design:decomposition-design",
        "process:recording-decisions",
        "custom:guide",
        "looper:configuring-grove-session-launches",
        "neighbor:other",
    } <= set(selected)
    experimental = next(
        s for s in report["skills"] if s["identifier"] == "design:decomposition-design"
    )
    assert "experimental" in experimental["description"].lower()
    skills["defaults"] = False
    SETTINGS.write_text(json.dumps(settings))
    launch(fail="skill_not_found")
    LUA.write_text(route.replace("impl={program", 'impl={available={"custom:guide"},program'))
    executable("pi", "exec ravel end-session custom")
    assert launch() == "custom"
    skills["defaults"] = True
    SETTINGS.write_text(json.dumps(settings))
    LUA.write_text(route)
    for kind in ("claude", "codex"):
        executable(f"fixture-{kind}", f'exec python3 -I "{HOOKS}" {kind} "$@"')
        preview = json.loads(
            run("ravel", "preview-session", "--kind", kind, "--prompt", "probe", "--json")
        )
        hooks = preview["delivery"]["hooks"]
        assert {hook["event"] for hook in hooks if hook["blocks"]} == {"question", "reply"}
        assert launch(kind) == f"{kind}-once"
        print(f"pass   {kind} stand-in ran the installed start hook once")
    LUA.unlink()
    SETTINGS.write_text('{"skills":{"schemaVersion":1}}')
    import_policy("ravel/libexec/ravel-policy/examples/grove-static")


def main() -> None:
    _, case, archives, formula, downloads, revision, claude, codex = sys.argv
    if not __debug__ or HOME != WORK / "home" or PREFIX.resolve(strict=True) != PREFIX:
        sys.exit("use release:upgrade in a disposable prefix with assertions enabled")
    assert brew("--prefix") == str(PREFIX) and brew("--cellar") == str(CELLAR)
    assert case in {"ordered", "linked", "alone", "conflict", "missed"}
    with_grove = case in {"linked", "ordered", "missed"}
    dependency = case in {"ordered", "linked"}
    stage_previous(Path(formula), Path(downloads))
    if not dependency:
        brew("install", "--build-from-source", "linkuistics/taps/ravel")
    if with_grove:
        brew("install", "--build-from-source", "linkuistics/taps/grove")
    assert requested(OLD) is not dependency
    check_links(GROVE, PREVIOUS if with_grove else set())
    setup(with_grove, dependency)
    saved = {p: p.read_bytes() for p in CONFIG.iterdir()}
    if with_grove:
        for command in ("grove", "grove-llm"):
            assert (BIN / command).resolve(strict=True) == GROVE / "bin" / command
        assert (SHARED / "writing/craft/technical-communication/SKILL.md").is_file()
        assert (SHARED / "grove-core/skills/configure-grove/SKILL.md").is_file()
        assert (SHARED / "design/craft/decision-records/SKILL.md").is_file()
    for name in ("grove.rb", "ravel.rb"):
        shutil.copyfile(Path(archives) / name, TAP / name)
    if case == "linked":
        linked_upgrade()
    elif case == "missed":
        ordinary = dict(os.environ)
        del ordinary["HOMEBREW_NO_INSTALL_CLEANUP"]
        run(BIN / "brew", "upgrade", "ravel", env=ordinary, fail="bin/grove")
        print("default cleanup kept 2.0.0:", OLD.exists())
        check_links(GROVE, PREVIOUS)
        assert not os.path.lexists(BIN / "ravel")
        assert (PREFIX / "opt/ravel").resolve(strict=True) == NEW
        switch_list()
        brew("unlink", "grove")
        brew("link", "ravel")
    elif case == "ordered":
        switch_list()
        subprocess.run(
            [sys.executable, "-I", HOOKS, "register", PREFIX, claude, codex], env=ENV, check=True
        )
        brew("unlink", "grove")
        check_links(GROVE, set())
        brew("link", "grove")
        check_links(GROVE, PREVIOUS)
        assert launch() == "imported"
        brew("unlink", "grove")
        brew("upgrade", "ravel")
        brew("unlink", "ravel")
        brew("link", "grove")
        check_links(GROVE, PREVIOUS)
        assert launch(env=dict(ENV, PATH=f"{OLD}/bin:{ENV['PATH']}")) == "imported"
        brew("unlink", "grove")
        brew("link", "ravel")
    elif case == "alone":
        brew("upgrade", "ravel")
    else:
        brew("install", "--build-from-source", "linkuistics/taps/clash")
        brew("upgrade", "ravel", fail="share/ravel/skills/process")
        assert (SHARED / "process").resolve(strict=True) == CELLAR / "clash/1.0/libexec"
        assert saved == {p: p.read_bytes() for p in CONFIG.iterdir()}
        brew("unlink", "clash")
        brew("link", "ravel")
    assert saved == {p: p.read_bytes() for p in CONFIG.iterdir()}
    if case != "missed":
        assert run(OLD / "bin/ravel", "--version").strip() == "ravel 2.0.0"
    verify_install(revision)
    check_rhai()
    if case == "ordered":
        check_lua()
    if with_grove:
        saved = {p: p.read_bytes() for p in CONFIG.iterdir()}
        assert GROVE.is_dir()
        brew("uninstall", "grove")
        assert not GROVE.exists() and saved == {p: p.read_bytes() for p in CONFIG.iterdir()}
        verify_install(revision)
        exercise_grove()
        if case == "ordered":
            check_lua()


if __name__ == "__main__":
    main()
