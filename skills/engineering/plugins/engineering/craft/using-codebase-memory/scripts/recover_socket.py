"""Inspect one orphaned macOS codebase-memory-mcp 0.10.6 endpoint."""

from __future__ import annotations

import argparse
import errno
import fcntl
import os
import re
import socket
import stat
import subprocess
import sys
from contextlib import ExitStack
from pathlib import Path


class Refused(Exception):
    """The observed state does not establish that this pair is abandoned."""


def require(ok: bool, reason: str) -> None:
    if not ok:
        raise Refused(reason)


def check_endpoint(runtime: Path, remove: str | None = None) -> str:
    """Hold the coordination locks through the last identity check and both unlinks."""
    uid = os.geteuid()
    with ExitStack() as stack:
        directory = os.open(runtime, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        stack.callback(os.close, directory)
        owner = os.fstat(directory)
        require(owner.st_uid == uid and stat.S_IMODE(owner.st_mode) == 0o700, "unsafe directory")

        def entry(name: str) -> os.stat_result:
            return os.stat(name, dir_fd=directory, follow_symlinks=False)

        names = set(os.listdir(directory))
        endpoints = [n for n in names if re.fullmatch(r"cbm-[0-9a-f]{16}\.sock", n)]
        require(len(endpoints) == 1, "expected one socket")
        stable = endpoints[0]
        stem = stable.removesuffix(".sock")
        anchor = stem + ".anc"
        locks = [
            f"cbm-version-cohort-{kind}-v1.lock"
            for kind in ("admission", "maintenance", "lifetime", "daemon")
        ] + [stem + suffix for suffix in (".startup-v2.lock", ".lock", ".lifetime.lock")]
        require(names == {stable, anchor, *locks}, "record, extra entry or missing lock")

        held: dict[str, int] = {}
        for name in locks:
            info = entry(name)
            require(
                stat.S_ISREG(info.st_mode)
                and info.st_uid == uid
                and info.st_nlink == 1
                and stat.S_IMODE(info.st_mode) == 0o600,
                f"unsafe lock {name}",
            )
            fd = os.open(name, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW, dir_fd=directory)
            stack.callback(os.close, fd)
            require(os.path.samestat(info, os.fstat(fd)), "lock replaced")
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            held[name] = fd

        def identity() -> str:
            require(os.path.samestat(owner, runtime.lstat()), "directory replaced")
            require(set(os.listdir(directory)) == names, "endpoint entries changed")
            for name, fd in held.items():
                require(os.path.samestat(entry(name), os.fstat(fd)), "lock changed")
            info = entry(stable)
            require(
                stat.S_ISSOCK(info.st_mode)
                and info.st_uid == uid
                and stat.S_IMODE(info.st_mode) == 0o600
                and info.st_nlink == 2
                and os.path.samestat(info, entry(anchor)),
                "expected two private names for one socket",
            )
            return f"{stem}:{info.st_dev}:{info.st_ino}:{info.st_ctime_ns}"

        token = identity()
        for name in (stable, anchor):
            with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
                client.settimeout(1)
                result = client.connect_ex(str(runtime / name))
                require(
                    result == errno.ECONNREFUSED, f"{name} did not refuse connection ({result})"
                )

        require(identity() == token, "socket changed during probe")
        if remove is not None:
            require(token == remove, "socket differs from the inspected pair")
            original = entry(anchor)
            os.unlink(stable, dir_fd=directory)
            remaining = entry(anchor)
            require(
                os.path.samestat(remaining, original) and remaining.st_nlink == 1,
                "stable name removed but anchor changed",
            )
            os.unlink(anchor, dir_fd=directory)
        return token


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--remove", metavar="TOKEN", help="recheck and remove the inspected pair")
    args = parser.parse_args()
    try:
        require(sys.platform == "darwin" and os.geteuid() != 0, "use a normal macOS account")
        require("CBM_RUNTIME_DIR" not in os.environ, "custom runtime directory")
        program = "codebase-memory-mcp"
        version = subprocess.run([program, "--version"], capture_output=True, check=True, timeout=5)
        require(
            (version.stdout + version.stderr).strip() == b"codebase-memory-mcp 0.10.6",
            "unverified build",
        )
        check = subprocess.run(
            [program, "cli", "list_projects"],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            timeout=15,
        )
        require(
            check.returncode == 1
            and b"pre-coordination or unverified CBM generation is active" in check.stderr,
            "original startup failure absent",
        )
        runtime = Path("/private/tmp") / f"cbm-daemon-{os.geteuid()}"
        token = check_endpoint(runtime, args.remove)
    except (OSError, Refused, subprocess.SubprocessError) as exc:
        print(f"Recovery stopped: {exc}", file=sys.stderr)
        return 1
    print("Removed socket pair" if args.remove else "Candidate only, no removal", runtime, token)
    return 0


if __name__ == "__main__":
    sys.exit(main())
