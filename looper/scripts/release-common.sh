#!/usr/bin/env bash
# Read-only compatibility checks. The final standalone Grove formula, kept
# as a test fixture, pins the bytes of each archive, including its six sources.
# shellcheck disable=SC2034
TARGETS=(
  aarch64-apple-darwin
  aarch64-unknown-linux-gnu
  x86_64-unknown-linux-gnu
)

extract_exactly() {
  local archive="$1" dir="$2" exact=()
  if tar --version 2>/dev/null | grep -q bsdtar; then
    exact=(--options '!mac-ext')
  fi
  tar -xJf "$archive" -C "$dir" ${exact[@]+"${exact[@]}"}
}

assert_archive() {
  local archive="$1" top="$2" formula expected actual
  formula="$(dirname "${BASH_SOURCE[0]}")/../testing/grove-22.15.0/grove.rb"
  expected="$(awk -v name="/$top.tar.xz\"" '$1 == "url" && index($2, name) { getline; gsub(/"/, "", $2); print $2 }' "$formula")" || return 1
  [[ "$expected" =~ ^[a-f0-9]{64}$ ]] || {
    echo "Expected a published Grove 22.15.0 archive, got $top" >&2
    return 1
  }
  actual="$(shasum -a 256 <"$archive")" || return 1
  [[ "${actual%% *}" == "$expected" ]] || {
    echo "Grove 22.15.0 checksum mismatch for $archive" >&2
    return 1
  }
}
