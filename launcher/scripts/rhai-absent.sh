#!/usr/bin/env bash
# The build without the Rhai module (`docs/specs/configuration-evaluation.md`,
# *The configuration languages*, *Requirement: Language isolation* and *Test
# seams*).
#
# Usage: rhai-absent.sh
#
# 1. Build the ravel package with its default features, and again without the
#    feature `rhai` into target/no-rhai, so that neither build replaces the
#    other's files.
# 2. Probe the registry at the command line. A sandbox home holds only a
#    config.rhai that routes to a fake. The default build must route it, which
#    is the control: the probe can see an evaluated Rhai. The build without
#    Rhai must refuse the same home as config_missing, naming config.lua alone,
#    and must refuse the same file named with --config. So its registry names
#    no Rhai entry, and config.rhai is an ordinary file there.
# 3. Run every test of the ravel package outside the Rhai module with the build
#    without Rhai. The filter leaves out the test binaries rhai_*, which are
#    the files crates/ravel/tests/rhai_*.rs of scripts/rhai-module.paths. The
#    unit tests of the Rhai module are not compiled without the feature.
#
# Nextest arguments after the script's own go to step 3, such as --no-fail-fast.
set -euo pipefail
IFS=$'\n\t'

fail() {
  printf 'rhai-absent: %s\n' "$*" >&2
  exit 1
}

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$root"
cargo build --locked --quiet -p ravel
cargo build --locked --quiet -p ravel --no-default-features --target-dir target/no-rhai
default_build="$root/target/debug/ravel"
absent_build="$root/target/no-rhai/debug/ravel"

work="$(mktemp -d "${TMPDIR:-/tmp}/rhai-absent.XXXXXX")"
trap 'rm -rf "$work"' EXIT
work="$(cd "$work" && pwd -P)"
mkdir -p "$work/home/.config/ravel" "$work/bin" "$work/tmp" "$work/cwd"
entry="$work/home/.config/ravel/config.rhai"
cat >"$entry" <<'RHAI'
export const SCHEMA_VERSION = 4;
export const VERSION = "rhai-absent probe";
fn select(request, context) {
    #{ status: "selected", program: "fake-agent", args: [], provider: "probe", model: "probe", effort: "probe", reason: "probe" }
}
RHAI

# One start-session of the build $1 in the sandbox, with the remaining
# arguments. It prints the exit status, then stdout, then the last line of
# stderr.
probe() {
  local front="$1" status=0
  shift
  printf '#!/bin/sh\nexec %q end-session done\n' "$front" >"$work/bin/fake-agent"
  chmod +x "$work/bin/fake-agent"
  (cd "$work/cwd" && env -i HOME="$work/home" TMPDIR="$work/tmp" PATH="$work/bin:/usr/bin:/bin" \
    "$front" start-session --json --kind probe --prompt probe "$@") >"$work/stdout" 2>"$work/stderr" || status=$?
  printf '%s\n%s\n%s\n' "$status" "$(cat "$work/stdout")" "$(tail -n 1 "$work/stderr")"
}

result="$(probe "$default_build")"
[[ "$result" == $'0\ndone\n'* ]] ||
  fail "control: the default build did not route the config.rhai of the probe: $result"

result="$(probe "$absent_build")"
[[ "$(sed -n 1p <<<"$result")" == 3 ]] || fail "the build without Rhai did not refuse a home with only config.rhai: $result"
report="$(sed -n 3p <<<"$result")"
[[ "$(jq -r '.error.code' <<<"$report")" == config_missing ]] ||
  fail "the build without Rhai did not refuse a home with only config.rhai as config_missing: $report"
message="$(jq -r '.error.message' <<<"$report")"
# The message ends with the list of default entries. The sandbox path before
# it holds this script's name, so only the ending is compared.
[[ "$message" == *": it holds none of config.lua" ]] ||
  fail "the refusal of the build without Rhai names more than config.lua: $message"

result="$(probe "$absent_build" --config "$entry")"
[[ "$(sed -n 1p <<<"$result")" == 3 && "$(sed -n 2p <<<"$result")" == "" ]] ||
  fail "the build without Rhai did not refuse config.rhai named with --config: $result"
# A --config file without a registered extension refuses as config_unreadable
# (*Configuration entry and discovery*).
refused="$(sed -n 3p <<<"$result" | jq -r '.error.code')"
[[ "$refused" == config_unreadable ]] ||
  fail "the build without Rhai refused config.rhai named with --config as $refused, not config_unreadable: $result"
printf 'rhai-absent: the default build routes config.rhai; the build without Rhai refuses it as config_missing, and with --config as config_unreadable\n'

cargo nextest run --locked -p ravel --no-default-features --target-dir target/no-rhai \
  -E 'not binary(/^rhai_/)' "$@"
