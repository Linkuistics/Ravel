#!/usr/bin/env bash
# Test scripts/rhai-parity.sh against an invented pair of configurations, so
# that no test reads the owner's configuration. The pair routes two kinds with
# the jj grant and refuses any other kind. The pair matches, and each mutant of
# its Lua or Rhai half must fail and name the differing case. So a comparison
# that read clean for every input fails here.
set -euo pipefail
IFS=$'\n\t'

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
parity="$root/scripts/rhai-parity.sh"
work="$(mktemp -d "${TMPDIR:-/tmp}/rhai-parity-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
work="$(cd "$work" && pwd -P)"

# A caller can name a built binary, as a scratch copy of these scripts does.
if [[ -z "${RHAI_PARITY_RAVEL:-}" ]]; then
  (cd "$root" && cargo build --locked --quiet -p ravel)
  export RHAI_PARITY_RAVEL="$root/target/debug/ravel"
fi

fail() {
  printf 'rhai-parity.test: %s\n' "$*" >&2
  exit 1
}

mkdir "$work/pair"
cat >"$work/pair/config.rhai" <<'RHAI'
export const SCHEMA_VERSION = 4;
export const VERSION = "parity fixture";

fn harness_of(kind) {
    switch kind {
        "alpha" => #{ program: "claude", provider: "anthropic", model: "model-a", effort: "high" },
        "beta" => #{ program: "codex", provider: "openai", model: "model-b", effort: "low" },
        _ => (),
    }
}

fn select(request, context) {
    let harness = harness_of(request.kind);
    if type_of(harness) == "()" {
        return #{ status: "refused", code: "no_route", message: `no route for ${request.kind}`, remedy: "add one" };
    }
    let jj = ravel::path_resolve(request.cwd, ".jj");
    let file = ravel::path_resolve(jj, "repo");
    let args = [];
    try {
        let store = ravel::read_text(file).text;
        store.trim();
        if store == "" {
            return #{ status: "refused", code: "store_empty", message: `${file} is empty`, remedy: "fix it" };
        }
        args += ["--add-dir", ravel::path_parent(ravel::path_parent(ravel::path_resolve(jj, store)))];
    } catch (error) {
        if error.code != "source_missing" && error.code != "source_not_regular" {
            throw error;
        }
    }
    args += ["--model", harness.model, "--effort", harness.effort, request.prompt];
    #{
        status: "selected",
        program: harness.program,
        args: args,
        provider: harness.provider,
        model: harness.model,
        effort: harness.effort,
        reason: "fixture",
    }
}
RHAI
cat >"$work/pair/config.lua" <<'LUA'
local harnesses = {
  alpha = { program = "claude", provider = "anthropic", model = "model-a", effort = "high" },
  beta = { program = "codex", provider = "openai", model = "model-b", effort = "low" },
}

local function route(request)
  local harness = harnesses[request.kind]
  local jj = ravel.path_resolve(request.cwd, ".jj")
  local file = ravel.path_resolve(jj, "repo")
  local args = {}
  local ok, read = pcall(ravel.read_text, file)
  if ok then
    local store = read.text:match("^%s*(.-)%s*$")
    if store == "" then
      return ravel.refuse { code = "store_empty", message = file .. " is empty", remedy = "fix it" }
    end
    args = { "--add-dir", ravel.path_parent(ravel.path_parent(ravel.path_resolve(jj, store))) }
  elseif read.code ~= "source_missing" and read.code ~= "source_not_regular" then
    error(read)
  end
  for _, arg in ipairs({ "--model", harness.model, "--effort", harness.effort }) do
    args[#args + 1] = arg
  end
  args[#args + 1] = ravel.prompt
  return {
    program = harness.program,
    args = args,
    provider = harness.provider,
    model = harness.model,
    effort = harness.effort,
  }
end

return {
  contract = 1,
  version = "parity fixture",
  kinds = { alpha = route, beta = route },
  otherwise = function(request)
    return ravel.refuse { code = "no_route", message = "no route for " .. request.kind, remedy = "add one" }
  end,
}
LUA

# Copy the pair into a new directory, apply the sed program $2 to its file $1
# (no change for an empty program), and print the directory. Each call runs in
# a command substitution, so the directory name comes from mktemp, not from a
# counter.
variant() {
  local file="$1" program="$2" dir
  dir="$(mktemp -d "$work/case.XXXXXX")"
  cp -R "$work/pair/." "$dir"
  if [[ -n "$program" ]]; then
    sed -E "$program" "$dir/$file" >"$dir/$file.new"
    cmp -s "$dir/$file" "$dir/$file.new" && fail "the mutant '$program' changed nothing in $file"
    mv "$dir/$file.new" "$dir/$file"
  fi
  printf '%s\n' "$dir"
}

# The comparison of the pair in $1 must pass.
expect_match() {
  local dir="$1" output
  output="$(bash "$parity" "$dir/config.rhai" "$dir/config.lua" "$dir/out" 2>&1)" ||
    fail "the matching pair failed: $output"
  [[ "$output" == *"all 12 cases (2 kinds and the unknown kind parity-unknown-kind, in 4 workspace shapes) match. 12 runs launched a fake."* ]] ||
    fail "the matching pair reported: $output"
  [[ "$(grep -c '^MATCH ' "$dir/out/report.txt")" == 12 && ! -e "$dir/out/differences.txt" ]] ||
    fail "the matching pair wrote: $(cat "$dir/out/report.txt")"
  grep -Fq '"--add-dir","<sandbox>/main"' "$dir/out/lua.jsonl" || fail "no record holds the grant of the secondary workspace"
  grep -Fq '"configCode":"store_empty"' "$dir/out/rhai.jsonl" || fail "no record holds the refusal of the empty store"
}

# The comparison of the pair in $1 must fail, with report lines $2 (a regular
# expression for grep -E) and nothing else as DIFF, or with the message $3.
expect_failure() {
  local dir="$1" diffs="$2" message="${3:-}" output status=0
  output="$(bash "$parity" "$dir/config.rhai" "$dir/config.lua" "$dir/out" 2>&1)" || status=$?
  ((status != 0)) || fail "$dir passed: $output"
  if [[ -n "$message" ]]; then
    [[ "$output" == *"$message"* ]] || fail "$dir failed without '$message': $output"
    return
  fi
  [[ -s "$dir/out/report.txt" ]] || fail "$dir wrote no report: $output"
  local unexpected
  unexpected="$(grep '^DIFF ' "$dir/out/report.txt" | grep -Ev "^DIFF  ($diffs)\$" || true)"
  [[ -z "$unexpected" ]] || fail "$dir reported unexpected differences: $unexpected"
  grep -Eq "^DIFF  ($diffs)\$" "$dir/out/report.txt" || fail "$dir did not report $diffs: $(cat "$dir/out/report.txt")"
  [[ "$output" == *"differ. See $dir/out/report.txt"* ]] || fail "$dir failed with: $output"
}

expect_match "$(variant config.lua '')"

# Even a command without an adapter must reach a private recorder.
for program in opencode agy kimi pi gemini; do
  pair="$(variant config.lua "s/program = \"codex\"/program = \"$program\"/")"
  sed "s/program: \"codex\"/program: \"$program\"/" "$work/pair/config.rhai" >"$pair/config.rhai"
  expect_match "$pair"
  for language in rhai lua; do
    jq -es --arg recorder "<sandbox>/bin/$program" '
      [.[] | select(.kind == "beta" and .shape != "empty-store") | .record]
      | length == 3 and all(.exit == 0 and (.program | split(" ")[0] == $recorder))' \
      "$pair/out/$language.jsonl" >/dev/null ||
      fail "$language did not use the private recorder for $program"
  done
done

# Each compared field, changed in the Lua half.
expect_failure "$(variant config.lua 's/effort = "low"/effort = "medium"/')" '(plain|primary|secondary) beta'
expect_failure "$(variant config.lua 's/provider = "anthropic"/provider = "elsewhere"/')" '(plain|primary|secondary) alpha'
expect_failure "$(variant config.lua 's/model = "model-b"/model = "model-c"/')" '(plain|primary|secondary) beta'
expect_failure "$(variant config.lua 's/program = "codex"/program = "claude"/')" '(plain|primary|secondary) beta'
expect_failure "$(variant config.lua 's/"--effort", harness.effort/"--effort", harness.effort, "--extra"/')" '(plain|primary|secondary) (alpha|beta)'
# The jj workspace grants: no grant, and the empty store's refusal.
expect_failure "$(variant config.lua 's/args = \{ "--add-dir", .*/args = {}/')" 'secondary (alpha|beta)'
expect_failure "$(variant config.lua 's/code = "store_empty"/code = "store_blank"/')" 'empty-store (alpha|beta)'
# The unknown kind's refusal.
expect_failure "$(variant config.lua 's/remedy = "add one"/remedy = "add two"/')" '(plain|primary|secondary|empty-store) parity-unknown-kind'
# A kind that only one half routes is compared too.
expect_failure "$(variant config.lua 's/kinds = \{ alpha = route, beta = route \}/kinds = { alpha = route, beta = route, gamma = function() return { harnesses.alpha, args = { ravel.prompt } } end }/')" '(plain|primary|secondary|empty-store) gamma'
expect_failure "$(variant config.rhai 's/^        _ => \(\),/        "delta" => #{ program: "claude", provider: "anthropic", model: "model-a", effort: "high" }, _ => (),/')" '(plain|primary|secondary|empty-store) delta'

# The controls: a refusal of the unknown kind in only one half, and a pair
# that launches nothing, which would otherwise match.
expect_failure "$(variant config.lua 's/^    return ravel.refuse \{ code = "no_route".*/    return { harnesses.alpha, args = { ravel.prompt } }/')" '' \
  'control: the unknown kind parity-unknown-kind did not refuse in lua'
launchless="$(variant config.lua 's/program = "(claude|codex)"/program = "missing-agent"/')"
sed -E 's/program: "(claude|codex)"/program: "missing-agent"/' "$launchless/config.rhai" >"$launchless/config.rhai.new"
mv "$launchless/config.rhai.new" "$launchless/config.rhai"
expect_failure "$launchless" '' 'control: no run launched a fake'

# OUT must be new and outside the repository.
dir="$(variant config.lua '')"
mkdir "$dir/out"
expect_failure "$dir" '' "$dir/out already exists"
output="$(bash "$parity" "$work/pair/config.rhai" "$work/pair/config.lua" "$root/target/rhai-parity-out" 2>&1)" &&
  fail "an OUT inside the repository passed: $output"
[[ "$output" == *"lies inside the repository"* && ! -e "$root/target/rhai-parity-out" ]] ||
  fail "an OUT inside the repository failed with: $output"

printf 'rhai-parity.test: all matching pairs passed, and each negative control failed as expected\n'
