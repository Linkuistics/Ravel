#!/usr/bin/env bash
# The comparison of the owner's configuration (`docs/specs/configuration-evaluation.md`,
# *Test seams*): the owner's real config.rhai and its Lua translation, run
# through the real `ravel start-session` at the command-line seam.
#
# Usage: rhai-parity.sh RHAI LUA OUT
#
# RHAI and LUA are the two configuration entries. OUT is a new directory
# outside the repository, because the results describe the owner's routing.
# The script builds `target/debug/ravel` unless RHAI_PARITY_RAVEL names a
# binary.
#
# THE KINDS. The configured kinds are the union of two lists. One is each
# quoted string before `=>` in RHAI, which is how a Rhai `switch` arm names a
# kind. The other is each key of the `kinds` table that LUA returns, read
# through a probe entry that requires LUA as a module. So a kind that only one
# script routes is compared too. One kind that neither lists is the unknown
# kind.
#
# THE RUNS. Each kind runs in four working directories, the shapes of the jj
# workspace grants: no `.jj`, a primary workspace whose `.jj/repo` is a
# directory, a secondary workspace whose `.jj/repo` names the store of a main
# repository, and a `.jj/repo` that is empty. Each run has a sandbox home with
# no settings, and a private PATH whose `claude`, `codex` and `gemini` are
# fakes. A fake records each argument and then ends the session with `done`.
#
# A ROUTE TO ANOTHER PROGRAM RUNS THAT PROGRAM. A route that names an absolute
# path, or a program outside the fakes, starts it under the sandbox home with
# the comparison's prompt. The comparison then fails, because the notice
# resolves the program outside the private PATH.
#
# THE RECORD. Each run gives one record. A launch records the exit status, the
# result, the program, the arguments that the fake saw, the provider, the
# model and the effort. A refusal records the exit status and the refusal's
# code, owner's code, stage, message and remedy. The record names the sandbox
# `<sandbox>` and each entry `<config>`. It leaves out the fields that differ
# by language and not by route: the notice's language, versions, digests,
# timing and reads, the reason, and the argument list of a Lua command route,
# which the fake's record replaces.
#
# OUT receives rhai.jsonl and lua.jsonl, one record for each run, report.txt
# with MATCH or DIFF for each kind and shape, and differences.txt with both
# records of each DIFF. The script fails on a DIFF. It also fails unless the
# unknown kind refuses in both languages and at least one run launched a fake,
# because two broken runs would otherwise match.
set -euo pipefail
IFS=$'\n\t'

fail() {
  printf 'rhai-parity: %s\n' "$*" >&2
  exit 1
}

(($# == 3)) || fail 'usage: rhai-parity.sh RHAI LUA OUT'
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
for entry in "$1" "$2"; do
  [[ -f "$entry" ]] || fail "$entry is not a file"
done
rhai="$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")"
lua="$(cd "$(dirname "$2")" && pwd -P)/$(basename "$2")"
[[ "$rhai" == *.rhai ]] || fail "$rhai is not a .rhai entry"
[[ "$lua" == *.lua ]] || fail "$lua is not a .lua entry"

# OUT is new, and it lies outside the repository that holds this script.
out_parent="$(dirname "$3")"
[[ -d "$out_parent" ]] || fail "the parent of $3 does not exist"
out="$(cd "$out_parent" && pwd -P)/$(basename "$3")"
[[ ! -e "$out" && ! -L "$out" ]] || fail "$out already exists"
repository="$here"
while [[ "$repository" != / && ! -e "$repository/.jj" && ! -e "$repository/.git" ]]; do
  repository="$(dirname "$repository")"
done
[[ "$repository" != / ]] || fail "no repository holds $here"
case "$out/" in
  "$repository"/*) fail "$out lies inside the repository $repository, and the results describe the owner's routing" ;;
esac

if [[ -n "${RHAI_PARITY_RAVEL:-}" ]]; then
  ravel="$RHAI_PARITY_RAVEL"
else
  (cd "$here" && cargo build --locked --quiet -p ravel)
  ravel="$here/target/debug/ravel"
fi
[[ -x "$ravel" ]] || fail "$ravel is not an executable"

work="$(mktemp -d "${TMPDIR:-/tmp}/rhai-parity.XXXXXX")"
trap 'rm -rf "$work"' EXIT
work="$(cd "$work" && pwd -P)"
mkdir -p "$work/home" "$work/tmp" "$work/bin" "$work/record"

# The fakes record each argument in a numbered file, so that empty and
# multiline arguments survive. Keep the old executable name here so a
# configuration that still calls it reaches only the private recorder.
for program in claude codex gemini; do
  cat >"$work/bin/$program" <<FAKE
#!/bin/sh
: > '$work/record/started'
i=0
for arg in "\$@"; do
  printf '%s' "\$arg" > '$work/record/'\$i
  i=\$((i + 1))
done
exec '$ravel' end-session done
FAKE
  chmod +x "$work/bin/$program"
done

# The four shapes of a working directory.
shapes=(plain primary secondary empty-store)
mkdir -p "$work/plain" "$work/primary/.jj/repo" "$work/secondary/.jj" "$work/main/.jj/repo" "$work/empty-store/.jj"
printf '../../main/.jj/repo' >"$work/secondary/.jj/repo"
: >"$work/empty-store/.jj/repo"

# One start-session in the sandbox, from directory $1.
start() {
  local cwd="$1"
  shift
  (cd "$cwd" && env -i HOME="$work/home" TMPDIR="$work/tmp" PATH="$work/bin:/usr/bin:/bin" \
    "$ravel" start-session --json "$@")
}

# The kinds of LUA: a probe entry requires it as a module, through a link
# beside the probe, and refuses with the sorted keys of its `kinds` as the
# remedy.
mkdir "$work/kinds"
ln -s "$lua" "$work/kinds/owner.lua"
cat >"$work/kinds/probe.lua" <<'LUA'
local owner = require "owner"
local names = {}
for kind in pairs(owner.kinds) do
  names[#names + 1] = kind
end
table.sort(names)
return {
  contract = 1,
  version = "rhai-parity kinds",
  kinds = {},
  otherwise = ravel.refuse {
    code = "kinds",
    message = "the kinds of the translation",
    remedy = ravel.json_encode(ravel.array(names)),
  },
}
LUA
status=0
start "$work/plain" --kind probe --prompt probe --config "$work/kinds/probe.lua" \
  >/dev/null 2>"$work/kinds/stderr" || status=$?
((status == 3)) || fail "the probe of the kinds of $lua exited $status: $(cat "$work/kinds/stderr")"
lua_kinds="$(tail -n 1 "$work/kinds/stderr" | jq -r '.error.remedy | fromjson[]')" ||
  fail "the probe of the kinds of $lua failed: $(cat "$work/kinds/stderr")"
rhai_kinds="$(grep -oE '"[^"]+"[[:space:]]*=>' "$rhai" | sed -E 's/^"(.*)"[[:space:]]*=>$/\1/')" || true
kinds=()
while IFS= read -r kind; do
  [[ -n "$kind" ]] && kinds+=("$kind")
done < <(printf '%s\n%s\n' "$rhai_kinds" "$lua_kinds" | LC_ALL=C sort -u)
((${#kinds[@]} > 0)) || fail "neither $rhai nor $lua lists a kind"
unknown=parity-unknown-kind
while printf '%s\n' "${kinds[@]}" | grep -Fxq -- "$unknown"; do
  unknown="$unknown-x"
done

prompt=$'parity prompt\nsecond line'

# The record of one run, as one line of JSON.
record() {
  local language="$1" entry="$2" kind="$3" shape="$4" status=0 args
  rm -rf "$work/record" && mkdir "$work/record"
  start "$work/$shape" --kind "$kind" --prompt "$prompt" --config "$entry" \
    >"$work/stdout" 2>"$work/stderr" || status=$?
  args='null'
  if [[ -e "$work/record/started" ]]; then
    args="$(i=0; while [[ -e "$work/record/$i" ]]; do jq -Rs . "$work/record/$i"; i=$((i + 1)); done | jq -sc .)"
  fi
  jq -cn \
    --arg language "$language" --arg kind "$kind" --arg shape "$shape" \
    --argjson exit "$status" --rawfile stdout "$work/stdout" --rawfile stderr "$work/stderr" \
    --argjson args "$args" --arg sandbox "$work" --arg entry "$entry" '
    def normal: if type == "string" then split($entry) | join("<config>") | split($sandbox) | join("<sandbox>")
      elif type == "object" then with_entries(.value |= normal)
      elif type == "array" then map(normal) else . end;
    ($stderr | split("\n") | map(select(length > 0))) as $lines
    | (if $exit == 0 then ($lines[0] | fromjson? // null) else ($lines[-1] | fromjson? // null) end) as $report
    | { language: $language, kind: $kind, shape: $shape,
        record: ({ exit: $exit, stdout: $stdout }
          + if $exit == 0 and $report != null then
              { program: $report.resolution, args: $args, provider: $report.selection.provider,
                model: $report.selection.model, effort: $report.selection.effort }
            elif $report != null and $report.error != null then
              { error: ($report.error | { code, configCode, stage, message, remedy }) }
            else { stderr: $stderr, args: $args } end
          | normal) }'
}

mkdir "$out"
total=0 diffs=0 launched=0
for shape in "${shapes[@]}"; do
  for kind in "${kinds[@]}" "$unknown"; do
    rhai_line="$(record rhai "$rhai" "$kind" "$shape")"
    lua_line="$(record lua "$lua" "$kind" "$shape")"
    printf '%s\n' "$rhai_line" >>"$out/rhai.jsonl"
    printf '%s\n' "$lua_line" >>"$out/lua.jsonl"
    total=$((total + 1))
    for line in "$rhai_line" "$lua_line"; do
      program="$(jq -r '.record.program // empty' <<<"$line")"
      if [[ -n "$program" ]]; then
        [[ "$program" == "<sandbox>/bin/"* ]] || fail "a route ran $program, outside the fakes: $line"
        launched=$((launched + 1))
      fi
    done
    if [[ "$(jq -cS .record <<<"$rhai_line")" == "$(jq -cS .record <<<"$lua_line")" ]]; then
      printf 'MATCH %s %s\n' "$shape" "$kind" >>"$out/report.txt"
    else
      diffs=$((diffs + 1))
      printf 'DIFF  %s %s\n' "$shape" "$kind" >>"$out/report.txt"
      {
        printf '== %s %s\n-- rhai\n' "$shape" "$kind"
        jq -S .record <<<"$rhai_line"
        printf -- '-- lua\n'
        jq -S .record <<<"$lua_line"
      } >>"$out/differences.txt"
    fi
  done
done

for language in rhai lua; do
  for shape in "${shapes[@]}"; do
    jq -e --arg kind "$unknown" --arg shape "$shape" \
      'select(.kind == $kind and .shape == $shape) | .record.exit == 3 and .record.error != null' \
      "$out/$language.jsonl" >/dev/null ||
      fail "control: the unknown kind $unknown did not refuse in $language from the shape $shape (results in $out)"
  done
done
((launched > 0)) || fail "control: no run launched a fake, so the comparison compared no route (results in $out)"

summary="$total cases (${#kinds[@]} kinds and the unknown kind $unknown, in ${#shapes[@]} workspace shapes)"
if ((diffs > 0)); then
  fail "$diffs of $summary differ. See $out/report.txt and $out/differences.txt"
fi
printf 'rhai-parity: all %s match. %s runs launched a fake. Results in %s\n' "$summary" "$launched" "$out"
