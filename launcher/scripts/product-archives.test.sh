#!/usr/bin/env bash
# Exercise the product manifest without cross-compiling or publishing.
set -euo pipefail
umask 022
IFS=$'\n\t'
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# shellcheck source=scripts/release-common.sh
source scripts/release-common.sh
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
revision="$(jj log --no-pager --no-graph -r @ -T commit_id)"
target="${TARGETS[0]}"
top="ravel-v2.0.0-$target"
archive="$scratch/$top.tar.xz"
for component in launcher looper; do
  mkdir -p "$scratch/$component/target/$target/release" "$scratch/$component/target/notices"
done
for command in ravel grove grove-llm; do
  component=looper
  notice="$command.md"
  if [[ "$command" == ravel ]]; then
    component=launcher
    notice=THIRD-PARTY-NOTICES.md
  fi
  printf 'binary %s\n' "$command" >"$scratch/$component/target/$target/release/$command"
  chmod 755 "$scratch/$component/target/$target/release/$command"
  printf 'notice %s\n' "$command" >"$scratch/$component/target/notices/$notice"
done
product() {
  python3 -I scripts/release-payload.py "$1" "$revision" "$scratch" --target "$target" --archive "$archive"
}
product pack
product check-archive
mkdir "$scratch/unpacked"
extract_exactly "$archive" "$scratch/unpacked"
prefix="$scratch/unpacked/$top"
python3 -I scripts/release-payload.py verify "$revision" "$prefix"
# The floor's tar warns for each file if the writer leaves the epoch default.
[[ "$(stat -f %m "$prefix/bin/ravel")" == "$(git show -s --format=%ct "$revision")" ]]
for command in ravel grove grove-llm; do
  [[ -x "$prefix/bin/$command" ]]
done
notices=share/ravel/notices
cmp ../looper/LICENSE "$prefix/$notices/looper-LICENSE"
cmp ../skills/process/LICENSE "$prefix/$notices/skills-process-LICENSE"
cmp crates/ravel/examples/static.lua "$prefix/share/ravel/examples/static.lua"
for command in grove grove-llm; do
  cmp "$scratch/looper/target/notices/$command.md" "$prefix/$notices/$command.md"
done

refuse() {
  if "$@" >"$scratch/refusal" 2>&1; then
    echo "accepted invalid product: $*" >&2
    exit 1
  fi
  grep -Eq 'wrong|unexpected|missing|mismatch' "$scratch/refusal" || { cat "$scratch/refusal" >&2; exit 1; }
}
record_archives "$scratch" "$revision" "$archive"
assert_product_archive "$archive" "$revision"
refuse assert_product_archive "$archive" "0000000000000000000000000000000000000000"
printf 'changed\n' >>"$archive"
refuse assert_product_archive "$archive" "$revision"

for path in bin/grove bin/grove-llm "$notices/grove.md" "$notices/looper-LICENSE" \
  share/ravel/examples/static.lua libexec/ravel-policy/README.md share/ravel/skills/process \
  libexec/skill-sources/design/PROVENANCE.md libexec/extra; do
  if [[ -e "$prefix/$path" ]]; then mv "$prefix/$path" "$scratch/original"; fi
  printf 'replacement\n' >"$prefix/$path"
  if [[ "$path" == bin/* ]]; then chmod 755 "$prefix/$path"; fi
  pack_archive "$scratch/unpacked" "$top" "$archive"
  refuse product check-archive
  grep -Fq "$top/$path" "$scratch/refusal" || { cat "$scratch/refusal" >&2; exit 1; }
  rm "$prefix/$path"
  if [[ -e "$scratch/original" || -L "$scratch/original" ]]; then mv "$scratch/original" "$prefix/$path"; fi
done
pack_archive "$scratch/unpacked" "$top" "$archive"
product check-archive
chmod 644 "$prefix/bin/grove"
pack_archive "$scratch/unpacked" "$top" "$archive"
refuse product check-archive
echo 'product archive controls passed'
