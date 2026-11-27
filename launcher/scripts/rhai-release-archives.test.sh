#!/usr/bin/env bash
# The archive contract of the Rhai module: every release archive and
# installation ships the three Rhai examples. scripts/release-archives.test.sh
# holds the shared contract and accepts these entries only as files of the
# examples directory. This test names them, so an omission fails here.
# task release:test runs it.
set -euo pipefail
IFS=$'\n\t'
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
# shellcheck source=scripts/release-common.sh
source "$repo_root/scripts/release-common.sh"
fail() {
  echo "FAIL: $*" >&2
  exit 1
}

readonly EXAMPLES=(llm.rhai sample.rhai static.rhai)

# The Rhai entries that the manifest of the checkout ROOT lacks, one per line.
missing_entries() {
  local manifest name
  manifest="$(RAVEL_RELEASE_ROOT="$1" archive_manifest)" || return 1
  for name in "${EXAMPLES[@]}"; do
    grep -Fxq -- "share/ravel/examples/$name" <<<"$manifest" || echo "share/ravel/examples/$name"
  done
}

# A copy of the examples directory and a placeholder notice under ROOT, which
# is all that the staging function reads apart from the executable.
copy_checkout() {
  mkdir -p "$1/crates/ravel" "$1/target/notices"
  cp -R "$repo_root/crates/ravel/examples" "$1/crates/ravel/examples"
  printf 'notices\n' >"$1/target/notices/THIRD-PARTY-NOTICES.md"
}

missing="$(missing_entries "$repo_root")"
[[ -z "$missing" ]] || fail "the archive manifest lacks $(tr '\n' ' ' <<<"$missing")"

# The staged installation holds each Rhai example byte for byte.
copy_checkout "$scratch/checkout"
printf 'executable\n' >"$scratch/ravel"
stage_installation "$scratch/checkout" "$scratch/ravel" "$scratch/installed"
for name in "${EXAMPLES[@]}"; do
  cmp "$repo_root/crates/ravel/examples/$name" "$scratch/installed/share/ravel/examples/$name" ||
    fail "the staged installation does not hold share/ravel/examples/$name unchanged"
done

# Positive control: a checkout without one Rhai example is seen to fail, by name.
copy_checkout "$scratch/broken"
rm "$scratch/broken/crates/ravel/examples/llm.rhai"
[[ "$(missing_entries "$scratch/broken")" == share/ravel/examples/llm.rhai ]] ||
  fail 'control: a checkout without llm.rhai did not report that entry missing'

echo 'Rhai release archive tests: all passed'
