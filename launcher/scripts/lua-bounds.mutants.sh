#!/usr/bin/env bash
# Remove each safeguard of a Lua evaluation, one at a time, and show the test
# of `lua_bounds` that fails against it (docs/specs/lua-configuration.md,
# "Test seams").
#
#   scripts/lua-bounds.mutants.sh
#
# Each mutant changes a scratch copy of the launcher's sources under a
# temporary directory, never the real checkout. The builds share one target
# directory, target/lua-bounds-mutants, so the dependencies compile once and
# each mutant rebuilds only the workspace crates. The texts of the mutations
# below are literal Rust, quoted on purpose. Nothing in a single-quoted string
# here is meant to expand.
set -euo pipefail
IFS=$'\n\t'

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly ROOT
WORK="$(mktemp -d "${TMPDIR:-/tmp}/ravel-lua-bounds-mutants.XXXXXX")"
readonly WORK
# shellcheck disable=SC2064 # exact owned scratch directory
trap "rm -rf '$WORK'" EXIT
export CARGO_TARGET_DIR="$ROOT/target/lua-bounds-mutants"

# The exit status of cargo-nextest when a test fails. A build failure exits
# 101, and a run with no test exits 4. Neither counts as a killed mutant.
readonly TEST_FAILED=100

die() {
  echo "lua-bounds-mutants: $*" >&2
  exit 1
}

for entry in Cargo.toml Cargo.lock rust-toolchain.toml .config crates; do
  cp -R "$ROOT/$entry" "$WORK/$entry"
done

# run_test NAME: run the one test NAME of lua_bounds in the scratch copy.
run_test() {
  (cd "$WORK" && cargo nextest run --locked -p ravel --test lua_bounds \
    --profile mutants -E "test(=$1)")
}

# The test of each hostile class that a mutant below must fail.
readonly PCALL=an_endless_loop_inside_pcall_breaches_the_instruction_bound
readonly COROUTINE=an_endless_loop_in_a_coroutine_breaches_the_instruction_bound
readonly CLOSE=an_endless_loop_in_a_close_handler_breaches_the_instruction_bound
readonly HEAP=memory_grown_inside_pcall_ends_at_the_heap_bound_and_the_cli_reports_it
readonly FINALISER=a_finaliser_at_setmetatable_refuses_in_the_load_phase
readonly PATTERN=a_pattern_that_never_yields_ends_at_the_deadline_and_the_worker_is_gone

# A test that already fails would "kill" any mutant aimed at it, so each test
# first runs against the unmutated copy.
for test in "$PCALL" "$COROUTINE" "$CLOSE" "$HEAP" "$FINALISER" "$PATTERN"; do
  if ! run_test "$test" >"$WORK/control.log" 2>&1; then
    cat "$WORK/control.log" >&2
    die "the test $test fails against the unmutated sources"
  fi
  echo "lua-bounds-mutants: passes unmutated: $test"
done

touched=()

# mutate FILE FROM TO: replace the one occurrence of FROM in the copy of FILE.
mutate() {
  local file="$1" from="$2" to="$3"
  touched+=("$file")
  FROM="$from" TO="$to" perl -0777 -i -pe \
    'BEGIN { $f = $ENV{FROM}; $t = $ENV{TO} } $n += s/\Q$f\E/$t/; END { exit($n == 1 ? 0 : 42) }' \
    "$WORK/$file" || die "a mutation matched nothing in $file"
}

# restore: put back every file that the last mutant changed.
restore() {
  local file
  for file in "${touched[@]}"; do
    cp "$ROOT/$file" "$WORK/$file"
  done
  touched=()
}

killed=0
total=0

# expect_killed MUTANT TEST: TEST must fail against the mutated copy.
expect_killed() {
  local mutant="$1" test="$2" status=0
  total=$((total + 1))
  run_test "$test" >"$WORK/mutant.log" 2>&1 || status=$?
  if ((status == 0)); then
    printf 'lua-bounds-mutants: MUTANT SURVIVED: %s (test %s still passed)\n' "$mutant" "$test" >&2
  elif ((status != TEST_FAILED)); then
    cat "$WORK/mutant.log" >&2
    die "the mutant $mutant did not reach its test: cargo-nextest exited $status"
  else
    killed=$((killed + 1))
    printf 'lua-bounds-mutants: mutant killed: %s by test %s\n' "$mutant" "$test"
    grep -m 1 -A 1 -E 'panicked at' "$WORK/mutant.log" | sed 's/^/    /' || true
  fi
}

readonly ENGINE=crates/ravel/src/lua_worker/engine.rs
readonly HEAP_RS=crates/ravel/src/config_worker/heap.rs
readonly WORKER=crates/ravel/src/worker.rs

# A hook on the main thread only. A coroutine inherits it from C Lua, but mlua
# finds no callback for the new thread and removes it.
mutate "$ENGINE" 'lua.set_global_hook(' 'lua.set_hook('
expect_killed per-thread-hook "$COROUTINE"
restore

# A breach of the instruction bound that raises an ordinary Lua error, which
# pcall and a close handler catch, instead of ending the worker.
mutate "$ENGINE" '                link::end(failure);' '                let _ = failure;
                return Err(mlua::Error::runtime("the instruction bound"));'
expect_killed catchable-instruction-breach "$PCALL"
expect_killed catchable-instruction-breach "$CLOSE"
restore

# An allocation past the heap bound that returns null, which Lua raises as a
# memory error that pcall catches, instead of ending the worker.
mutate "$HEAP_RS" '    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        reserve(layout.size());' '    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if LIVE.load(Relaxed).saturating_add(layout.size()) > BOUND.load(Relaxed) {
            return std::ptr::null_mut();
        }
        reserve(layout.size());'
mutate "$HEAP_RS" '        if new_size > layout.size() {
            reserve(new_size - layout.size());
        }' '        if new_size > layout.size() {
            if LIVE.load(Relaxed).saturating_add(new_size - layout.size()) > BOUND.load(Relaxed) {
                return std::ptr::null_mut();
            }
            reserve(new_size - layout.size());
        }'
expect_killed catchable-heap-breach "$HEAP"
restore

# A setmetatable that admits a __gc field, whose finaliser Lua runs with every
# hook off.
mutate "$ENGINE" '&& !metatable.raw_get::<Lua_>("__gc")?.is_nil()' '&& false'
expect_killed finaliser-admitted "$FINALISER"
restore

# A deadline twenty times later, so the kill of the worker comes too late for
# a C function that never yields.
mutate "$WORKER" 'let deadline = started + bound.duration();' \
  'let deadline = started + bound.duration() * 20;'
expect_killed late-deadline "$PATTERN"
restore

echo "lua-bounds-mutants: $killed of $total mutants killed"
((killed == total)) || die "a mutant survived"
