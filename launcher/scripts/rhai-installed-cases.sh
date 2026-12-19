#!/usr/bin/env bash
# The installed cases of the Rhai module. scripts/installed-smoke.sh runs this
# file once for each front, because it runs every scripts/*-installed-cases.sh
# beside it. Like the shared cases, it needs only bash 3.2 and the system
# utilities on the PATH that installed-smoke.sh gives it.
#
#   rhai-installed-cases.sh PREFIX FRONT DIR LABEL
#
# PREFIX is the installation, and FRONT is the ravel executable or its link.
# installed-smoke.sh prepared DIR with bin/my-agent-wrapper, cwd/.ravel-choice
# and an empty tmp/. The cases prove the installed Rhai examples, the default
# entry config.rhai with its import, and a relative import, a measured read and
# params, from the installation alone.
set -euo pipefail
IFS=$'\n\t'
fail() { echo "installed-smoke: rhai: $*" >&2; exit 1; }
[[ $# == 4 ]] || fail 'usage: rhai-installed-cases.sh PREFIX FRONT DIR LABEL'
prefix="$1"
front="$2"
dir="$3"
label="$4"
tools="$PATH"

for asset in examples/static.rhai examples/sample.rhai examples/llm.rhai; do
  [[ -s "$prefix/share/ravel/$asset" && ! -x "$prefix/share/ravel/$asset" ]] || fail "missing or executable installed $asset"
done

# The default entry imports the copy of static.rhai beside it. This home holds
# no config.lua, because two default entries refuse.
home="$dir/rhai-home"
mkdir -p "$home/.config/ravel"
cp "$prefix/share/ravel/examples/sample.rhai" "$home/.config/ravel/config.rhai"
cp "$prefix/share/ravel/examples/static.rhai" "$home/.config/ravel/static.rhai"
for result in 'exact result' '' $'first\nsecond\n' '--help'; do
  printf '%s' "$result" >"$dir/expected"
  (cd "$dir/cwd" && env -i HOME="$home" TMPDIR="$dir/tmp" \
    PATH="$dir/bin:$tools" SMOKE_FRONT="$front" \
    "$front" start-session --kind feature --prompt "$result" --json) \
    >"$dir/result" 2>"$dir/diagnostics" || fail "$label routed Rhai sample failed: $(cat "$dir/diagnostics")"
  cmp -s "$dir/expected" "$dir/result" || fail "$label changed the Rhai result"
  grep -Fq '"reason":"careful choice"' "$dir/diagnostics" || fail "$label did not use the imported Rhai example and choice"
  grep -Fq 'fixture stdout' "$dir/diagnostics" || fail "$label lost child output"
  [[ -z "$(ls -A "$dir/tmp")" ]] || fail "$label left temporary Rhai session resources"
done

# Measured reads, relative Rhai imports and params need only installed Ravel.
mkdir -p "$dir/rhai-policy"
printf 'measured' >"$dir/cwd/context.txt"
cat >"$dir/rhai-policy/helper.rhai" <<'RHAI'
export const SUFFIX = "relative";
RHAI
cat >"$dir/rhai-policy/policy.rhai" <<'RHAI'
import "helper" as helper;
export const SCHEMA_VERSION = 4;
export const VERSION = "installed-rhai";
fn load_context(request) {
    let read = ravel::read_text("context.txt", 4096);
    #{ schemaVersion: 1, facts: #{ text: read.text }, sources: [read.source] }
}
fn select(request, context) {
    if context.measured.len() != 1 || context.facts.text != "measured" || request.params.mode != "exact" {
        throw "inputs changed";
    }
    #{ status: "selected", program: request.params.fixture,
       args: [helper::SUFFIX + "|" + request.prompt], provider: "fixture",
       model: "fixture", effort: "high", reason: "installed Rhai" }
}
RHAI
(cd "$dir/cwd" && env -i HOME="$home" TMPDIR="$dir/tmp" PATH="$tools" SMOKE_FRONT="$front" \
  "$front" start-session --kind check --config "$dir/rhai-policy/policy.rhai" --param mode=exact --param "fixture=$dir/bin/my-agent-wrapper" --prompt caller) \
  >"$dir/result" 2>"$dir/diagnostics" || fail "$label Rhai context failed: $(cat "$dir/diagnostics")"
printf 'relative|caller' | cmp -s - "$dir/result" || fail "$label installed Rhai result changed"
[[ -z "$(ls -A "$dir/tmp")" ]] || fail "$label left temporary Rhai evaluation resources"
printf 'installed-smoke: %s Rhai examples, default entry, imports, context and params passed\n' "$label"

# Only product archives ship Grove. Exercise both callers with the installed
# static policy and its sibling import. The fake agent records teardown only
# inside the disposable driver. It never acts on the enclosing session.
if [[ -x "$prefix/bin/grove" ]]; then
  project="$dir/project"
  mkdir -p "$project/.jj/repo" "$project/.grove"
  printf '# fixture\n' >"$project/.grove/_BRIEF.md"
  printf '# work\n' >"$project/.grove/01-impl--work-k1.md"
  for command in grove grove-llm; do
    ln -s "$prefix/bin/$command" "$dir/bin/$command"
  done
  ln -s "$front" "$dir/bin/ravel"
  cat >"$dir/agent.sh" <<'AGENT'
#!/bin/sh
set -eu
printf 'managed-noise\n'
case "$1" in
  impl) : >"${GROVE_LAUNCH_DIR:?}/teardown" ;;
  check) printf published >published.txt ;;
  *) exit 91 ;;
esac
exec ravel end-session grove-continue
AGENT
  cat >"$home/.config/ravel/config.rhai" <<POLICY
import "$prefix/libexec/ravel-policy/examples/grove-static" as grove;
export const SCHEMA_VERSION = 4;
export const VERSION = "archive";
fn route() {
    |request| #{ program: "/bin/sh", args: [if request.kind == "check" { "agent.sh" } else { "$dir/agent.sh" }, request.kind],
        provider: "fixture", model: "none", effort: "none" }
}
fn select(request, context) { grove::select_route(#{ impl: route(), check: route() }, request) }
POLICY
  driver="$prefix/bin/grove"
  [[ "$label" == direct ]] || driver="$dir/bin/grove"
  for caller in lifecycle standalone; do
    args=()
    [[ "$caller" == lifecycle ]] || args=(run check Write --ui=inline --input "$dir/agent.sh" --output "$project/published.txt")
    (cd "$project" && env -i HOME="$home" TMPDIR="$dir/tmp" PATH="$dir/bin:$tools" \
      "$driver" ${args[@]+"${args[@]}"}) >"$dir/result" 2>"$dir/diagnostics" ||
      fail "$label $caller failed: $(cat "$dir/diagnostics")"
    grep -Fq managed-noise "$dir/diagnostics" || fail "$label $caller lost child diagnostics"
    ! grep -Fq grove-continue "$dir/result" || fail "$label $caller leaked the session result"
    if [[ "$caller" == standalone ]]; then
      [[ "$(cat "$project/published.txt")" == published ]] || fail "missing standalone output"
    else
      grep -Fq 'loop complete' "$dir/diagnostics" || fail 'driver did not consume teardown'
      [[ -f "$project/.grove/01-impl--work-k1.md" ]] || fail 'fixture was retired'
    fi
  done
  printf 'installed-smoke: %s Grove lifecycle, standalone and policy imports passed\n' "$label"
fi
