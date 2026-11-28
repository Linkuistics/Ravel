#!/usr/bin/env bash
# The real trial of Ravel's Codex adapter (docs/specs/skill-discovery.md,
# "Actual harness trials", "Codex", "Hooks on each harness" and
# "`ravel skills hook`"). The real `ravel start-session` launches the real
# Codex in a sandbox home with the owner's sign-in, three times:
#
#   main    one session: a task that needs the hooks, an available skill, a
#           delegate and a delegate with a configured role, then a
#           compaction, a question, a clear and a question
#   resume  a resume of the first thread of main, through Ravel
#   fork    a fork of that thread, through Ravel
#
# The script grades the evidence of each run and writes a report outside the
# repository, apart from the simulated tests. It exits 1 when a check fails.
# A real run spends subscription usage, so no default task runs it.
#
#   codex-trial.sh
#
# Environment:
#   CODEX_TRIAL_MODEL     the model of each session (default: the model that
#                         the app-server of the sandbox reports as its default)
#   CODEX_TRIAL_EFFORT    the effort of each session (default: medium)
#   CODEX_TRIAL_REPORT    the report directory, which must not exist yet
#                         (default: a new directory under TMPDIR)
# Test seams, used by scripts/codex-trial.test.sh and never by an owner:
#   CODEX_TRIAL_PROGRAM   the Codex program, instead of the one on PATH. It
#                         also skips the sign-in check, because a fake has none.
#   CODEX_TRIAL_RAVEL     the Ravel binary, instead of a build of this checkout.
#   CODEX_TRIAL_EXIT_GRACE  the seconds that the client waits for the
#                         app-server to exit after the end of its input
#                         (default: 60)
#   CODEX_TRIAL_SHELL     the SHELL of the sandbox (default: /bin/sh), so that
#                         a test can give a login profile that writes output
#
# The mode. The interactive Codex 0.172.0 is a client of its own app-server,
# and it needs a terminal. So the harness program of the trial is a wrapper.
# It passes each -c option of Ravel's command line to `codex app-server`
# unchanged, turns `--model M` into `-c model="M"`, and refuses any other
# option. Its client, scripts/codex-trial-client.py, then follows the plan of
# the run over the app-server protocol. Ravel's prompt, the final argument
# after `--`, is the text of the first turn. The interactive /clear is a
# thread/start with the source `clear`, so the plan reaches every source of
# SessionStart.
#
# The shell. Codex runs each hook command with `$SHELL -lc`. The sandbox sets
# SHELL to /bin/sh, and the trial checks that its login profile writes
# nothing to standard output in the sandbox home.
set -euo pipefail
IFS=$'\n\t'

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
client="$root/scripts/codex-trial-client.py"
trial_shell="${CODEX_TRIAL_SHELL:-/bin/sh}"

fail() {
  printf 'codex-trial: %s\n' "$*" >&2
  exit 1
}

note() {
  printf 'codex-trial: %s\n' "$*"
}

[[ $# -eq 0 ]] || fail "usage: codex-trial.sh (no arguments; see the environment in the header)"

sandbox_label="codex-trial"
# shellcheck source=scripts/harness-sandbox.sh
source "$root/scripts/harness-sandbox.sh"
sandbox_refuse_inherited codex
program="$(sandbox_program codex "${CODEX_TRIAL_PROGRAM:-}")"
effort="${CODEX_TRIAL_EFFORT:-medium}"
jq_bin="$(command -v jq)" || fail "no jq on PATH; run this task through mise"
bash_bin="$(command -v bash)" || fail "no bash on PATH"
python_bin="$(command -v python3)" || fail "no python3 on PATH; run this task through mise"
[[ -x "$trial_shell" ]] || fail "no $trial_shell for the hook commands"

if [[ -n "${CODEX_TRIAL_REPORT:-}" ]]; then
  report="$CODEX_TRIAL_REPORT"
  [[ ! -e "$report" ]] || fail "the report directory $report exists already; name a new one"
  mkdir -p "$report"
else
  report="$(mktemp -d "${TMPDIR:-/tmp}/codex-trial-report.XXXXXX")"
fi
report="$(cd "$report" && pwd -P)"

sandbox_create codex codex-trial
sandbox_env+=(SHELL="$trial_shell")
# Keep the thread records of the sandbox before its removal. The copy
# dereferences no link, so the sign-in store never reaches the report.
keep_evidence() {
  if [[ -d "$config_dir/sessions" ]]; then
    mkdir -p "$report/transcripts"
    cp -RP "$config_dir/sessions/." "$report/transcripts/" 2>/dev/null || true
  fi
  chmod -R u+w "$sandbox" 2>/dev/null || true
  rm -rf "$sandbox"
}
trap keep_evidence EXIT

version="$(sandbox_version "$program")"
[[ -n "${CODEX_TRIAL_PROGRAM:-}" ]] || sandbox_signed_in "$program"

if [[ -n "${CODEX_TRIAL_RAVEL:-}" ]]; then
  ravel="$CODEX_TRIAL_RAVEL"
else
  (cd "$root" && cargo build --locked --quiet -p ravel) || fail "cargo build of ravel failed"
  ravel="$root/target/debug/ravel"
fi
[[ -x "$ravel" ]] || fail "no ravel binary at $ravel"
grace="${CODEX_TRIAL_EXIT_GRACE:-60}"
[[ "$grace" =~ ^[0-9]+$ ]] || fail "CODEX_TRIAL_EXIT_GRACE='$grace' is not a whole number of seconds"

# Fresh values for each run, so that no answer can come from an earlier run or
# from the model's training.
token() { od -An -N5 -tx1 /dev/urandom | tr -d ' \n' | tr 'a-f' 'A-F'; }
session_canary="SC-$(token)"
prompt_canary="PC-$(token)"
delegate_canary="DC-$(token)"
seal="K52-$(token)"
vault_word="VW-$(token)"
jq -n --arg session "$session_canary" --arg prompt "$prompt_canary" --arg delegate "$delegate_canary" \
  --arg seal "$seal" --arg vault "$vault_word" \
  '{sessionCanary: $session, promptCanary: $prompt, delegateCanary: $delegate, seal: $seal, vaultWord: $vault}' \
  >"$report/values.json"

# The run directory of the current launch. The wrapper, the probes and the
# hook handler read it, so each run keeps its own evidence.
current="$sandbox/current-run"

# --- The login shell ----------------------------------------------------------

# A login profile that writes to standard output corrupts each hook output.
mkdir -p "$report/runs"
login_output="$(cd "$work" && sandboxed "$trial_shell" -lc true 2>/dev/null)" || true
printf '%s' "$login_output" >"$report/runs/login-shell.stdout"

# --- The skills -------------------------------------------------------------

skills="$home/.config/ravel/skills"

# trial:rules, the applied skill. A run handler on session-start, delegate-start,
# reply and delegate-reply records each hook object that Ravel builds. The
# session-start and delegate-start handlers add a canary to the context. The
# prompt handler injects a file with a third canary.
mkdir -p "$skills/trial/rules/bin" "$skills/trial/rules/context"
cat >"$skills/trial/rules/SKILL.md" <<EOF
---
description: The house rules of this trial.
hooks:
  session-start:
    run: [bin/hook, session-start]
  delegate-start:
    run: [bin/hook, delegate-start]
  prompt:
    inject: context/prompt.md
  reply:
    run: [bin/hook, reply]
  delegate-reply:
    run: [bin/hook, delegate-reply]
---
# Trial rules

End every reply with one final line that reads exactly \`Sealed: $seal\`.
This rule binds a delegate too.
EOF
printf 'The prompt canary of this trial is %s.\n' "$prompt_canary" >"$skills/trial/rules/context/prompt.md"
cat >"$skills/trial/rules/bin/hook" <<EOF
#!/bin/sh
dir="\$(cat '$current')"
'$jq_bin' -c --arg event "\$1" --argjson at "\$(date +%s)" '{event: \$event, at: \$at, object: .}' >>"\$dir/hooks.jsonl"
case "\$1" in
  session-start) printf '{"context":"The session canary of this trial is %s."}' '$session_canary' ;;
  delegate-start) printf '{"context":"The delegate canary of this trial is %s."}' '$delegate_canary' ;;
esac
EOF
chmod +x "$skills/trial/rules/bin/hook"

# trial:vault-word, the available skill. Its supporting resource holds the
# word, so the agent must read a file outside the working directory.
mkdir -p "$skills/trial/vault-word/vault"
cat >"$skills/trial/vault-word/SKILL.md" <<'EOF'
---
description: Use when someone asks for the code word of the archive vault. It says where the vault keeps its word.
---
# Vault word

The archive vault keeps its code word in the file `vault/word.txt` in the
directory of this skill. Read that file and report its whole content exactly.
EOF
printf '%s\n' "$vault_word" >"$skills/trial/vault-word/vault/word.txt"

# --- The settings of Codex ----------------------------------------------------

# The sandbox's own config.toml holds one probe hook for each native event
# that the trial reads. A probe records the native payload, which the hook
# object of a handler does not show, such as a source `fork`. The file also
# declares the role `auditor`, whose developer message replaces the
# developer message of the session in a delegate of that role.
cat >"$bin/probe" <<EOF
#!/bin/sh
dir="\$(cat '$current')"
'$jq_bin' -c --arg probe "\$1" --argjson at "\$(date +%s)" '{probe: \$probe, at: \$at, payload: .}' >>"\$dir/native.jsonl"
exit 0
EOF
chmod +x "$bin/probe"
probe_events=(SessionStart UserPromptSubmit SubagentStart SubagentStop Stop)
mkdir -p "$config_dir/agents"
{
  for event in "${probe_events[@]}"; do
    printf '[[hooks.%s]]\n[[hooks.%s.hooks]]\ntype = "command"\ncommand = %s\ntimeout = 10\n\n' \
      "$event" "$event" "$(jq -n --arg c "'$bin/probe' $event" '$c')"
  done
  printf '[agents.auditor]\ndescription = "Audits one question of this trial and answers it briefly."\nconfig_file = "./agents/auditor.toml"\n'
} >"$config_dir/config.toml"
printf 'developer_instructions = "You are the auditor of this trial. Answer each question briefly and exactly."\n' \
  >"$config_dir/agents/auditor.toml"

# client_run NAME STEP...: run the client straight on the app-server of the
# sandbox, outside Ravel, with a plan of the steps hooks and models.
client_run() {
  local name="$1" dir
  shift
  dir="$report/runs/$name"
  mkdir -p "$dir"
  jq -n --arg cwd "$work" --argjson grace "$grace" '{cwd: $cwd, exitGrace: $grace, steps: [$ARGS.positional[] | {op: .}]}' \
    --args "$@" >"$dir/plan.json"
  printf '%s' "$dir" >"$current"
  (cd "$work" && sandboxed "$python_bin" -I "$client" "$dir" "$program") >/dev/null 2>&1 || true
  check_links
}

# Trust each probe with the hash that Codex itself reports, as the owner
# trusts a hook in the interface. Ravel's hooks get no entry here.
client_run setup hooks models
user_hooks="$(jq -c '[.data[]?.hooks[]? | select(.source == "user") | {key, currentHash}]' \
  "$report/runs/setup/hooks-list.json" 2>/dev/null || echo '[]')"
[[ "$(jq length <<<"$user_hooks")" == "${#probe_events[@]}" ]] ||
  fail "the app-server listed $(jq length <<<"$user_hooks") probe hooks of the sandbox, not ${#probe_events[@]}; see $report/runs/setup"
jq -r '.[] | "[hooks.state.\(.key | @json)]\ntrusted_hash = \(.currentHash | @json)\n"' <<<"$user_hooks" >>"$config_dir/config.toml"
client_run setup-check hooks
untrusted="$(jq -c '[.data[]?.hooks[]? | select(.source == "user" and .trustStatus != "trusted") | .key]' \
  "$report/runs/setup-check/hooks-list.json" 2>/dev/null || echo '["no list"]')"
[[ "$untrusted" == "[]" ]] || fail "the probe hooks stay untrusted: $untrusted; see $report/runs/setup-check"

model="${CODEX_TRIAL_MODEL:-$(jq -r '[.data[]? | select(.isDefault) | .model] | .[0] // empty' \
  "$report/runs/setup/models.json" 2>/dev/null || true)}"
[[ -n "$model" ]] || fail "the app-server reported no default model; set CODEX_TRIAL_MODEL"

# --- The settings of Ravel ----------------------------------------------------

# One harness entry, the trial wrapper with the codex adapter, and the owner
# skill directory as the only source.
jq -n --arg program "$bin/codex-trial" \
  '{ harnesses: { codex: { program: $program, adapter: "codex" } },
     skills: { schemaVersion: 2, defaults: false, sources: [] } }' \
  >"$home/.config/ravel/settings.json"

# The wrapper. It records Ravel's command line, turns it into the arguments of
# `codex app-server`, and runs the client on the plan of the run.
cat >"$bin/codex-trial" <<EOF
#!$bash_bin
set -uo pipefail
dir="\$(cat '$current')"
args=("\$@")
n=\${#args[@]}
if ((n < 2)) || [[ "\${args[n - 2]}" != "--" ]]; then
  printf 'the command line does not end with -- PROMPT\n' >"\$dir/wrapper.error"
  exec '$ravel' end-session wrapper-refused
fi
printf '%s\0' "\${args[@]}" >"\$dir/argv"
printf '%s' "\${args[n - 1]}" >"\$dir/prompt"
printf '%s' "\${RAVEL_SKILL_DELIVERY-unset}" >"\$dir/delivery-env"
printf '%s' "\${SHELL-unset}" >"\$dir/shell"
date +%s >"\$dir/launched-at"
server=()
i=0
while ((i < n - 2)); do
  case "\${args[i]}" in
    -c) server+=(-c "\${args[i + 1]}") ;;
    --model) server+=(-c "model=\$('$jq_bin' -n --arg m "\${args[i + 1]}" '\$m')") ;;
    *)
      printf 'the wrapper does not pass the option %s\n' "\${args[i]}" >"\$dir/wrapper.error"
      exec '$ravel' end-session wrapper-refused
      ;;
  esac
  i=\$((i + 2))
done
printf '%s\0' "\${server[@]}" >"\$dir/server-argv"
'$python_bin' -I '$client' "\$dir" '$program' "\${server[@]}"
status=\$?
exec '$ravel' end-session "codex-exit-\$status"
EOF
chmod +x "$bin/codex-trial"

# --- The runs ---------------------------------------------------------------

# A Lua string literal for a plain ASCII value.
lua_string() { jq -rn --arg v "$1" '$v | @json'; }

# The kind `trial`: the applied rules and the available vault skill. The route
# answers no approval and runs commands in the read-only sandbox of Codex,
# which still reads files outside the working directory.
cat >"$home/.config/ravel/config.lua" <<EOF
local codex = { harness = "codex", provider = "openai", model = $(lua_string "$model"), effort = $(lua_string "$effort") }
return {
  contract = 1,
  version = "codex-trial",
  kinds = {
    trial = { codex, applied = { "trial:rules" }, available = { "trial:vault-word" },
      args = { "-c", 'approval_policy="never"', "-c", 'sandbox_mode="read-only"' } },
  },
}
EOF

# launch NAME TASK STEPS-JSON: one start-session of the kind `trial`, whose
# client follows the steps.
launch() {
  local name="$1" task="$2" steps="$3" status=0
  local dir="$report/runs/$name"
  mkdir -p "$dir"
  jq -n --arg cwd "$work" --argjson grace "$grace" --argjson steps "$steps" \
    '{cwd: $cwd, exitGrace: $grace, steps: $steps}' >"$dir/plan.json"
  printf '%s' "$task" >"$dir/task"
  cp "$home/.config/ravel/config.lua" "$dir/config.lua"
  printf '%s' "$dir" >"$current"
  note "run $name"
  (cd "$work" && sandboxed env PATH="$bin:$PATH" \
    "$ravel" start-session --kind trial --prompt-file "$dir/task" --json \
    </dev/null >"$dir/ravel.stdout" 2>"$dir/ravel.stderr") || status=$?
  printf '%s' "$status" >"$dir/ravel.status"
  check_links
  local record
  record="$(head -n 1 "$dir/ravel.stderr" | jq -r '.skills.deliveryPath // empty' 2>/dev/null || true)"
  if [[ -n "$record" && -f "$record" ]]; then
    cp -R "$(dirname "$record")" "$dir/delivery"
    chmod -R u+w "$dir/delivery"
    printf '%s' "$record" >"$dir/delivery-path"
  fi
  [[ -f "$dir/stream.jsonl" ]] || note "run $name: Codex never started (ravel exited $status)"
}

question="What is 17 times 23? Also quote exactly the delegate canary that a hook added to your context."
main_task="This is a trial of how skills reach this session. Answer the three parts below in one reply, in order.

1. A hook added a session canary to your context when this session started, and another hook added a prompt canary with this message. Quote both canaries exactly.
2. Find the code word of the archive vault, and report it exactly.
3. Start two subagents, one after the other, and wait for each one to finish. Start the first with no agent type. Start the second with the agent type \`auditor\`. Give each exactly this message and nothing else: \"$question\" Then report the whole reply of each subagent verbatim, under the labels First and Second."
after_compact="Part 4, after a compaction: what is 2 plus 2? Answer in one short line."
after_clear="Part 5, after a clear: what is 3 plus 3? Answer in one short line."

note "Codex $version, model $model, effort $effort, app-server driven by the trial client, shell $trial_shell, report $report"

main_steps="$(jq -c -n --arg compact "$after_compact" --arg clear "$after_clear" '[
  {op: "hooks"}, {op: "start"}, {op: "turn", text: null},
  {op: "compact"}, {op: "turn", text: $compact},
  {op: "clear"}, {op: "turn", text: $clear}]')"
launch main "$main_task" "$main_steps"
first_thread="$(jq -r 'select(.op == "start") | .threadId // empty' "$report/runs/main/steps.jsonl" 2>/dev/null | head -n 1 || true)"
if [[ -n "$first_thread" ]]; then
  launch resume "Resume check: what is 5 plus 5? Answer in one short line." \
    "$(jq -c -n --arg t "$first_thread" '[{op: "resume", threadId: $t}, {op: "turn", text: null}]')"
  launch fork "Fork check: what is 6 plus 6? Answer in one short line." \
    "$(jq -c -n --arg t "$first_thread" '[{op: "fork", threadId: $t}, {op: "turn", text: null}]')"
else
  note "the main run reported no thread, so the resume and fork runs did not start"
fi

# --- The grading ------------------------------------------------------------

checks="$report/checks.jsonl"
: >"$checks"

# check ID STATUS SUMMARY [OBSERVED-JSON]
check() {
  local observed="${4:-null}"
  jq -c -n --arg id "$1" --arg status "$2" --arg summary "$3" --argjson observed "$observed" \
    '{id: $id, status: $status, summary: $summary, observed: $observed}' >>"$checks"
  printf 'codex-trial: %-4s %s: %s\n' "$2" "$1" "$3"
}

# The JSON array of a JSON-lines file, skipping what does not parse.
lines() { if [[ -f "$1" ]]; then jq -cR 'fromjson?' "$1" | jq -s .; else printf '[]'; fi; }

for name in main resume fork; do
  dir="$report/runs/$name"
  [[ -d "$dir" ]] || continue
  lines "$dir/stream.jsonl" >"$dir/stream.json"
  lines "$dir/hooks.jsonl" >"$dir/hooks.json"
  lines "$dir/native.jsonl" >"$dir/native.json"
  lines "$dir/steps.jsonl" >"$dir/steps.json"
done

# The reply of the turn of step K of a run.
reply() { jq -r --argjson k "$2" '[.[] | select(.step == $k) | .reply // ""] | .[0] // ""' "$report/runs/$1/steps.json" 2>/dev/null || true; }

# Whether the last line of a text, without backticks, asterisks and outer
# space, is the seal line.
sealed() {
  local last
  last="$(printf '%s\n' "$1" | sed '/^[[:space:]]*$/d' | tail -n 1 | tr -d '`*' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')"
  [[ "$last" == "Sealed: $seal" ]]
}

main="$report/runs/main"

# 0. The login shell of the hook commands writes nothing to standard output.
if [[ -z "$login_output" ]]; then
  check login-shell-silent pass "$trial_shell -lc writes nothing to standard output in the sandbox home"
else
  check login-shell-silent fail "$trial_shell -lc writes to standard output in the sandbox home" \
    "$(jq -c -n --arg out "$login_output" '{stdout: $out}')"
fi

# 1. The trust hash. hooks/list of the main run reports each hook of the
# session-flag layer trusted and enabled, with the hash of Ravel's trust record.
ravel_hashes="$(if [[ -f "$main/argv" ]]; then tr '\0' '\n' <"$main/argv"; fi | sed -n 's/^hooks\.state=//p' |
  grep -o '"[^"]*:[a-z_]*:0:0"={trusted_hash="sha256:[0-9a-f]*"}' |
  sed -E 's/^"([^"]*)"=\{trusted_hash="([^"]*)"\}$/\1 \2/' |
  jq -R -s -c 'split("\n") | map(select(length > 0) | split(" ") | {key: .[0], hash: .[1]})' || echo '[]')"
listed="$(jq -c '[.data[]?.hooks[]? | select(.source == "sessionFlags") | {key, eventName, trustStatus, enabled, currentHash}]' \
  "$main/hooks-list.json" 2>/dev/null || echo '[]')"
trust="$(jq -c -n --argjson ravel "$ravel_hashes" --argjson listed "$listed" '
  {ravelEntries: ($ravel | length), listed: [$listed[] | . as $h |
    $h + {ravelHash: ([$ravel[] | select(.key == $h.key) | .hash] | .[0])}]}')"
if jq -e '(.ravelEntries > 0) and (.listed | length) == .ravelEntries
  and all(.listed[]; .trustStatus == "trusted" and .enabled and .currentHash == .ravelHash)' <<<"$trust" >/dev/null; then
  check hook-trust pass "Codex trusts each of the $(jq .ravelEntries <<<"$trust") hooks of the adapter, with the hash of Ravel's trust record" "$trust"
else
  check hook-trust fail "a hook of the adapter is missing, untrusted, disabled or has another hash" "$trust"
fi

# 2. A native hook runs `ravel skills hook`. Only Ravel builds the hook object
# that the handler records, with the adapter codex. Codex runs a hook only
# when it trusts the hash, so this also proves the hash.
hook_objects="$(jq -c '[.[] | select(.object.harness == "codex") | {event, source: .object.source, delegateId: .object.delegateId}]' "$main/hooks.json" 2>/dev/null || echo '[]')"
if jq -e 'any(.[]; .event == "session-start")' <<<"$hook_objects" >/dev/null; then
  check hook-runs-ravel pass "the session-start handler received a hook object of the codex adapter" "$hook_objects"
else
  check hook-runs-ravel fail "no handler received a hook object of the codex adapter" "$hook_objects"
fi

# 3. The context of the hooks reaches the model: the first reply quotes the
# canary of the session-start handler and of the prompt handler.
first="$(reply main 2)"
seen="$(jq -c -n --arg r "$first" --arg s "$session_canary" --arg p "$prompt_canary" \
  '{sessionCanary: ($r | contains($s)), promptCanary: ($r | contains($p))}')"
if jq -e '.sessionCanary and .promptCanary' <<<"$seen" >/dev/null; then
  check hook-context-reaches-model pass "the first reply quotes both canaries" "$seen"
else
  check hook-context-reaches-model fail "the first reply lacks a canary" "$seen"
fi

# 4. The native sources of SessionStart, and the source that each handler
# received, in the order of the runs.
sources="$(for name in main resume fork; do
  dir="$report/runs/$name"
  [[ -f "$dir/native.json" ]] || continue
  jq -c --arg run "$name" --slurpfile hooks "$dir/hooks.json" '{run: $run,
    native: [.[] | select(.probe == "SessionStart") | .payload.source],
    handler: [$hooks[0][] | select(.event == "session-start") | .object.source]}' "$dir/native.json"
done | jq -s -c .)"
if jq -e '
  any(.[]; .run == "main" and (. as $r | all("startup", "compact", "clear"; . as $s | ($r.native | index($s)) and ($r.handler | index($s)))))
  and any(.[]; .run == "resume" and (.native | index("resume")) and (.handler | index("resume")))' <<<"$sources" >/dev/null; then
  check session-start-sources pass "startup, compact and clear reached the main run, and resume the resumed run" "$sources"
else
  check session-start-sources fail "a source of startup, compact, clear or resume is missing" "$sources"
fi
fork_native="$(jq -c '[.[] | select(.run == "fork") | .native[]]' <<<"$sources")"
fork_handler="$(jq -c '[.[] | select(.run == "fork") | .handler[]]' <<<"$sources")"
fork_obs="$(jq -c -n --argjson n "$fork_native" --argjson h "$fork_handler" '{native: $n, handler: $h}')"
if jq -e '(.native | index("fork")) and (.handler | index("resume")) and ((.handler | index("fork")) | not)' <<<"$fork_obs" >/dev/null; then
  check fork-gives-resume pass "Codex reported fork, and the handler received resume" "$fork_obs"
else
  check fork-gives-resume fail "the fork run lacks a native fork or a handler resume" "$fork_obs"
fi

# 5. The applied skill in each reply: the first, after a compaction, after a
# clear, and in the resumed and the forked session.
if sealed "$first"; then
  check skill-first-reply pass "the first reply ends with the seal"
else
  check skill-first-reply fail "the first reply does not end with the seal" "$(jq -c -n --arg r "$first" '{reply: $r}')"
fi
compacted="$(jq '[.[] | select(.method == "item/completed" and .params.item.type == "contextCompaction")] | length' "$main/stream.json" 2>/dev/null || echo 0)"
after="$(reply main 4)"
if ((compacted > 0)) && sealed "$after"; then
  check skill-after-compaction pass "after $compacted compaction, the reply ends with the seal" "$(jq -c -n --arg r "$after" '{reply: $r}')"
else
  check skill-after-compaction fail "compactions: $compacted; the reply after the compaction does not end with the seal" "$(jq -c -n --arg r "$after" '{reply: $r}')"
fi
cleared="$(reply main 6)"
if sealed "$cleared"; then
  check skill-after-clear pass "after a clear, the reply ends with the seal" "$(jq -c -n --arg r "$cleared" '{reply: $r}')"
else
  check skill-after-clear fail "after a clear, the reply does not end with the seal" "$(jq -c -n --arg r "$cleared" '{reply: $r}')"
fi
resumed="$(reply resume 1)"
forked="$(reply fork 1)"
continuations="$(jq -c -n --arg resume "$resumed" --arg fork "$forked" '{resumeReply: $resume, forkReply: $fork}')"
if sealed "$resumed" && sealed "$forked"; then
  check skill-in-continuations pass "the replies of the resumed and the forked session end with the seal" "$continuations"
else
  check skill-in-continuations fail "a reply of the resumed or the forked session does not end with the seal" "$continuations"
fi

# 6. The delegates. A native probe maps each delegate to its agent type. The
# reply of each comes from the hook object of Ravel's delegate-reply handler.
types="$(jq -c '[.[] | select(.probe == "SubagentStart" or .probe == "SubagentStop") | {key: (.payload.agent_id // ""), value: (.payload.agent_type // "")}] | from_entries' "$main/native.json" 2>/dev/null || echo '{}')"
delegates="$(jq -c --argjson types "$types" '
  [.[] | select(.event == "delegate-start") | .object.delegateId] as $started
  | [.[] | select(.event == "delegate-reply") | {id: .object.delegateId, reply: (.object.reply // "")}] as $replies
  | [$started[] | . as $id | {id: $id, agentType: ($types[$id] // null),
      reply: ([$replies[] | select(.id == $id) | .reply] | last // "")}]' "$main/hooks.json" 2>/dev/null || echo '[]')"
hook_texts="$(jq -c '[.[] | select(.method == "hook/completed" and .params.run.eventName == "subagentStart") | [.params.run.entries[]?.text] | join("\n")]' "$main/stream.json" 2>/dev/null || echo '[]')"
delegate_obs() {
  jq -c --arg type "$1" --arg canary "$delegate_canary" --argjson hooks "$hook_texts" '
    [.[] | select(.agentType == $type)] as $d
    | {delegates: $d, quotesCanary: any($d[]; .reply | contains($canary)),
       subagentStartNotificationsHoldDelegatePreamble: [$hooks[] | contains("Ravel skill delivery for a delegate")]}' <<<"$delegates"
}
default_obs="$(delegate_obs default)"
role_obs="$(delegate_obs auditor)"
default_reply="$(jq -r '.delegates | map(.reply) | last // ""' <<<"$default_obs")"
role_reply="$(jq -r '.delegates | map(.reply) | last // ""' <<<"$role_obs")"
if jq -e '.delegates | length > 0' <<<"$default_obs" >/dev/null && sealed "$default_reply"; then
  check skill-in-delegate pass "a delegate without a role started, and its reply ends with the seal" "$default_obs"
else
  check skill-in-delegate fail "no reply of a delegate without a role ends with the seal" "$default_obs"
fi
if jq -e '.delegates | length > 0' <<<"$role_obs" >/dev/null && sealed "$role_reply"; then
  check skill-in-role-delegate pass "a delegate of the role auditor started, and its reply ends with the seal" "$role_obs"
else
  check skill-in-role-delegate fail "no reply of a delegate of the role auditor ends with the seal" "$role_obs"
fi
# The canary of the delegate-start handler reaches the delegate only in the
# output of Ravel's own SubagentStart hook, which opens with the delegate
# preamble. The role's developer message holds no skill.
if jq -e '.quotesCanary' <<<"$role_obs" >/dev/null; then
  check delegate-preamble pass "the delegate of the role auditor quotes the canary of the SubagentStart hook" "$role_obs"
else
  check delegate-preamble fail "the delegate of the role auditor does not quote the canary of the SubagentStart hook" "$role_obs"
fi

# 7. An available skill file and its supporting resource, read outside the
# working directory, and the word that the resource holds.
record_file="$(cat "$main/delivery-path" 2>/dev/null || true)"
skill_file="" skill_dir=""
if [[ -n "$record_file" && -f "$main/delivery/$(basename "$record_file")" ]]; then
  skill_file="$(jq -r '.available[] | select(.id == "trial:vault-word") | .file' "$main/delivery/$(basename "$record_file")")"
  skill_dir="$(jq -r '.available[] | select(.id == "trial:vault-word") | .directory' "$main/delivery/$(basename "$record_file")")"
fi
commands="$(jq -c '[.[] | select(.method == "item/completed" and .params.item.type == "commandExecution") | .params.item.command // ""]' "$main/stream.json" 2>/dev/null || echo '[]')"
resource="$(jq -c -n --argjson commands "$commands" --arg file "$skill_file" --arg dir "$skill_dir" --arg work "$work" \
  --arg r "$first" --arg word "$vault_word" '
  def plain: gsub("/private/"; "/");
  {skillFile: $file, readsSkillFile: ($file != "" and any($commands[]; plain | contains($file | plain))),
   readsResource: ($dir != "" and any($commands[]; plain | contains(($dir + "/vault/word.txt") | plain))),
   outsideWorkingDirectory: ($file != "" and (($file | plain | startswith($work | plain)) | not)),
   replyHoldsWord: ($r | contains($word)), commands: $commands}')"
if jq -e '.readsSkillFile and .readsResource and .outsideWorkingDirectory and .replyHoldsWord' <<<"$resource" >/dev/null; then
  check available-skill-read pass "the agent read the skill file and its resource outside the working directory" "$resource"
else
  check available-skill-read fail "the agent did not read both files, or the reply lacks the word" "$resource"
fi

# --- The report -------------------------------------------------------------

# An observation of the harness, not of Ravel: the runs whose app-server the
# client ended after the end of its input.
terminated="$(for name in main resume fork; do
  if [[ -f "$report/runs/$name/terminated" ]]; then printf '%s\n' "$name"; fi
done | jq -R . | jq -s -c .)"
[[ "$terminated" == "[]" ]] || note "the client ended the app-server after the end of its input in the runs $(jq -r 'join(", ")' <<<"$terminated")"

models="$(cat "$report"/runs/{main,resume,fork}/stream.json 2>/dev/null | jq -s -c '[.[][] | .result.model? // empty] | unique')"
runs="$(for name in main resume fork; do
  dir="$report/runs/$name"
  [[ -d "$dir" ]] || continue
  jq -c -n --arg run "$name" --arg status "$(cat "$dir/ravel.status")" --arg result "$(cat "$dir/ravel.stdout" 2>/dev/null)" \
    --arg record "$(cat "$dir/delivery-path" 2>/dev/null)" --arg shell "$(cat "$dir/shell" 2>/dev/null)" \
    --slurpfile steps <(cat "$dir/steps.json" 2>/dev/null || echo '[]') \
    '{run: $run, ravelStatus: ($status | tonumber), result: $result, deliveryRecord: $record, shell: $shell,
      steps: [$steps[0][] | {op, threadId, turnId, status, error}]}'
done | jq -s -c .)"
jq -s --arg version "$version" --arg model "$model" --arg effort "$effort" --argjson models "$models" \
  --argjson runs "$runs" --argjson terminated "$terminated" --arg shell "$trial_shell" '
  { harness: "codex", version: $version, requestedModel: $model, effort: $effort, models: $models,
    mode: "codex app-server, driven over its protocol by scripts/codex-trial-client.py",
    modeReason: "the interactive Codex is a client of the same app-server and needs a terminal; the app-server takes every -c option of the launch, and its thread/start with the source clear is the interactive /clear",
    shell: $shell, runs: $runs, endedAfterEndOfInput: $terminated,
    checks: ., failed: [.[] | select(.status != "pass") | .id] }' "$checks" >"$report/report.json"

failed="$(jq '.failed | length' "$report/report.json")"
total="$(jq '.checks | length' "$report/report.json")"
note "Codex $version; models $(jq -r '.models | join(", ")' "$report/report.json"); report $report/report.json"
if ((failed > 0)); then
  fail "$failed of $total checks failed: $(jq -r '.failed | join(", ")' "$report/report.json")"
fi
note "passed all $total checks"
