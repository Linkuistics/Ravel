#!/usr/bin/env bash
# Test a native archive/template without changing any keg, tap or release.
#
#   release-formula.test.sh NATIVE_ARCHIVE RAVEL_1_1_PREFIX RAVEL_2_0_PREFIX OLD_GROVE_KEG \
#     RAVEL_FORMULA RAVEL_ARCHIVE TAP
#
# 1. The archive passes the manifest check, which needs the plain checkout of
#    each pack that `task check:packs` makes.
# 2. Homebrew's own install and test methods of the rendered formula run in a
#    private prefix (scripts/release-formula.test.rb). The keg holds each
#    source in libexec/skill-sources/<id>, and each share/ravel/skills/<id> is
#    a relative directory symlink to it. The formula's test resolves the keg's
#    six skill sources through a private copy of the 2.0 build, with no
#    settings.
# 3. Each regular file of a private source stays a regular file with the Git
#    mode of the manifest. Ravel reads each source through its public alias,
#    and each originPath is the private source. Each resourceDigest equals
#    that of the plain checkout of the same commit: the pack's checkout under
#    target/external-packs, and for core a plain checkout of HEAD. Core's
#    working files must therefore equal HEAD.
#    Each marketplace file at the keg root names a plugin inside the private
#    communication source, through no symlink, and `claude plugin validate` accepts
#    the keg.
# 4. scripts/grove-tap-states.sh installs and upgrades that keg in a private
#    Homebrew-shaped prefix at each tap state A to D of the coordinated
#    release. OLD_GROVE_KEG is the published Grove of states A and B.
# 5. scripts/shared-directory-seam.sh links the formula's actual output with
#    Homebrew's own linker into private prefixes, beside Ravel's keg and the
#    skill formulae of the tap working copy TAP. Each Grove source must keep
#    the digest and roots of its plain checkout. RAVEL_FORMULA is Ravel's
#    formula or its template, and RAVEL_ARCHIVE is the Ravel archive that it
#    installs. "Shared default directory acceptance" of
#    docs/specs/codex-skill-provisioning.md owns the cases.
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
# Tests never fetch a formula URL. Checksum placeholders are valid fixture
# values; the production release build renders all three real archive hashes.
sha="$(shasum -a 256 "$archive" | cut -d' ' -f1)"
sed -e "s/@VERSION@/$version/g" -e "s/@SHA_[A-Z0-9_]*@/$sha/g" \
  "$root/scripts/templates/grove.rb.tmpl" >"$scratch/grove.rb"
HOMEBREW_NO_AUTO_UPDATE=1 brew ruby "$root/scripts/release-formula.test.rb" \
  "$scratch/grove.rb" "$scratch/$top" "$scratch/prefix" "$scratch/test" "$ravel_1_1" "$ravel_2_0"
keg="$scratch/prefix"

# Homebrew moves each file into the keg, so each keeps the mode of the archive.
# The manifest names the archive path, and the keg holds that file in the
# private source.
while IFS=$'\t' read -r mode entry; do
  installed="$KEG_SKILL_SOURCES/${entry#"$ARCHIVE_SKILLS"/}"
  [[ "$(git_mode "$keg/$installed")" == "$mode" ]] ||
    fail "the keg's $installed has Git mode $(git_mode "$keg/$installed"), not $mode"
done < <(skills_manifest)
echo "release-formula: every installed skill file in $KEG_SKILL_SOURCES keeps the Git mode of the manifest"

# The marketplace files at the keg root name a plugin root inside the keg's
# private communication source, through no symlink, so neither traverses the public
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
        if not root.startswith(os.path.join(keg, private, "communication") + os.sep) or os.path.realpath(root) != root:
            print(f"{marketplace}: {plugin['name']} at {root} is not in the private communication source", file=sys.stderr)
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

# The plain checkout of the skill sources: HEAD of the Ravel repository. A
# working copy whose skill sources differ from HEAD has no such commit.
sources="$(each_skill_source)" || fail 'the skill sources cannot be listed; see above'
head="$(pack_git -C "$ARCHIVE_SOURCE_REPO" rev-parse HEAD)" || fail 'the Ravel repository has no Git HEAD'
while IFS=$'\t' read -r _ _ path; do
  if ! pack_git -C "$ARCHIVE_SOURCE_REPO" diff --quiet "$head" -- "$path" ||
    [[ -n "$(pack_git -C "$ARCHIVE_SOURCE_REPO" ls-files --others --exclude-standard -- "$path")" ]]; then
    fail "$path differs from HEAD ($head), so it has no plain checkout of the same commit; make it a commit first (with jj, 'jj new')"
  fi
done <<<"$sources"
pack_checkout "$scratch/source-checkout" "$ARCHIVE_SOURCE_REPO" "$head" || fail "cannot check out $head"

# Settings that name each plain checkout as a local source, with the roots
# that it holds. Ravel's digest covers the source's content, not its path, ID
# or roots.
mkdir -p "$scratch/reference-home/.config/ravel"
while IFS=$'\t' read -r id _ path; do
  printf '%s\t%s\n' "$id" "$scratch/source-checkout/$path"
done <<<"$sources" | python3 -I -c '
import json, os, sys
sources = []
for line in sys.stdin.read().splitlines():
    source_id, path = line.split("\t")
    roots = [root for root in ("skills", "craft") if os.path.isdir(os.path.join(path, root))]
    sources.append({"id": source_id, "type": "local", "path": path, "roots": roots})
print(json.dumps({"skills": {"schemaVersion": 1, "sources": sources}}))
' >"$scratch/reference-home/.config/ravel/settings.json"
resolve_sources "$ravel_2_0" "$scratch/reference-home" | LC_ALL=C sort >"$scratch/reference"
cut -f1,2 "$scratch/reference" >"$scratch/reference-digests"
# The seam's accepted values: ID, digest and roots of each plain checkout.
cut -f1,2,4 "$scratch/reference" >"$scratch/accepted"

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
  fail "a keg source's resourceDigest differs from that of its plain checkout; see the diff above"
fi
while IFS=$'\t' read -r id digest; do
  echo "release-formula: $id $digest equals its plain checkout"
done <"$scratch/keg-digests"

bash "$root/scripts/grove-tap-states.sh" "$old_keg" "$keg" "$version" "${ravel_1_1%/bin/ravel}" \
  "${ravel_2_0%/bin/ravel}" "$scratch/reference-digests"

# 5. The shared default directory seam, with the formula that the steps above
# rendered and the archive that it installs.
bash "$root/scripts/shared-directory-seam.sh" --ravel-formula "$seam_ravel_formula" \
  --ravel-archive "$seam_ravel_archive" --subject "grove=$scratch/grove.rb" --archive "grove=$archive" \
  --accepted "grove=$scratch/accepted" --tap "$seam_tap" --tap-subjects ||
  fail 'the shared default directory seam failed; see its record above'
