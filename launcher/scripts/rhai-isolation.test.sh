#!/usr/bin/env bash
# Test scripts/rhai-isolation.sh against scratch trees. The clean tree passes
# and lists exactly the allowed classes. Each broken tree fails with the reason
# that names the break, so a check that read clean for every tree fails here.
# Among the broken trees are the positive controls: a module that the scan
# cannot see, and a content scan that is blind.
set -euo pipefail
IFS=$'\n\t'
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
check="$root/scripts/rhai-isolation.sh"
work="$(mktemp -d "${TMPDIR:-/tmp}/rhai-isolation-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
fail() { printf 'rhai-isolation.test: %s\n' "$*" >&2; exit 1; }

put() {
  mkdir -p "$(dirname "$1")"
  printf '%s\n' "$2" >"$1"
}

# tree NAME: a fresh copy of the clean tree, as an untracked Git work tree.
tree() {
  local dir="$work/$1"
  mkdir -p "$dir"
  (
    cd "$dir"
    git init -q .
    put scripts/rhai-module.paths $'# The module.\ncrates/ravel/src/rhai_worker/*\nscripts/rhai-*'
    put scripts/rhai-isolation.pending $'# Pending.\ncrates/ravel/tests/mixed.rs'
    put crates/ravel/src/rhai_worker/mod.rs '//! The Rhai worker.'
    put crates/ravel/src/languages.rs 'pub mod rhai_worker;'
    put crates/ravel/src/main.rs 'fn main() {}'
    put crates/ravel/tests/mixed.rs '// A Rhai case.'
    put docs/specs/rhai.md 'Rhai.'
    put README.md 'Rhai and Lua.'
    put CHANGELOG.md '- Rhai keeps its behaviour.'
    put Cargo.toml $'[workspace]\n# rhai-module: begin\n[profile.dev.package.rhai]\nopt-level = 3\n# rhai-module: end'
    put Cargo.lock $'[[package]]\nname = "ravel"\ndependencies = [\n "rhai",\n]\n\n[[package]]\nname = "rhai"\nversion = "1.27.0"\ndependencies = [\n "rhai_codegen",\n]\n\n[[package]]\nname = "rhai_codegen"\nversion = "3.3.0"'
  )
  printf '%s' "$dir"
}

passes() {
  local out
  out="$(bash "$check" "$1" 2>&1)" || fail "$(basename "$1") failed: $out"
  printf '%s' "$out"
}

# fails TREE REASON: the check fails, and its diagnostics hold REASON.
fails() {
  local out
  if out="$(bash "$check" "$1" 2>&1)"; then
    fail "$(basename "$1") passed: $out"
  fi
  [[ "$out" == *"$2"* ]] || fail "$(basename "$1") failed without \"$2\": $out"
}

clean="$(tree clean)"
listing="$(passes "$clean")"
expected=$'pending        crates/ravel/tests/mixed.rs\nregistry       crates/ravel/src/languages.rs\nchangelog      CHANGELOG.md\ndocumentation  README.md\ndocumentation  docs/specs/rhai.md'
[[ "$(grep -v '^rhai-isolation:' <<<"$listing" | LC_ALL=C sort)" == "$(LC_ALL=C sort <<<"$expected")" ]] ||
  fail "the clean tree listed the wrong files: $listing"
[[ "$listing" == *'the content of 2 files of the module names Rhai'* ]] ||
  fail "the clean tree counted the module wrongly: $listing"
quiet="$(bash "$check" --quiet "$clean")"
[[ "$quiet" == rhai-isolation:\ passed:* && "$quiet" != *$'\n'* ]] || fail "--quiet printed more than the summary: $quiet"

broken=0
t="$(tree shared-content)"
put "$t/crates/ravel/src/main.rs" '// The Rhai worker starts here.'
fails "$t" 'crates/ravel/src/main.rs names Rhai outside the Rhai module'
broken=$((broken + 1))

t="$(tree upper-case)"
put "$t/crates/ravel/src/main.rs" 'const RHAI: u8 = 0;'
fails "$t" 'crates/ravel/src/main.rs names Rhai outside the Rhai module'
broken=$((broken + 1))

t="$(tree shared-path)"
put "$t/crates/ravel/src/rhai_helper.rs" 'fn helper() {}'
fails "$t" 'crates/ravel/src/rhai_helper.rs names Rhai outside the Rhai module'
broken=$((broken + 1))

t="$(tree binary)"
printf 'PNG\0\0rhai\0' >"$t/crates/ravel/logo.png"
fails "$t" 'crates/ravel/logo.png names Rhai outside the Rhai module'
broken=$((broken + 1))

t="$(tree manifest-line)"
printf 'rhai = "1"\n' >>"$t/Cargo.toml"
fails "$t" 'Cargo.toml:6 names Rhai outside a region of the module'
broken=$((broken + 1))

t="$(tree open-region)"
printf '# rhai-module: begin\n' >>"$t/Cargo.toml"
fails "$t" 'Cargo.toml ends inside a region of the module'
broken=$((broken + 1))

t="$(tree region-in-source)"
put "$t/crates/ravel/src/main.rs" $'# rhai-module: begin\n// Rhai\n# rhai-module: end'
fails "$t" 'crates/ravel/src/main.rs names Rhai outside the Rhai module'
broken=$((broken + 1))

t="$(tree lock-line)"
printf '\n# rhai is pinned\n' >>"$t/Cargo.lock"
fails "$t" 'Cargo.lock:18 names Rhai outside a Rhai crate entry'
broken=$((broken + 1))

t="$(tree pending-clean)"
put "$t/crates/ravel/tests/mixed.rs" '// A Lua case.'
fails "$t" 'crates/ravel/tests/mixed.rs names no Rhai: remove it'
broken=$((broken + 1))

t="$(tree pending-missing)"
printf 'crates/ravel/tests/gone.rs\n' >>"$t/scripts/rhai-isolation.pending"
fails "$t" 'lists crates/ravel/tests/gone.rs, which is no file'
broken=$((broken + 1))

# The positive controls. A module that the scan cannot see fails the check.
t="$(tree module-ignored)"
printf 'crates/ravel/src/rhai_worker/\n' >"$t/.gitignore"
fails "$t" 'positive control: the module pattern crates/ravel/src/rhai_worker/* matches no file'
broken=$((broken + 1))

t="$(tree module-deleted)"
rm -r "$t/crates/ravel/src/rhai_worker"
fails "$t" 'positive control: the module pattern crates/ravel/src/rhai_worker/* matches no file'
broken=$((broken + 1))

# A blind content scan fails the check. The fake grep on PATH finds nothing,
# as a wrong flag would.
mkdir -p "$work/blind-bin"
printf '#!/bin/sh\nexit 1\n' >"$work/blind-bin/grep"
chmod +x "$work/blind-bin/grep"
t="$(tree module-blind)"
if out="$(PATH="$work/blind-bin:$PATH" bash "$check" "$t" 2>&1)"; then
  fail "module-blind passed: $out"
fi
[[ "$out" == *'positive control: the scan found no file of the module that names Rhai'* ]] ||
  fail "module-blind failed without the control: $out"
broken=$((broken + 1))

t="$(tree module-list-missing)"
rm "$t/scripts/rhai-module.paths"
fails "$t" 'scripts/rhai-module.paths is missing'
broken=$((broken + 1))

printf 'rhai-isolation.test: the clean tree passed with its list, and %d broken trees failed\n' "$broken"
