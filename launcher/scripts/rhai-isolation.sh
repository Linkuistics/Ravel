#!/usr/bin/env bash
# The isolation check of the Rhai module (`docs/specs/configuration-evaluation.md`,
# *The configuration languages*).
#
# Usage: rhai-isolation.sh [--quiet] [ROOT]
#
# --quiet prints the failures and the summary, but not the list.
#
# ROOT is the launcher directory, by default the parent of this script. The
# check reads each file that Git lists under ROOT, tracked or untracked but not
# ignored. A file names Rhai when its path or its content holds "rhai" in any
# case. The check lists each file outside the Rhai module that names Rhai, with
# its class:
#
#   registry       crates/ravel/src/languages.rs
#   documentation  docs/, README.md and CONTEXT.md
#   changelog      CHANGELOG.md
#   pending        a file in scripts/rhai-isolation.pending
#
# Any other file outside the module that names Rhai fails the check, with two
# exceptions for the lines of the module in shared files:
#
# - A shared manifest in MANIFESTS below keeps each line of the module between
#   a "# rhai-module: begin" line and a "# rhai-module: end" line. A later
#   removal deletes each region with its two marks.
# - Cargo.lock names Rhai only in the package entries of the Rhai crates and in
#   the dependency entries that name them. Cargo writes those lines from the
#   manifests, so a later removal regenerates the lock.
#
# The positive control is the module itself. Each pattern of
# scripts/rhai-module.paths must match a file, and the content of a file of the
# module must name Rhai. A scan that cannot see the module fails the control.
set -euo pipefail
IFS=$'\n\t'

quiet=0
if [[ "${1:-}" == --quiet ]]; then
  quiet=1
  shift
fi
root="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cd "$root"

readonly MODULE_PATHS=scripts/rhai-module.paths
readonly PENDING=scripts/rhai-isolation.pending
readonly REGISTRY=crates/ravel/src/languages.rs
readonly MANIFESTS=(Cargo.toml crates/ravel/Cargo.toml about.toml Taskfile.yml .config/nextest.toml)
readonly BEGIN='# rhai-module: begin'
readonly END='# rhai-module: end'

failures=0
fail() {
  printf 'rhai-isolation: FAIL: %s\n' "$1" >&2
  failures=$((failures + 1))
}

# Each non-empty line of FILE that is no comment.
entries() {
  local line
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -z "$line" || "$line" == \#* ]] && continue
    printf '%s\n' "$line"
  done <"$1"
}

[[ -f "$MODULE_PATHS" ]] || {
  printf 'rhai-isolation: FAIL: %s is missing, so the module is unknown\n' "$MODULE_PATHS" >&2
  exit 1
}
mapfile -t patterns < <(entries "$MODULE_PATHS")
pending=()
[[ -f "$PENDING" ]] && mapfile -t pending < <(entries "$PENDING")

mapfile -d '' -t files < <(git ls-files -z --cached --others --exclude-standard --deduplicate)
declare -A present=()
for file in "${files[@]}"; do
  [[ -f "$file" ]] && present["$file"]=1
done

# The files whose content names Rhai. `-a` reads a binary file as text, so an
# image or an archive cannot hide a reference. BSD grep reads `-Z` as
# "decompress", so the null separator takes its long name.
declare -A content=()
if ((${#present[@]} > 0)); then
  while IFS= read -r -d '' file; do
    content["$file"]=1
  done < <(printf '%s\0' "${!present[@]}" | xargs -0 grep -l --null -i -a rhai -- || true)
fi

declare -A matched=()
in_module() {
  local pattern
  for pattern in "${patterns[@]}"; do
    # shellcheck disable=SC2053 # The pattern is a glob on purpose.
    if [[ "$1" == $pattern ]]; then
      matched["$pattern"]=1
      return 0
    fi
  done
  return 1
}

is_pending() {
  local entry
  for entry in "${pending[@]}"; do
    [[ "$entry" == "$1" ]] && return 0
  done
  return 1
}

is_manifest() {
  local manifest
  for manifest in "${MANIFESTS[@]}"; do
    [[ "$manifest" == "$1" ]] && return 0
  done
  return 1
}

# Each line of a shared manifest that names Rhai lies in a region of the module.
check_manifest() {
  local file="$1" number=0 open=0 line
  while IFS= read -r line || [[ -n "$line" ]]; do
    number=$((number + 1))
    local bare="${line#"${line%%[![:space:]]*}"}"
    if [[ "$bare" == "$BEGIN"* ]]; then
      ((open)) && fail "$file:$number opens a region inside a region"
      open=1
    elif [[ "$bare" == "$END"* ]]; then
      ((open)) || fail "$file:$number closes no region"
      open=0
    elif ((!open)) && [[ "${line,,}" == *rhai* ]]; then
      fail "$file:$number names Rhai outside a region of the module: $line"
    fi
  done <"$file"
  ((open)) && fail "$file ends inside a region of the module"
  return 0
}

# Each line of Cargo.lock that names Rhai is the name of a Rhai crate's package
# entry, or a dependency entry that names a Rhai crate.
check_lock() {
  local number=0 line
  while IFS= read -r line || [[ -n "$line" ]]; do
    number=$((number + 1))
    [[ "${line,,}" == *rhai* ]] || continue
    [[ "$line" =~ ^name\ =\ \"rhai[a-z_-]*\"$ ]] && continue
    [[ "$line" =~ ^\ \"rhai[a-z_-]*(\ [^\"]+)?\",?$ ]] && continue
    fail "Cargo.lock:$number names Rhai outside a Rhai crate entry: $line"
  done <Cargo.lock
  return 0
}

module_hits=0
listed=0
pending_hits=0
mapfile -t sorted < <(printf '%s\n' "${!present[@]}" | LC_ALL=C sort)
for file in "${sorted[@]}"; do
  names=0
  [[ "${file,,}" == *rhai* || -n "${content[$file]:-}" ]] && names=1
  if in_module "$file"; then
    # The control counts content only, so it also fails when the content scan
    # is blind.
    [[ -n "${content[$file]:-}" ]] && module_hits=$((module_hits + 1))
    continue
  fi
  if ((!names)); then
    is_pending "$file" && fail "$file names no Rhai: remove it from $PENDING"
    continue
  fi
  class=
  case "$file" in
    "$REGISTRY") class=registry ;;
    docs/* | README.md | CONTEXT.md) class=documentation ;;
    CHANGELOG.md) class=changelog ;;
    Cargo.lock)
      check_lock
      continue
      ;;
    *)
      if is_manifest "$file"; then
        check_manifest "$file"
        continue
      fi
      if is_pending "$file"; then
        class=pending
        pending_hits=$((pending_hits + 1))
      fi
      ;;
  esac
  if [[ -z "$class" ]]; then
    fail "$file names Rhai outside the Rhai module"
    continue
  fi
  ((quiet)) || printf '%-14s %s\n' "$class" "$file"
  listed=$((listed + 1))
done

for entry in "${pending[@]}"; do
  [[ -n "${present[$entry]:-}" ]] || fail "$PENDING lists $entry, which is no file"
done
for pattern in "${patterns[@]}"; do
  [[ -n "${matched[$pattern]:-}" ]] ||
    fail "positive control: the module pattern $pattern matches no file"
done
((module_hits > 0)) || fail "positive control: the scan found no file of the module that names Rhai"

if ((failures > 0)); then
  printf 'rhai-isolation: %d failures\n' "$failures" >&2
  exit 1
fi
printf 'rhai-isolation: passed: the content of %d files of the module names Rhai, and %d files outside it are listed (%d pending)\n' \
  "$module_hits" "$listed" "$pending_hits"
