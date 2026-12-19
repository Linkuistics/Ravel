#!/usr/bin/env bash
# Test the frozen standalone formula and native archive without changing any keg, tap or release.
#
#   release-formula.test.sh NATIVE_ARCHIVE RAVEL_1_1_PREFIX RAVEL_2_0_PREFIX OLD_GROVE_KEG \
#     RAVEL_FORMULA RAVEL_ARCHIVE TAP
#
# Exercise the final published Grove archive, including tap upgrades and
# the shared directory. Compare to the pinned archive, never a live checkout.
set -euo pipefail
IFS=$'\n\t'
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/release-common.sh
source "$root/scripts/release-common.sh"
fail() {
  echo "release-formula: $*" >&2
  exit 1
}
# The formula test checks the TypeScript set against the 1.1 prefix and the
# Rhai set against the 2.0 prefix, each named explicitly, because a build of
# Ravel's 2.0 feature line reports `ravel 1.1.0` until the cut.
[[ $# == 7 ]] || {
  echo 'usage: release-formula.test.sh NATIVE_ARCHIVE RAVEL_1_1_PREFIX RAVEL_2_0_PREFIX OLD_GROVE_KEG RAVEL_FORMULA RAVEL_ARCHIVE TAP' >&2
  exit 1
}
archive="$1"
ravel_1_1="$(cd "$2" && pwd -P)/bin/ravel"
ravel_2_0="$(cd "$3" && pwd -P)/bin/ravel"
old_keg="$(cd "$4" && pwd -P)"
seam_ravel_formula="$5"
seam_ravel_archive="$6"
seam_tap="$7"
[[ -f "$seam_ravel_formula" && -f "$seam_ravel_archive" ]] || fail 'the seam needs the Ravel formula and its archive'
[[ -d "$seam_tap/Formula" ]] || fail "$seam_tap is not a tap working copy"
[[ -x "$ravel_1_1" && -x "$ravel_2_0" ]] || fail 'each Ravel prefix needs bin/ravel'
[[ -x "${ravel_1_1%/bin/ravel}/libexec/ravel/ravel-policy" ]] || fail 'the 1.1 prefix holds no 1.x worker'
[[ ! -e "${ravel_2_0%/bin/ravel}/libexec/ravel" ]] || fail 'the 2.0 prefix holds a 1.x worker'
[[ -x "$old_keg/bin/grove" && ! -e "$old_keg/share/ravel/skills" ]] ||
  fail "$old_keg is not a Grove keg from before the keg sources"
top="$(basename "$archive" .tar.xz)"
version="${top#grove-v}"
version="${version%-aarch64-apple-darwin}"
[[ "$top" == "grove-v$version-aarch64-apple-darwin" ]] || fail 'expected native Grove archive'
assert_archive "$archive" "$top"
scratch="$(mktemp -d)"
# Ravel publishes each skill snapshot read-only.
trap 'chmod -R u+w "$scratch" 2>/dev/null; rm -rf "$scratch"' EXIT
scratch="$(cd "$scratch" && pwd -P)"
extract_exactly "$archive" "$scratch"
mkdir "$scratch/prefix" "$scratch/test" "$scratch/tmp"
cp "$root/testing/grove-22.15.0/grove.rb" "$scratch/grove.rb"
mkdir "$scratch/original"
extract_exactly "$archive" "$scratch/original"
ARCHIVE_SKILLS=share/ravel/skills
KEG_SKILL_SOURCES=libexec/skill-sources
HOMEBREW_NO_AUTO_UPDATE=1 brew ruby "$root/scripts/release-formula.test.rb" \
  "$scratch/grove.rb" "$scratch/$top" "$scratch/prefix" "$scratch/test" "$ravel_1_1" "$ravel_2_0"
keg="$scratch/prefix"

# The marketplace files at the keg root name a plugin root inside the keg's
# private writing source, through no symlink, so neither traverses the public
# alias. Each harness's plugin manifest there carries the name that the file
# lists. Claude Code validates its file against the keg, where
# the source resolves. Not --strict: the plugin has no version, by design
# (plugins/CONTEXT.md). "Hook adapters" of docs/specs/codex-skill-provisioning.md.
python3 -I - "$keg" "$KEG_SKILL_SOURCES" <<'PY' || fail 'a marketplace file of the keg names no matching plugin; see above'
import json, os, sys
keg, private = sys.argv[1:]
failed = False
for marketplace, manifest, source in (
    (".claude-plugin/marketplace.json", ".claude-plugin/plugin.json", lambda p: p["source"]),
    (".agents/plugins/marketplace.json", ".codex-plugin/plugin.json", lambda p: p["source"]["path"]),
):
    for plugin in json.load(open(os.path.join(keg, marketplace)))["plugins"]:
        root = os.path.normpath(os.path.join(keg, source(plugin)))
        path = os.path.join(root, manifest)
        name = json.load(open(path))["name"] if os.path.isfile(path) else None
        if not root.startswith(os.path.join(keg, private, "writing") + os.sep) or os.path.realpath(root) != root:
            print(f"{marketplace}: {plugin['name']} at {root} is not in the private writing source", file=sys.stderr)
            failed = True
        elif name != plugin["name"]:
            print(f"{marketplace}: {plugin['name']} at {root} has the manifest name {name!r}", file=sys.stderr)
            failed = True
        else:
            print(f"release-formula: {marketplace} lists {name} at {os.path.relpath(root, keg)}")
sys.exit(failed)
PY
command -v claude >/dev/null || fail 'claude is not on PATH; the keg marketplace check needs Claude Code'
mkdir "$scratch/claude-home"
env -u CLAUDE_CODE_PLUGIN_CACHE_DIR -u CLAUDE_CODE_PLUGIN_DIRS -u CLAUDE_CODE_PLUGIN_SEED_DIR \
  HOME="$scratch/claude-home" CLAUDE_CONFIG_DIR="$scratch/claude-home/.claude" \
  claude plugin validate "$keg" || fail "claude plugin validate refused the keg's marketplace file"

# resolve_sources RAVEL HOME: the id, resourceDigest, originPath and
# comma-separated roots of each source that RAVEL resolves in HOME,
# tab-separated, in Ravel's order.
resolve_sources() {
  env -i HOME="$2" TMPDIR="$scratch/tmp" PATH=/usr/bin:/bin "$1" skills resolve --json |
    python3 -I -c '
import json, os, sys
document = json.load(sys.stdin)
if document.get("status") != "resolved":
    sys.exit(f"the sources did not resolve: {document}")
for source in document["sources"]:
    roots = sorted(os.path.relpath(d["path"], source["snapshotRoot"])
                   for d in document["directories"] if d["source"] == source["id"])
    print("\t".join((source["id"], source["resourceDigest"], source["originPath"], ",".join(roots))))
'
}

# The formula moves the staged files. Resolve an untouched second extraction
# through a private installation record to check the installed digests.
mkdir -p "$scratch/reference/bin" "$scratch/reference/share/ravel" "$scratch/reference-home"
cp "$ravel_2_0" "$scratch/reference/bin/ravel"
printf '{"schemaVersion":1,"skillDirectory":"%s"}\n' "$scratch/original/$top/$ARCHIVE_SKILLS" \
  >"$scratch/reference/share/ravel/installation.json"
resolve_sources "$scratch/reference/bin/ravel" "$scratch/reference-home" | LC_ALL=C sort >"$scratch/reference.tsv"
cut -f1,2 "$scratch/reference.tsv" >"$scratch/reference-digests"
cut -f1,2,4 "$scratch/reference.tsv" >"$scratch/accepted"

# The keg's sources through a private copy of the 2.0 build, whose record
# names the keg's share/ravel/skills. Ravel canonicalises each public alias,
# so each originPath is the private source.
mkdir -p "$scratch/keg-ravel/bin" "$scratch/keg-ravel/share/ravel" "$scratch/keg-home"
cp "$ravel_2_0" "$scratch/keg-ravel/bin/ravel"
printf '{"schemaVersion":1,"skillDirectory":"%s"}\n' "$keg/$ARCHIVE_SKILLS" \
  >"$scratch/keg-ravel/share/ravel/installation.json"
resolve_sources "$scratch/keg-ravel/bin/ravel" "$scratch/keg-home" >"$scratch/keg-sources"
while IFS=$'\t' read -r id _ origin _; do
  [[ "$origin" == "$keg/$KEG_SKILL_SOURCES/$id" ]] ||
    fail "source $id has the originPath $origin, not its private source $keg/$KEG_SKILL_SOURCES/$id"
done <"$scratch/keg-sources"
cut -f1,2 "$scratch/keg-sources" | LC_ALL=C sort >"$scratch/keg-digests"
[[ "$(cut -f1 "$scratch/keg-digests")" == "$(cut -f1 "$scratch/reference-digests")" ]] ||
  fail "the keg's sources $(cut -f1 "$scratch/keg-digests" | tr '\n' ' ')differ from the record's $(cut -f1 "$scratch/reference-digests" | tr '\n' ' ')"
if ! diff -u "$scratch/reference-digests" "$scratch/keg-digests" >&2; then
  fail "a keg source's resourceDigest differs from that of its archive; see the diff above"
fi
while IFS=$'\t' read -r id digest; do
  echo "release-formula: $id $digest equals its archive"
done <"$scratch/keg-digests"

bash "$root/scripts/grove-tap-states.sh" "$old_keg" "$keg" "$version" "${ravel_1_1%/bin/ravel}" \
  "${ravel_2_0%/bin/ravel}" "$scratch/reference-digests"

# 5. The shared default directory seam, with the formula that the steps above
# loaded and the archive that it installs.
bash "$root/scripts/shared-directory-seam.sh" --ravel-formula "$seam_ravel_formula" \
  --ravel-archive "$seam_ravel_archive" --subject "grove=$scratch/grove.rb" --archive "grove=$archive" \
  --accepted "grove=$scratch/accepted" --tap "$seam_tap" --tap-subjects ||
  fail 'the shared default directory seam failed; see its record above'
