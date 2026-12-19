#!/usr/bin/env bash
# A component must not acquire its own publication path again.
set -euo pipefail
IFS=$'\n\t'
cd "$(dirname "${BASH_SOURCE[0]}")/.."

tasks="$(task --list-all --json)"
jq -e '
  [.tasks[].name] as $names |
  ($names | index("check:packs")) != null and
  ($names | any(test("^release(:(patch|minor|major|archives|notes))?$|^owner:candidate-keg$|^promotion:rehearsal$")) | not)
' <<<"$tasks" >/dev/null || {
  echo 'The Looper must check its packs without cutting or staging a separate release' >&2
  exit 1
}

cargo metadata --locked --no-deps --format-version 1 |
  jq -e '.packages | length > 0 and all(.[]; .metadata.release.release == false and .publish == [])' >/dev/null || {
    echo 'A Looper package allows a separate release or registry publication' >&2
    exit 1
  }

# A plausible archive name alone must not authorize extraction.
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
archive="$scratch/grove-v22.15.0-aarch64-apple-darwin.tar.xz"
printf 'changed' >"$archive"
if task release:installed ARCHIVE="$archive" RAVEL_1_1_PREFIX=- RAVEL_2_0_PREFIX=- >"$scratch/log" 2>&1 ||
  ! grep -q 'checksum mismatch' "$scratch/log"; then
  cat "$scratch/log" >&2
  echo 'Expected checksum refusal before unpacking the legacy archive' >&2
  exit 1
fi
