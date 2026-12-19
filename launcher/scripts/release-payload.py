"""Stage or verify the skill sources, aliases and policy examples of a Ravel revision.

The caller supplies a full commit ID and a private staging directory. The
archive builder owns everything outside the three payload directories.
"""

import argparse
import io
import os
import re
import stat
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKS = ("communication", "design", "engineering", "looper", "process", "requirements", "research")
SOURCES = Path("libexec/skill-sources")
POLICY = Path("libexec/ravel-policy")
ALIASES = Path("share/ravel/skills")
PAYLOAD_ROOTS = (SOURCES, POLICY, ALIASES)
TREES = {Path(f"skills/{name}/plugins/{name}"): SOURCES / name for name in PACKS}
TREES[Path("looper/assets/ravel-policy")] = POLICY
type Files = dict[Path, tuple[int, bytes]]


def git(*args: str, data: bytes = b"") -> bytes:
    return subprocess.check_output(["git", "--no-replace-objects", *args], cwd=ROOT, input=data)


def payload(revision: str) -> Files:
    if not re.fullmatch(r"[0-9a-f]{40}(?:[0-9a-f]{24})?", revision) or (
        git("cat-file", "-t", revision).strip() != b"commit"
    ):
        raise ValueError("expected a full commit ID")
    entries: list[tuple[Path, int, bytes]] = []
    for source, dest in TREES.items():
        # https://git-scm.com/docs/git-ls-tree
        records = git("ls-tree", "-rz", revision, "--", str(source))
        if not records:
            raise ValueError(f"{revision} lacks {source}")
        for record in records.removesuffix(b"\0").split(b"\0"):
            meta, raw = record.split(b"\t", 1)
            mode, kind, oid = meta.split()
            path = Path(raw.decode()).relative_to(source)
            if kind != b"blob" or mode not in (b"100644", b"100755", b"120000") or not path.parts:
                raise ValueError(f"invalid entry {source / path}")
            if ".." in path.parts or "__pycache__" in path.parts or path.suffix == ".pyc":
                raise ValueError(f"invalid payload path {source / path}")
            entries.append((dest / path, int(mode, 8), oid))

    # Batch by object ID. The size delimits arbitrary content, including link text.
    # https://git-scm.com/docs/git-cat-file#_batch_output
    ids = b"".join(oid + b"\n" for _, _, oid in entries)
    blobs = io.BytesIO(git("cat-file", "--batch", data=ids))
    files: Files = {}
    for path, mode, oid in entries:
        actual, kind, size = blobs.readline().split()
        body = blobs.read(int(size))
        if actual != oid or kind != b"blob" or blobs.read(1) != b"\n":
            raise ValueError(f"cannot read {path} at {revision}")
        files[path] = (mode, body)
    for name in PACKS:
        files[ALIASES / name] = (stat.S_IFLNK, f"../../../{SOURCES}/{name}".encode())
    return files


def stage(prefix: Path, files: Files) -> None:
    for root in PAYLOAD_ROOTS:
        if (prefix / root).resolve() != prefix / root:
            raise ValueError(f"redirected staging directory {root}")
        (prefix / root).mkdir(parents=True)
    for relative, (mode, data) in files.items():
        path = prefix / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        if stat.S_ISLNK(mode):
            path.symlink_to(data.decode())
        else:
            with path.open("xb") as output:
                output.write(data)
            path.chmod(stat.S_IMODE(mode))


def verify(prefix: Path, files: Files) -> None:
    directories = {parent for path in files for parent in path.parents if parent.parts}
    for directory in sorted(directories):
        path = prefix / directory
        if not path.is_dir() or path.is_symlink():
            raise ValueError(f"missing or invalid directory {directory}")
        if any(directory.is_relative_to(root) for root in PAYLOAD_ROOTS):
            for child in path.iterdir():
                relative = directory / child.name
                if relative not in files and relative not in directories:
                    raise ValueError(f"unexpected {relative}")
    for relative, (mode, data) in files.items():
        path = prefix / relative
        info = path.lstat()
        if stat.S_ISLNK(mode):
            if not path.is_symlink() or os.readlink(path).encode() != data:
                raise ValueError(f"wrong link {relative}")
            if not relative.is_relative_to(ALIASES):
                boundary = next(root for root in TREES.values() if relative.is_relative_to(root))
                if Path(data.decode()).is_absolute() or not path.resolve(strict=True).is_relative_to(
                    prefix / boundary
                ):
                    raise ValueError(f"link leaves its source {relative}")
        elif info.st_mode != mode or info.st_nlink != 1 or path.read_bytes() != data:
            raise ValueError(f"wrong mode, type or content at {relative}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("stage", "verify"))
    parser.add_argument("revision", help="full product commit ID")
    parser.add_argument("prefix", type=Path, help="staging directory or extracted archive root")
    args = parser.parse_args()
    prefix = args.prefix.resolve()
    files = payload(args.revision)
    if args.action == "stage":
        stage(prefix, files)
    verify(prefix, files)
    print(f"verified {len(files)} payload entries at {args.revision}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"release-payload: {error}")
