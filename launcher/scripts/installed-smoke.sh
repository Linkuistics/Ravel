#!/usr/bin/env bash
# Exercise an installation alone, also under bash 3.2 and the Linux floors.
#
#   installed-smoke.sh PREFIX VERSION
#
# A language module adds its own installed cases in a file beside this one,
# named <module>-installed-cases.sh. This script runs each such file once for
# each front, after the shared cases, as
#
#   bash CASES PREFIX FRONT DIR LABEL
#
# with the PATH of system utilities below. DIR holds bin/my-agent-wrapper,
# cwd/.ravel-choice and an empty tmp/. The name pattern selects the files, so
# this script names no configuration language, as the release scripts do with
# the examples directory (docs/specs/configuration-evaluation.md, "Installed
# layout and delivery"). scripts/release-smoke.sh copies the same files beside
# this one.
set -euo pipefail
IFS=$'\n\t'
fail() { echo "installed-smoke: $*" >&2; exit 1; }
[[ $# == 2 ]] || fail 'usage: installed-smoke.sh PREFIX VERSION'
prefix="$(cd "$1" && pwd -P)"
version="$2"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cases=()
for file in "$here"/*-installed-cases.sh; do
  [[ -f "$file" ]] && cases+=("$file")
done
work="$(mktemp -d)"
# shellcheck disable=SC2064 # remove precisely the owned directory
trap "rm -rf '$work'" EXIT
work="$(cd "$work" && pwd -P)"
# Select only system utilities, so installed execution has no development runtime.
tools="$work/tools"
mkdir -p "$tools"
for utility in cat chmod cmp cp dirname env grep ln ls mkdir rm; do
  resolved="$(PATH=/usr/bin:/bin command -v "$utility")" || fail "missing system utility $utility"
  ln -s "$resolved" "$tools/$utility"
done
export PATH="$tools"
for runtime in lua bun node grove grove-llm harness-dispatch; do
  ! command -v "$runtime" >/dev/null 2>&1 || fail "isolated PATH contains $runtime"
done
[[ ! -e "$prefix/libexec/ravel" ]] || fail 'retired libexec/ravel is installed'
# Only a Homebrew formula knows its prefix and writes the installation record
# (docs/specs/skill-discovery.md). An archive or install.sh writes none.
[[ ! -e "$prefix/share/ravel/installation.json" && ! -L "$prefix/share/ravel/installation.json" ]] ||
  fail 'an archive or script installation holds share/ravel/installation.json'
for asset in examples/static.lua examples/sample.lua examples/llm.lua notices/THIRD-PARTY-NOTICES.md; do
  [[ -s "$prefix/share/ravel/$asset" && ! -x "$prefix/share/ravel/$asset" ]] || fail "missing or executable installed $asset"
done
# A relative link from a different prefix, as a package manager links a keg.
mkdir -p "$work/linked/bin"
up=""; directory="$work/linked/bin"
while [[ "$directory" != / ]]; do up="../$up"; directory="$(dirname "$directory")"; done
ln -s "$up${prefix#/}/bin/ravel" "$work/linked/bin/ravel"
for label in direct symlink; do
  front="$prefix/bin/ravel"
  [[ "$label" == direct ]] || front="$work/linked/bin/ravel"
  [[ "$("$front" --version)" == "ravel $version" ]] || fail "$label version mismatch"
  dir="$work/$label"
  mkdir -p "$dir/home/.config/ravel" "$dir/cwd" "$dir/tmp" "$dir/bin"
  # Publish the last argument and keep the child's stdout off the result stream.
  # shellcheck disable=SC2016 # fixture expansions happen in the managed child
  printf '%s\n' '#!/bin/sh' 'for prompt in "$@"; do :; done' \
    'printf "fixture stdout\n"' 'exec "$SMOKE_FRONT" end-session -- "$prompt"' >"$dir/bin/my-agent-wrapper"
  chmod +x "$dir/bin/my-agent-wrapper"
  # The default entry requires the copy of static.lua beside it.
  cp "$prefix/share/ravel/examples/sample.lua" "$dir/home/.config/ravel/config.lua"
  cp "$prefix/share/ravel/examples/static.lua" "$dir/home/.config/ravel/static.lua"
  printf 'careful\n' >"$dir/cwd/.ravel-choice"
  for result in 'exact result' '' $'first\nsecond\n' '--help'; do
    printf '%s' "$result" >"$dir/expected"
    (cd "$dir/cwd" && env -i HOME="$dir/home" TMPDIR="$dir/tmp" \
      PATH="$dir/bin:$tools" SMOKE_FRONT="$front" \
      "$front" start-session --kind feature --prompt "$result" --json) \
      >"$dir/result" 2>"$dir/diagnostics" || fail "$label routed sample failed: $(cat "$dir/diagnostics")"
    cmp -s "$dir/expected" "$dir/result" || fail "$label changed the result"
    grep -Fq '"reason":"careful choice"' "$dir/diagnostics" || fail "$label did not use the required example and choice"
    grep -Fq '"language":"lua"' "$dir/diagnostics" || fail "$label did not evaluate the default Lua entry"
    grep -Fq 'fixture stdout' "$dir/diagnostics" || fail "$label lost child output"
    [[ -z "$(ls -A "$dir/tmp")" ]] || fail "$label left temporary session resources"
  done
  # The installed Lua examples run on the embedded Lua runtime alone. The
  # explicit entry stands beside the copy of static.lua that it requires.
  mkdir -p "$dir/lua"
  cp "$prefix/share/ravel/examples/sample.lua" "$dir/lua/config.lua"
  cp "$prefix/share/ravel/examples/static.lua" "$dir/lua/static.lua"
  for result in 'exact result' '' $'first\nsecond\n' '--help'; do
    printf '%s' "$result" >"$dir/expected"
    (cd "$dir/cwd" && env -i HOME="$dir/home" TMPDIR="$dir/tmp" \
      PATH="$dir/bin:$tools" SMOKE_FRONT="$front" \
      "$front" start-session --kind feature --config "$dir/lua/config.lua" --prompt "$result" --json) \
      >"$dir/result" 2>"$dir/diagnostics" || fail "$label routed Lua sample failed: $(cat "$dir/diagnostics")"
    cmp -s "$dir/expected" "$dir/result" || fail "$label changed the Lua result"
    grep -Fq '"reason":"careful choice"' "$dir/diagnostics" || fail "$label did not use the required Lua example and choice"
    grep -Fq '"language":"lua"' "$dir/diagnostics" || fail "$label did not evaluate Lua"
    [[ -z "$(ls -A "$dir/tmp")" ]] || fail "$label left temporary Lua session resources"
  done
  # Measured reads, relative modules and params need only installed Ravel.
  mkdir -p "$dir/policy"
  printf 'measured' >"$dir/cwd/context.txt"
  cat >"$dir/policy/helper.lua" <<'LUA'
return { SUFFIX = "relative" }
LUA
  cat >"$dir/policy/policy.lua" <<'LUA'
local helper = require "helper"
return {
  contract = 1,
  version = "installed-lua",
  load_context = function(request)
    local read = ravel.read_text("context.txt", 4096)
    return { schemaVersion = 1, facts = { text = read.text }, sources = { read.source } }
  end,
  kinds = {
    check = function(request, context)
      if #context.measured ~= 1 or context.facts.text ~= "measured" or request.params.mode ~= "exact" then
        error("inputs changed")
      end
      -- _VERSION names the runtime that evaluates, which must be the
      -- embedded Lua 5.5 wherever another Lua is installed.
      return { program = request.params.fixture, args = { helper.SUFFIX .. "|" .. _VERSION .. "|" .. ravel.prompt },
        provider = "fixture", model = "fixture", effort = "high", reason = "installed Lua" }
    end,
  },
}
LUA
  (cd "$dir/cwd" && env -i HOME="$dir/home" TMPDIR="$dir/tmp" PATH="$tools" SMOKE_FRONT="$front" \
    "$front" start-session --kind check --config "$dir/policy/policy.lua" --param mode=exact --param "fixture=$dir/bin/my-agent-wrapper" --prompt caller) \
    >"$dir/result" 2>"$dir/diagnostics" || fail "$label Lua context failed: $(cat "$dir/diagnostics")"
  printf 'relative|Lua 5.5|caller' | cmp -s - "$dir/result" || fail "$label installed Lua context result changed"
  # Retired formats must refuse from the installation too, before any launch.
  printf 'retired input' >"$dir/policy/policy.ts"
  status=0
  env -i HOME="$dir/home" TMPDIR="$dir/tmp" PATH="$tools" \
    "$front" start-session --kind check --config "$dir/policy/policy.ts" --prompt caller --json \
    >"$dir/refused.out" 2>"$dir/refused.err" || status=$?
  [[ "$status" == 3 && ! -s "$dir/refused.out" ]] || fail "$label accepted retired TypeScript"
  grep -Fq '"code":"config_format_retired"' "$dir/refused.err" || fail "$label wrong retired-format refusal"
  if env -i HOME="$dir/home" PATH="$tools" "$front" end-session stale >"$dir/stale.out" 2>"$dir/stale.err"; then
    fail "$label accepted missing session context"
  fi
  [[ ! -s "$dir/stale.out" ]] || fail "$label wrote a stale result"
  [[ -z "$(ls -A "$dir/tmp")" ]] || fail "$label left temporary evaluation resources"
  printf 'installed-smoke: %s Lua default entry and sample, modules/context/params, exact/empty/multiline/flag results, retired format and stale context passed\n' "$label"
  # Each language module's cases, with the bash that runs this script.
  for file in ${cases[@]+"${cases[@]}"}; do
    "$BASH" "$file" "$prefix" "$front" "$dir" "$label" || fail "$label: the cases of ${file##*/} failed"
  done
  printf 'installed-smoke: %s ran %s module case file(s):%s\n' "$label" "${#cases[@]}" "$(for file in ${cases[@]+"${cases[@]}"}; do printf ' %s' "${file##*/}"; done)"
done
