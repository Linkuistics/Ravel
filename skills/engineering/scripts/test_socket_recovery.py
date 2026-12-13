"""Exercise the skill against private Unix sockets, never the user's daemon."""

from __future__ import annotations

import fcntl
import socket
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

sys.path.insert(
    0,
    str(
        Path(__file__).resolve().parents[1]
        / "plugins/engineering/craft/using-codebase-memory/scripts"
    ),
)
from recover_socket import Refused, check_endpoint  # noqa: E402

STEM = "cbm-0123456789abcdef"


def fixture(root: Path, server: socket.socket, *, live: bool = False) -> Path:
    runtime = root / "cbm"
    runtime.mkdir(mode=0o700)
    for kind in ("admission", "daemon", "maintenance", "lifetime"):
        (runtime / f"cbm-version-cohort-{kind}-v1.lock").touch(mode=0o600)
    for suffix in (".lock", ".lifetime.lock", ".startup-v2.lock"):
        (runtime / (STEM + suffix)).touch(mode=0o600)
    anchor = runtime / (STEM + ".anc")
    server.bind(str(anchor))
    anchor.chmod(0o600)
    (runtime / (STEM + ".sock")).hardlink_to(anchor)
    if live:
        server.listen(2)
    else:
        server.close()
    return runtime


def snapshot(runtime: Path) -> dict[str, int]:
    return {entry.name: entry.lstat().st_ino for entry in runtime.iterdir()}


def must_refuse(runtime: Path, token: str | None = None) -> None:
    before = snapshot(runtime)
    try:
        check_endpoint(runtime, token)
    except (Refused, OSError):
        assert snapshot(runtime) == before
        return
    raise AssertionError(f"accepted unsafe socket state in {runtime}")


def test_confirmed_pair_only() -> None:
    with TemporaryDirectory(dir="/tmp") as tmp, socket.socket(socket.AF_UNIX) as server:
        runtime = fixture(Path(tmp), server)
        before = snapshot(runtime)
        token = check_endpoint(runtime)
        assert token and snapshot(runtime) == before
        must_refuse(runtime, token + "0")
        check_endpoint(runtime, token)
        assert snapshot(runtime) == {k: v for k, v in before.items() if k.endswith(".lock")}
        must_refuse(runtime, token)


def test_listener_and_held_locks() -> None:
    with TemporaryDirectory(dir="/tmp") as tmp, socket.socket(socket.AF_UNIX) as server:
        runtime = fixture(Path(tmp), server, live=True)
        must_refuse(runtime)
        server.close()
        token = check_endpoint(runtime)
        for lock in runtime.glob("*.lock"):
            with lock.open("rb") as held:
                fcntl.flock(held, fcntl.LOCK_SH)
                must_refuse(runtime, token)


def test_ambiguous_or_replaced_pair() -> None:
    with TemporaryDirectory(dir="/tmp") as tmp, socket.socket(socket.AF_UNIX) as server:
        root = Path(tmp)
        runtime = fixture(root, server)
        token = check_endpoint(runtime)
        stable = runtime / (STEM + ".sock")
        for suffix in (".identity", ".pending", ".identity.tmp"):
            marker = stable.with_name(stable.name + suffix)
            marker.touch()
            must_refuse(runtime, token)
            marker.unlink()
        runtime.chmod(0o755)
        must_refuse(runtime, token)
        runtime.chmod(0o700)
        alias = root / "alias"
        alias.symlink_to(runtime)
        must_refuse(alias, token)
        extra = root / "other"
        extra.hardlink_to(stable)
        must_refuse(runtime, token)
        stable.unlink()
        stable.symlink_to(extra)
        must_refuse(runtime, token)
        stable.unlink()
        with socket.socket(socket.AF_UNIX) as other:
            other.bind(str(stable))
        stable.chmod(0o600)
        must_refuse(runtime, token)
        anchor = runtime / (STEM + ".anc")
        anchor.unlink()
        anchor.hardlink_to(stable)
        must_refuse(runtime, token)
        assert check_endpoint(runtime) != token
        lock = runtime / (STEM + ".lock")
        lock.unlink()
        must_refuse(runtime)
        lock.symlink_to(runtime / (STEM + ".lifetime.lock"))
        must_refuse(runtime)


if __name__ == "__main__":
    test_confirmed_pair_only()
    test_listener_and_held_locks()
    test_ambiguous_or_replaced_pair()
    print("Socket recovery controls passed")
