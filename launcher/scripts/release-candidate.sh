#!/usr/bin/env bash
# Build a 2.1.0 rehearsal in an isolated repository without a tag or remote.
set -euo pipefail
IFS=$'\n\t'
cd "$(dirname "${BASH_SOURCE[0]}")/.."
root="$PWD"
mkdir -p target
work="$(mktemp -d "$root/target/candidate.XXXXXX")"
revision="$(jj log --no-pager --no-graph -r @ -T commit_id)"
echo "release-candidate: exporting $revision to $work"
jj git init --colocate "$work"
git -C .. --no-replace-objects archive "$revision" -- launcher looper skills mise.toml | tar -xf - -C "$work"
# Trust only this private export of the workspace's own pinned tool files.
export MISE_TRUSTED_CONFIG_PATHS="$work"
cd "$work/launcher"
grep -qx 'version = "2.0.0"' Cargo.toml
sed -i.bak 's/^version = "2.0.0"$/version = "2.1.0"/' Cargo.toml
rm Cargo.toml.bak
cargo metadata --offline --format-version 1 >/dev/null
mkdir -p target/tools
cp -R "$root/target/tools/cargo-about" target/tools/
if [[ -d "$root/target/qemu-user" ]]; then cp -R "$root/target/qemu-user" target/; fi
jj --config snapshot.max-new-file-size=0 describe -m "Private candidate for $revision"
jj new
candidate="$(jj log --no-pager --no-graph -r @ -T commit_id)"
# Reject a lost tracked file or an unrelated Cargo.lock change in the export.
git -C "$root/.." ls-tree -r "$revision" -- launcher looper skills mise.toml >target/original
git -C .. ls-tree -r "$candidate" >target/exported
diff -u <(grep -v 'launcher/Cargo\.\(toml\|lock\)$' target/original) \
  <(grep -v 'launcher/Cargo\.\(toml\|lock\)$' target/exported)
git -C "$root/.." show "$revision:launcher/Cargo.toml" |
  sed 's/^version = "2.0.0"$/version = "2.1.0"/' | cmp - Cargo.toml
git -C "$root/.." show "$revision:launcher/Cargo.lock" |
  sed -E '/^name = "(keyed-launch|ravel)"$/ { n; s/^version = "2.0.0"$/version = "2.1.0"/; }' |
  cmp - Cargo.lock
task release:smoke
bash scripts/release-formula.sh target/archives unversioned
[[ "$(head -1 target/archives/archive-checksums)" == "$candidate" ]]
echo "release-candidate: $work/launcher/target/archives"
