"""Stage and verify the skill payload and complete Ravel release archives.

Stage and verify own three payload directories. Pack and check-archive also
read the programs and notices from the private build of the same revision.
"""

import argparse
import io
import os
import re
import stat
import subprocess
import sys
import tarfile
import tempfile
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


def tracked_files(revision: str, trees: dict[Path, Path]) -> Files:
    if not re.fullmatch(r"[0-9a-f]{40}(?:[0-9a-f]{24})?", revision) or (
        git("cat-file", "-t", revision).strip() != b"commit"
    ):
        raise ValueError("expected a full commit ID")
    entries: list[tuple[Path, int, bytes]] = []
    for source, dest in trees.items():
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
    return files


def payload(revision: str) -> Files:
    files = tracked_files(revision, TREES)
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


def product(revision: str, build: Path, target: str) -> Files:
    """Only compiled programs and generated notices come from the fresh build."""
    files = payload(revision)
    # Check the actual link graph, including internal resource links. Merely
    # comparing archived link text with Git would accept a broken source link.
    with tempfile.TemporaryDirectory() as scratch:
        prefix = Path(scratch).resolve()
        stage(prefix, files)
        verify(prefix, files)
    examples = Path("share/ravel/examples")
    notices = Path("share/ravel/notices")
    assets = tracked_files(revision, {Path("launcher/crates/ravel/examples"): examples})
    for path, (mode, _) in assets.items():
        if path.parent != examples or mode != 0o100644:
            raise ValueError(f"unexpected example {path}")
    files.update(assets)
    for name in ("LICENSE", "README.md"):
        files[Path(name)] = (0o100644, git("show", f"{revision}:launcher/{name}"))
    for source in ("launcher", "looper", *(f"skills/{pack}" for pack in PACKS)):
        name = source.replace("/", "-")
        files[notices / f"{name}-LICENSE"] = (0o100644, git("show", f"{revision}:{source}/LICENSE"))
    files[notices / "REVISION"] = (0o100644, (revision + "\n").encode())
    for command in ("ravel", "grove", "grove-llm"):
        root = build / ("launcher" if command == "ravel" else "looper") / "target"
        binary = root / target / "release" / command
        name = "THIRD-PARTY-NOTICES.md" if command == "ravel" else f"{command}.md"
        report = root / "notices" / name
        for path in (binary, report):
            if not stat.S_ISREG(path.lstat().st_mode) or not path.stat().st_size:
                raise ValueError(f"missing build output {path}")
        if not os.access(binary, os.X_OK):
            raise ValueError(f"wrong permissions on {binary}")
        files[Path("bin") / command] = (0o100755, binary.read_bytes())
        files[notices / name] = (0o100644, report.read_bytes())
    return files


def write_archive(archive: Path, top: str, files: Files, revision: str) -> None:
    # Fixed order and metadata keep local paths, timestamps and xattrs out.
    # https://docs.python.org/3/library/tarfile.html#tarfile.TarFile.addfile
    # GNU tar on the Linux floor warns for every member dated at the epoch.
    timestamp = int(git("show", "-s", "--format=%ct", revision))
    with tarfile.open(archive, "x:xz") as output:
        for path, (mode, data) in sorted(files.items()):
            member = tarfile.TarInfo(f"{top}/{path}")
            member.mtime = timestamp
            if stat.S_ISLNK(mode):
                member.type = tarfile.SYMTYPE
                member.mode = 0o777
                member.linkname = data.decode()
                output.addfile(member)
            else:
                member.mode = stat.S_IMODE(mode)
                member.size = len(data)
                output.addfile(member, io.BytesIO(data))


def check_archive(archive: Path, top: str, files: Files) -> None:
    # Check members before extraction so duplicates cannot hide a wrong file.
    expected = {f"{top}/{path}": value for path, value in files.items()}
    directories = {
        str(parent) for name in expected for parent in Path(name).parents if parent.parts
    }
    with tarfile.open(archive, "r:xz") as source:
        for member in source:
            if member.isdir() and member.name in directories and member.mode == 0o755:
                directories.remove(member.name)
                continue
            if member.name not in expected:
                raise ValueError(f"unexpected member {member.name}")
            mode, data = expected.pop(member.name)
            if stat.S_ISLNK(mode):
                if not member.issym() or member.linkname.encode() != data:
                    raise ValueError(f"wrong link {member.name}")
            elif not member.isfile() or member.mode != stat.S_IMODE(mode):
                raise ValueError(f"wrong type or mode at {member.name}")
            else:
                body = source.extractfile(member)
                if body is None or member.size != len(data) or body.read() != data:
                    raise ValueError(f"wrong content at {member.name}")
    if expected:
        raise ValueError(f"missing {next(iter(expected))}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("stage", "verify", "pack", "check-archive"))
    parser.add_argument("revision", help="full product commit ID")
    parser.add_argument("prefix", type=Path, help="staging directory or extracted archive root")
    parser.add_argument("--target")
    parser.add_argument("--archive", type=Path)
    args = parser.parse_args()
    prefix = args.prefix.resolve()
    if args.action in ("pack", "check-archive"):
        if not args.target or not args.archive:
            parser.error("product archives require --target and --archive")
        archive = args.archive
        top = archive.name.removesuffix(".tar.xz")
        if not re.fullmatch(r"ravel-v[0-9]+\.[0-9]+\.[0-9]+-" + re.escape(args.target), top):
            parser.error("archive name does not match the release target")
        files = product(args.revision, prefix, args.target)
        if args.action == "pack":
            partial = archive.with_suffix(".partial")
            write_archive(partial, top, files, args.revision)
            check_archive(partial, top, files)
            partial.replace(archive)
        else:
            check_archive(archive, top, files)
        print(f"verified {len(files)} entries in {top} at {args.revision}")
        return
    files = payload(args.revision)
    if args.action == "stage":
        stage(prefix, files)
    verify(prefix, files)
    print(f"verified {len(files)} payload entries at {args.revision}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, tarfile.TarError, subprocess.CalledProcessError) as error:
        sys.exit(f"release-payload: {error}")
