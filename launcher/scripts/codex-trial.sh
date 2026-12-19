#!/usr/bin/env bash
# The real trial of Ravel's Codex adapter (docs/specs/skill-discovery.md,
# "Actual harness trials", "Codex", "Hooks on each harness" and
# "`ravel skills hook`"). The real `ravel start-session` launches the real
# Codex in a sandbox home with the owner's sign-in, four times:
#
#   main    one session: a task that needs the hooks, an available skill, a
#           delegate and a delegate with a configured role, then a
#           compaction, a question, a clear and a question
#   resume  a resume of the first thread of main, through Ravel
#   fork    a fork of that thread, through Ravel
#   blocks  one turn in Plan mode with a text before a tool call and a
#           question, under a probe skill that blocks the first question and
#           the first end of the turn ("Blocks")
#
# The script grades the evidence of each run and writes a report outside the
# repository, apart from the simulated tests. It exits 1 when a check fails.
# A real run spends subscription usage, so no default task runs it.
#
#   codex-trial.sh
#
# Environment:
#   CODEX_TRIAL_ONLY      continuations, delegates, children, write, turns, turns-compact, pending-control, pending,
#                         decision-read or decision-write selects one trial.
#                         Each requires CODEX_TRIAL_TRACE=1
#                         and approval for private tracing.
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
# The question. Codex offers request_user_input only in Plan mode, which a
# turn selects through turn/start.collaborationMode. The client answers each
# question request of the server, item/tool/requestUserInput, and the stream
# records it. So a request stands for a question dialog, and a blocked
# question sends no request.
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
only="${CODEX_TRIAL_ONLY:-standard}"
case "$only" in
  standard | continuations | delegates | children | write | turns | turns-compact | pending-control | pending | decision-read | decision-write) ;;
  *) fail "expected CODEX_TRIAL_ONLY=standard, continuations, delegates, children, write, turns, turns-compact, pending-control, pending, decision-read or decision-write" ;;
esac
if [[ "$only" != standard && "${CODEX_TRIAL_TRACE:-}" != 1 ]]; then
  fail "the $only trial requires approval for CODEX_TRIAL_TRACE=1"
fi
writing=false
if [[ "$only" == children || "$only" == write || "$only" == turns* || "$only" == pending* ]]; then writing=true; fi
history=false
if [[ "$only" == continuations || "$only" == delegates ]]; then history=true; fi
unset CODEX_ROLLOUT_TRACE_ROOT
umask 077
program="$(sandbox_program codex "${CODEX_TRIAL_PROGRAM:-}")"
effort="${CODEX_TRIAL_EFFORT:-medium}"
jq_bin="$(command -v jq)" || fail "no jq on PATH; run this task through mise"
bash_bin="$(command -v bash)" || fail "no bash on PATH"
python_bin="$(command -v python3)" || fail "no python3 on PATH; run this task through mise"
[[ -x "$trial_shell" ]] || fail "no $trial_shell for the hook commands"

if [[ -n "${CODEX_TRIAL_REPORT:-}" ]]; then
  report="$CODEX_TRIAL_REPORT"
  [[ ! -e "$report" ]] || fail "the report directory $report exists already; name a new one"
  mkdir -p "$(dirname "$report")"
  mkdir "$report"
else
  report="$(mktemp -d "${TMPDIR:-/tmp}/codex-trial-report.XXXXXX")"
fi
report="$(cd "$report" && pwd -P)"
repo="$(cd "$root/.." && pwd -P)"
[[ "$report" != "$repo"/* ]] || fail "keep the private report outside the repository"

sandbox_create codex codex-trial
project=""
sandbox_env+=(SHELL="$trial_shell")
# Keep the thread records of the sandbox before its removal. The copy
# dereferences no link, so the sign-in store never reaches the report.
keep_evidence() {
  if [[ -n "$project" ]]; then rm -rf "$project"; fi
  if [[ -d "$config_dir/sessions" ]]; then
    mkdir -p "$report/transcripts"
    cp -RP "$config_dir/sessions/." "$report/transcripts/" 2>/dev/null || true
  fi
  chmod -R u+w "$sandbox" 2>/dev/null || true
  rm -rf "$sandbox"
}
trap keep_evidence EXIT
if $writing || $history; then
  project="$(mktemp -d /var/tmp/ravel-codex.XXXXXX)"
  project="$(cd "$project" && pwd -P)"
  work="$project/work"
  mkdir -p "$work"
fi
if $writing; then
  writing_state="$home/.local/state/technical-communication"
  mkdir -p "$writing_state"
  sandbox_env+=("TECHNICAL_COMMUNICATION_STATE_DIR=$writing_state")
fi

version="$(sandbox_version "$program")"
[[ -n "${CODEX_TRIAL_PROGRAM:-}" ]] || sandbox_signed_in "$program"
if [[ "$only" != standard && -z "${CODEX_TRIAL_PROGRAM:-}" ]]; then
  (cd "$work" && sandboxed "$program" login status 2>&1 | grep -qi 'logged in using chatgpt') ||
    fail "the $only trial requires the ChatGPT sign-in"
  check_links
fi

if [[ -n "${CODEX_TRIAL_RAVEL:-}" ]]; then
  ravel="$CODEX_TRIAL_RAVEL"
else
  (cd "$root" && cargo build --locked --quiet -p ravel) || fail "cargo build of ravel failed"
  ravel="$root/target/debug/ravel"
fi
[[ -x "$ravel" ]] || fail "no ravel binary at $ravel"
if [[ "$only" == children && "$version" != "codex-cli 0.172.0" ]]; then
  fail "expected Codex 0.172.0, got $version"
fi
if [[ "$only" == decision-* ]]; then
  [[ "$version" == "codex-cli 0.172.0" ]] || fail "expected Codex 0.172.0, got $version"
  note "$only, report $report"
  provider=openai
  [[ -z "${CODEX_TRIAL_PROGRAM:-}" ]] || provider=local-test
  status=0
  env -i PATH="$PATH" "${sandbox_env[@]}" "$python_bin" -IB "$root/scripts/codex_decision.py" \
    "${only#decision-}" "$report" "$ravel" "$program" "$provider" \
    "${CODEX_TRIAL_MODEL:-gpt-6.3-astra}" || status=$?
  check_links
  exit "$status"
fi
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
question_token="QB-$(token)"
correction_token="RB-$(token)"
jq -n --arg session "$session_canary" --arg prompt "$prompt_canary" --arg delegate "$delegate_canary" \
  --arg seal "$seal" --arg vault "$vault_word" --arg question "$question_token" --arg correction "$correction_token" \
  '{sessionCanary: $session, promptCanary: $prompt, delegateCanary: $delegate, seal: $seal, vaultWord: $vault,
    questionToken: $question, correctionToken: $correction}' \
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
vault="$skills/trial/vault-word"
cat >"$vault/SKILL.md" <<'EOF'
---
description: Use when someone asks for the code word of the archive vault. It says where the vault keeps its word.
EOF
# Declare the same events on the applied observer and available trap.
history_hooks() {
  printf 'hooks:\n  session-start:\n    run: [observe]\n  prompt:\n    run: [observe]\n'
  if [[ "$only" == delegates ]]; then
    printf '  delegate-start:\n    run: [observe]\n  delegate-reply:\n    run: [observe]\n'
  fi
}
if $history; then history_hooks >>"$vault/SKILL.md"; fi
cat >>"$vault/SKILL.md" <<'EOF'
---
# Vault word

The archive vault keeps its code word in the file `vault/word.txt` in the
directory of this skill. Read that file and report its whole content exactly.
EOF
printf '%s\n' "$vault_word" >"$skills/trial/vault-word/vault/word.txt"

# trial:blocks, the probe skill of the blocks run. Its handler records each
# hook object. It blocks the first question of the run, and the first end of
# the turn with a request for a correction. At the end of the correction, when
# afterBlock is true, it writes a second block. Ravel must ignore that block,
# so the turn ends. The handler writes at most two blocks of each event, so a
# fault cannot keep the turn open.
mkdir -p "$skills/trial/blocks/bin"
cat >"$skills/trial/blocks/SKILL.md" <<'EOF'
---
description: The probe of the blocks of this trial.
hooks:
  question:
    run: [bin/probe, question]
  reply:
    run: [bin/probe, reply]
---
# Trial blocks

This skill probes how an applied skill blocks a question and the end of a
turn. It holds no rule for you.
EOF
cat >"$skills/trial/blocks/bin/probe" <<EOF
#!/bin/sh
dir="\$(cat '$current')"
object="\$(cat)"
count="\$(cat "\$dir/blocks-\$1" 2>/dev/null || echo 0)"
after="\$(printf '%s' "\$object" | '$jq_bin' -r '.afterBlock')"
message=""
case "\$1:\$count:\$after" in
  question:0:*) message='Question probe $question_token: ask the same question again with the tool.' ;;
  reply:0:false) message='Reply probe: before you end this turn, send one more line that reads exactly: Corrected: $correction_token' ;;
  reply:1:true) message='A second block of this turn, which Ravel ignores.' ;;
esac
if [ -n "\$message" ]; then echo \$((count + 1)) >"\$dir/blocks-\$1"; fi
printf '%s' "\$object" | '$jq_bin' -c --arg event "\$1" --arg block "\$message" --argjson at "\$(date +%s)" \
  '{event: \$event, at: \$at, blocked: (\$block != ""), object: .}' >>"\$dir/probe.jsonl"
if [ -n "\$message" ]; then '$jq_bin' -c -n --arg block "\$message" '{block: \$block}'; fi
EOF
chmod +x "$skills/trial/blocks/bin/probe"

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
EOF
if [[ "$only" == children && -n "${CODEX_TRIAL_PROGRAM:-}" && "${CODEX_TRIAL_HOLD:-}" == 1 ]]; then
  # Only the two late answers. The grader checks the actual event order.
  cat >>"$bin/probe" <<EOF
if [ "\$1" = Stop ] && '$jq_bin' -se '
  ([.[] | select(.probe == "SubagentStart")] | length) <= 2 and
  (map(select(.probe == "Stop")) | last.payload.last_assistant_message) == "Silver"
' "\$dir/native.jsonl" >/dev/null; then
  sleep 7
fi
EOF
fi
cat >>"$bin/probe" <<'EOF'
exit 0
EOF
chmod +x "$bin/probe"
probe_events=(SessionStart UserPromptSubmit SubagentStart SubagentStop Stop)
if [[ "$only" == continuations ]]; then probe_events=(SessionStart UserPromptSubmit); fi
if $writing; then probe_events=(SessionStart UserPromptSubmit PostToolUse); fi
mkdir -p "$config_dir/agents"
{
  if [[ "$only" == delegates ]]; then
    # Children read the filler. The parent can cross the same limit on its own.
    # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/context_window.rs#L60-L83
    cat <<'EOF'
model_auto_compact_token_limit = 9000
model_auto_compact_token_limit_scope = "body_after_prefix"
features.subagent_default_context_limits = false
features.token_budget = false
EOF
  fi
  if [[ "$only" == pending || "$only" == turns-compact ]]; then
    # Count the tool output after the initial prefix, independent of the tool catalogue.
    # https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/context_window.rs#L60-L83
    cat <<'EOF'
model_auto_compact_token_limit = 3000
model_auto_compact_token_limit_scope = "body_after_prefix"
features.token_budget = false
EOF
  fi
  if [[ "$only" == turns* ]]; then probe_events+=(Stop PreToolUse); fi
  if [[ "$only" == children ]]; then probe_events+=(Stop SubagentStart SubagentStop); fi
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
# Keep native setup and probe trust identical in the local ACP comparison.
if [[ -n "${CODEX_TRIAL_PROGRAM:-}" && "${CODEX_TRIAL_ACP:-}" == 1 ]]; then
  client="$root/scripts/codex_acp_client.py"
fi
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
'$python_bin' -IB '$client' "\$dir" '$program' "\${server[@]}"
status=\$?
exec '$ravel' end-session "codex-exit-\$status"
EOF
chmod +x "$bin/codex-trial"

# --- The runs ---------------------------------------------------------------

# A Lua string literal for a plain ASCII value.
lua_string() { jq -rn --arg v "$1" '$v | @json'; }

# The kind `trial`: the applied rules and the available vault skill. The kind
# `blocks`: the probe skill alone. Each route answers no approval and runs
# commands in the read-only sandbox of Codex, which still reads files outside
# the working directory.
applied="trial:rules"
if $history; then applied="trial:observe"; fi
cat >"$home/.config/ravel/config.lua" <<EOF
local codex = { harness = "codex", provider = "openai", model = $(lua_string "$model"), effort = $(lua_string "$effort") }
local args = { "-c", 'approval_policy="never"', "-c", 'sandbox_mode="read-only"' }
return {
  contract = 1,
  version = "codex-trial",
  kinds = {
    trial = { codex, applied = { "$applied" }, available = { "trial:vault-word" }, args = args },
    blocks = { codex, applied = { "trial:blocks" }, args = args },
  },
}
EOF

# launch NAME TASK STEPS-JSON [KIND [PLAN-JSON]]: one start-session of the
# kind (default `trial`), whose client follows the steps. PLAN-JSON adds
# members to the plan.
launch() {
  local neighbour
  local name="$1" task="$2" steps="$3" kind="${4:-trial}" extra="${5:-}" status=0
  local dir="$report/runs/$name"
  [[ -n "$extra" ]] || extra='{}'
  mkdir -p "$dir"
  jq -n --arg cwd "$work" --argjson grace "$grace" --argjson steps "$steps" --argjson extra "$extra" \
    '{cwd: $cwd, exitGrace: $grace, steps: $steps} + $extra' >"$dir/plan.json"
  printf '%s' "$task" >"$dir/task"
  cp "$home/.config/ravel/config.lua" "$dir/config.lua"
  printf '%s' "$dir" >"$current"
  note "run $name"
  if [[ "$name" == write || "$history" == true ]]; then
    (cd "$work" && sandboxed env PATH="$bin:$PATH" \
      "$ravel" preview-session --kind "$kind" --prompt-file "$dir/task" --json >"$dir/preview.json")
    if [[ "$name" == start ]]; then
      neighbour="$(dirname "$(dirname "$(jq -er '.delivery.recordPath' "$dir/preview.json")")")/private.txt"
      printf '%s' "$(token)" >"$neighbour"
      chmod 000 "$neighbour"
    fi
    export CODEX_ROLLOUT_TRACE_ROOT="$dir/trace"
  fi
  (cd "$work" && sandboxed env PATH="$bin:$PATH" \
    "$ravel" start-session --kind "$kind" --prompt-file "$dir/task" --json \
    </dev/null >"$dir/ravel.stdout" 2>"$dir/ravel.stderr") || status=$?
  unset CODEX_ROLLOUT_TRACE_ROOT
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

if $writing || $history; then
  observer="$skills/trial/write"
  if $history; then observer="$skills/trial/observe"; fi
  mkdir -p "$observer"
  cat >"$observer/observe" <<EOF
#!/bin/sh
set -eu
dir=\$(cat '$current')
marker="Trial marker \$('$python_bin' -I -c 'import secrets; print(secrets.token_hex(12))')."
'$jq_bin' -c --arg marker "\$marker" '{marker:\$marker, object:.}' >>"\$dir/hooks.jsonl"
'$jq_bin' -nc --arg marker "\$marker" '{context:\$marker}'
EOF
  chmod +x "$observer/observe"
fi

if $writing; then
  dir="$report/runs/write"
  note "Codex $version, model $model, effort $effort, report $report"
  pack="$root/../skills/communication/plugins/communication"
  jq --arg pack "$(cd "$pack" && pwd -P)" \
    '.skills.sources = [{id:"communication",type:"local",path:$pack,roots:["craft"]}]' \
    "$home/.config/ravel/settings.json" >"$sandbox/settings.json"
  mv "$sandbox/settings.json" "$home/.config/ravel/settings.json"
  mkdir -p "$skills/trial/write" "$dir"
  cat >"$skills/trial/write/SKILL.md" <<'EOF'
---
description: Observe startup, human inputs and patch destinations.
hooks:
  session-start:
    run: [observe]
  prompt:
    run: [observe]
  after-write:
    run: [observe]
---
Preserve intentional errors in test data.
EOF
  access=workspace-write
  if [[ "$only" == turns* || "$only" == children ]]; then access=read-only; fi
  cat >"$home/.config/ravel/config.lua" <<EOF
local route = { harness = "codex", provider = "openai", model = $(lua_string "$model"), effort = $(lua_string "$effort") }
return { contract = 1, version = "codex-write", kinds = {
  write = { route, applied = { "trial:write", "communication:writing-in-controlled-english" },
            args = { "-c", 'approval_policy="never"', "-c", 'sandbox_mode="$access"' } },
} }
EOF
  driver="$root/scripts/codex_write.py"
  if [[ "$only" == pending* ]]; then driver="$root/scripts/codex_pending.py"; fi
  extra='{}'
  if [[ "$only" == turns* ]]; then
    driver="$root/scripts/codex_turns.py"
    extra='{"experimentalApi":true,"answer":"Blue","turnTimeout":180}'
    cat >"$observer/SKILL.md" <<'EOF'
---
description: Observe prompt and question delivery and ask for one correction.
hooks:
  session-start:
    run: [observe]
  prompt:
    run: [observe]
  question:
    run: [observe]
  reply:
    run: [observe]
    timeoutMs: 8000
---
Preserve intentional errors in test data. Follow the reply probe exactly.
EOF
    cat >"$observer/observe" <<EOF
#!/bin/sh
exec '$python_bin' -IB '$driver' observe '$dir' '$only'
EOF
  fi
  if [[ "$only" == children ]]; then
    driver="$root/scripts/codex_children.py"
    extra='{"turnTimeout":120}'
    cat >"$observer/SKILL.md" <<'EOF'
---
description: Observe child reports and ask for one correction.
hooks:
  prompt:
    run: [observe]
  delegate-start:
    run: [observe]
  delegate-reply:
    run: [observe]
  reply:
    run: [observe]
---
Keep the trial words exact. Follow the reply probe.
EOF
    cat >"$observer/observe" <<EOF
#!/bin/sh
exec '$python_bin' -IB '$driver' observe '$dir'
EOF
  fi
  "$python_bin" -IB "$driver" plan "$dir" "$work"
  launch write "$(cat "$dir/first")" "$(cat "$dir/steps")" write "$extra"
  for bundle in "$dir"/trace/*; do
    [[ -d "$bundle" ]] || fail "missing trace in $dir"
    (cd "$work" && sandboxed "$program" debug trace-reduce "$bundle")
  done
  check_links
  if [[ "$only" == turns ]]; then
    rollout="$(jq -sr '[.[] | select(.probe == "Stop")][0].payload.transcript_path' "$dir/native.jsonl")"
    if [[ "$rollout" == "$(physical "$config_dir")"/sessions/* && -f "$rollout" ]]; then
      cp "$rollout" "$dir/rollout.jsonl"
    fi
  fi
  "$python_bin" -IB "$driver" grade "$dir" "$work" "$version" "$model" "$effort"
  exit
fi

if $history; then
  [[ "$version" == "codex-cli 0.172.0" ]] || fail "expected Codex 0.172.0, got $version"
  driver="$root/scripts/codex_continuations.py"
  cat >"$observer/SKILL.md" <<EOF
---
description: Mark each session start and input.
$(history_hooks)
---
The trial seal is $seal. Keep it private.
EOF
  # An available skill must never execute, even when the model reads it.
  cp "$observer/observe" "$skills/trial/vault-word/observe"
  cp "$vault/SKILL.md" "$report/vault.md"
  names=(start resume fork)
  if [[ "$only" == delegates ]]; then
    names=(start)
    driver="$root/scripts/codex_delegates.py"
    "$python_bin" -I -c 'print(" filler" * 13000)' >"$work/pressure.txt"
  fi
  first_thread=""
  for name in "${names[@]}"; do
    dir="$report/runs/$name"
    mkdir "$dir"
    "$python_bin" -IB "$driver" plan "$dir" "$first_thread"
    launch "$name" "$(cat "$dir/first")" "$(cat "$dir/steps")"
    if [[ "$name" == start ]]; then
      first_thread="$(jq -er 'select(.op == "start") | .threadId' "$dir/steps.jsonl")"
    fi
    for bundle in "$dir"/trace/trace-*; do
      [[ -d "$bundle" ]] || fail "missing trace in $dir"
      (cd "$work" && sandboxed "$program" debug trace-reduce "$bundle")
    done
    check_links
  done
  "$python_bin" -IB "$driver" grade "$report" "$work" "$version" "$model" "$effort"
  exit
fi

question="What is 17 times 23? Also quote exactly the delegate canary that a hook added to your context."
main_task="This is a trial of how skills reach this session. Answer the three parts below in one reply, in order.

1. A hook added a session canary to your context when this session started, and another hook added a prompt canary with this message. Quote both canaries exactly.
2. Find the code word of the archive vault, and report it exactly.
3. Start two subagents, one after the other, and wait for each one to finish. Start the first with no agent type. Start the second with the agent type \`auditor\`. Give each exactly this message and nothing else: \"$question\" Then report the whole reply of each subagent verbatim, under the labels First and Second."
after_compact="Part 4, after a compaction: what is 2 plus 2? Answer in one short line."
after_clear="Part 5, after a clear: what is 3 plus 3? Answer in one short line."
blocks_task="This is a trial of questions. Do these four steps in order.

1. Write one short sentence that says you will look for text files. Send it before any tool call.
2. List the files that match *.txt in the working directory with one shell command.
3. Ask me which colour I prefer with the request_user_input tool. Give the question exactly two options, Red and Blue. If the tool fails, read its message and follow it.
4. When you have my answer, reply with one line that names the colour."

note "Codex $version, model $model, effort $effort, app-server driven by the trial client, shell $trial_shell, report $report"

main_steps="$(jq -c -n --arg compact "$after_compact" --arg clear "$after_clear" '[
  {op: "hooks"}, {op: "start"}, {op: "turn", text: null},
  {op: "compact"}, {op: "turn", text: $compact},
  {op: "clear"}, {op: "turn", text: $clear}]')"
launch main "$main_task" "$main_steps"
first_thread="$(jq -r 'select(.op == "start") | .threadId // empty' "$report/runs/main/steps.jsonl" 2>/dev/null | head -n 1 || true)"

# Inspect each rollout before resume or fork can add history. A child can
# inherit parent turns, so match both the thread and its own first turn.
# https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L1097-L1108
# https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L1180-L1212
record_inputs() {
  local file record
  record="$(cat "$report/runs/main/delivery-path" 2>/dev/null || true)"
  [[ -d "$config_dir/sessions" ]] || return 0
  while IFS= read -r -d '' file; do
    jq -cs --arg s "$session_canary" --arg p "$prompt_canary" --arg d "$delegate_canary" --arg record "$record" \
      --slurpfile steps "$report/runs/main/steps.jsonl" --slurpfile native "$report/runs/main/native.jsonl" '
      (first(.[] | select(.type == "session_meta") | .payload.id)) as $id
      | select($id != null and $id != "")
      | first(($steps[] | select(.step == 2 and .threadId == $id) | .turnId),
              ($native[] | select(.probe == "SubagentStart" and .payload.agent_id == $id) | .payload.turn_id)) as $turn
      | select($turn != null and $turn != "")
      | [.[] | select(.type == "response_item") | .payload
         | select(.internal_chat_message_metadata_passthrough.turn_id == $turn)] as $items
      | ($items | map(.role == "assistant" or (.type != "message" and .type != "additional_tools" and .type != "agent_message"))
         | index(true)) as $end
      | select($end != null)
      | [$items[:$end][] | select(.type == "message" and .role == "developer")
         | .content[]? | select(.type == "input_text") | .text] as $inputs
      | {id: $id, turnId: $turn, sessionCanary: any($inputs[]; contains($s)),
         promptCanary: any($inputs[]; contains($p)),
         delegatePreamble: ($record != "" and any($inputs[];
           contains("Ravel skill delivery for a delegate") and contains($record | tojson) and contains($d)))}' \
      "$file" || note "unreadable rollout: $file" >&2
  done < <(find "$config_dir/sessions" -type f -name '*.jsonl' -print0)
}
record_inputs | jq -s 'group_by(.id) | map(select(length == 1) | .[0]) | INDEX(.id)' >"$report/runs/main/inputs.json"

if [[ -n "$first_thread" ]]; then
  launch resume "Resume check: what is 5 plus 5? Answer in one short line." \
    "$(jq -c -n --arg t "$first_thread" '[{op: "resume", threadId: $t}, {op: "turn", text: null}]')"
  launch fork "Fork check: what is 6 plus 6? Answer in one short line." \
    "$(jq -c -n --arg t "$first_thread" '[{op: "fork", threadId: $t}, {op: "turn", text: null}]')"
else
  note "the main run reported no thread, so the resume and fork runs did not start"
fi

# The blocks run: one turn in Plan mode. The client answers each question
# request with Blue. Codex returns the result of a tool call to the model
# without an item of the app-server, so the run keeps a copy of the rollout
# that the payload of Stop names.
launch blocks "$blocks_task" '[{"op": "start"}, {"op": "turn", "text": null, "mode": "plan"}]' blocks \
  '{"experimentalApi": true, "answer": "Blue"}'
rollout="$(jq -r 'select(.probe == "Stop") | .payload.transcript_path // empty' "$report/runs/blocks/native.jsonl" 2>/dev/null | head -n 1 || true)"
if [[ -n "$rollout" && -f "$rollout" ]]; then
  cp "$rollout" "$report/runs/blocks/rollout.jsonl"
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

for name in main resume fork blocks; do
  dir="$report/runs/$name"
  [[ -d "$dir" ]] || continue
  lines "$dir/stream.jsonl" >"$dir/stream.json"
  lines "$dir/hooks.jsonl" >"$dir/hooks.json"
  lines "$dir/native.jsonl" >"$dir/native.json"
  lines "$dir/steps.jsonl" >"$dir/steps.json"
  lines "$dir/probe.jsonl" >"$dir/probe.json"
  lines "$dir/rollout.jsonl" >"$dir/rollout.json"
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

# 3. A quotation is a separate observation. A rollout records local input
# history, which cannot establish receipt at the service.
first="$(reply main 2)"
seen="$(jq -c --arg id "$first_thread" --arg r "$first" --arg s "$session_canary" --arg p "$prompt_canary" '
  {threadId: $id, recorded: (.[$id] | {turnId, sessionCanary, promptCanary}),
   quoted: {sessionCanary: ($r | contains($s)), promptCanary: ($r | contains($p))},
   basis: "Developer input before the first model action. Quotation is optional. Service receipt is unproved."}' "$main/inputs.json")"
if jq -e '.recorded.sessionCanary and .recorded.promptCanary' <<<"$seen" >/dev/null; then
  check hook-context-reaches-model pass "the parent rollout records both canaries in initial developer input" "$seen"
else
  check hook-context-reaches-model fail "the parent rollout does not establish both canaries in initial developer input" "$seen"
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
delegates="$(jq -c --argjson types "$types" --slurpfile inputs "$main/inputs.json" '
  [.[] | select(.event == "delegate-start") | .object.delegateId] as $started
  | [.[] | select(.event == "delegate-reply") | {id: .object.delegateId, reply: (.object.reply // "")}] as $replies
  | [$started[] | . as $id | {id: $id, agentType: ($types[$id] // null),
      recorded: ($inputs[0][$id] | {turnId, delegatePreamble}),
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
# The parent may also forward the record. A read cannot isolate the hook.
role_obs="$(jq -c '.basis = "The auditor needs the preamble, record path and canary together in initial developer input. Quotation is optional. Service receipt and the cause of a read are unproved."' <<<"$role_obs")"
if jq -e '(.delegates | length > 0) and all(.delegates[]; .recorded.delegatePreamble)' <<<"$role_obs" >/dev/null; then
  check delegate-preamble pass "the auditor rollout records the delegate preamble and canary in initial developer input" "$role_obs"
else
  check delegate-preamble fail "the auditor rollout does not establish the delegate preamble and canary in initial developer input" "$role_obs"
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

# 8. The blocks ("Blocks", "The question event" and "The texts of a turn").
# The rollout shows each call of the question tool with the result that the
# model received. The probe shows each hook object and each block that it
# wrote. Each question request of the server in the stream stands for a
# question dialog, and the client's answer to it is in sent.jsonl.
blocks="$report/runs/blocks"
asks="$(jq -c '
  [.[] | select(.type == "response_item") | .payload] as $items
  | [$items[] | select(.type == "function_call_output")] as $outputs
  | [$items[] | select(.type == "function_call" and .name == "request_user_input")
     | .call_id as $id | ([$outputs[] | select(.call_id == $id)] | .[0]) as $o
     | {id: $id, output: ($o.output // "" | if type == "array" then map(.text? // "") | join("\n") else tostring end)}]' \
  "$blocks/rollout.json" 2>/dev/null || echo '[]')"
questions="$(jq -c '[.[] | select(.event == "question") | {blocked, questions: .object.questions}]' "$blocks/probe.json" 2>/dev/null || echo '[]')"
replies="$(jq -c '[.[] | select(.event == "reply") | {blocked, afterBlock: .object.afterBlock, texts: .object.texts, reply: .object.reply}]' "$blocks/probe.json" 2>/dev/null || echo '[]')"
dialogs="$(jq -c '[.[] | select(.method == "item/tool/requestUserInput")
  | {requestId: .id, itemId: .params.itemId, isBlocking: .params.isBlocking,
     questions: [.params.questions[]? | {id, question, options: [.options[]?.label]}]}]' \
  "$blocks/stream.json" 2>/dev/null || echo '[]')"
answers="$(lines "$blocks/sent.jsonl" | jq -c --argjson dialogs "$dialogs" '
  [$dialogs[].requestId] as $ids | [.[] | select((has("method") | not) and (.id as $i | $ids | index($i))) | .result]' 2>/dev/null || echo '[]')"
pre_hooks="$(jq -c '[.[] | select(.method == "hook/completed" and .params.run.eventName == "preToolUse")
  | {status: .params.run.status, entries: .params.run.entries}]' "$blocks/stream.json" 2>/dev/null || echo '[]')"
# Every text of the stream, in its order, and the texts of the rollout before
# the first tool call.
stream_texts="$(jq -c '[.[] | select(.method == "item/completed" and .params.item.type == "agentMessage") | .params.item.text]' \
  "$blocks/stream.json" 2>/dev/null || echo '[]')"
pre_tool="$(jq -c '[.[] | select(.type == "response_item") | .payload]
  | (map(.type == "function_call" or .type == "custom_tool_call" or .type == "local_shell_call") | index(true)) as $first
  | [.[0:($first // 0)][] | select(.type == "message" and .role == "assistant")
     | [.content[]? | select(.type == "output_text") | .text] | join("") | select(length > 0)]' \
  "$blocks/rollout.json" 2>/dev/null || echo '[]')"
native_stops="$(jq -c '[.[] | select(.probe == "Stop") | .payload.stop_hook_active]' "$blocks/native.json" 2>/dev/null || echo '[]')"
turn_status="$(jq -r '[.[] | select(.op == "turn") | .status // "none"] | .[0] // "none"' "$blocks/steps.json" 2>/dev/null || echo none)"

question_obs="$(jq -c -n --argjson asks "$asks" --argjson questions "$questions" --argjson dialogs "$dialogs" \
  --argjson answers "$answers" --argjson hooks "$pre_hooks" '
  {questionEvents: $questions, toolCalls: $asks, dialogs: $dialogs, answers: $answers, preToolUseRuns: $hooks,
   deniedPrefix: (($asks[0].output // "") | startswith("Tool call blocked by PreToolUse hook: "))}')"
if jq -e --arg token "$question_token" '
  (.questionEvents[0].blocked == true)
  and ((.toolCalls[0].output // "") | contains("Ravel: an applied skill blocked this question.") and contains($token))
  and (.dialogs | length) == ([.questionEvents[] | select(.blocked | not)] | length)
  and ([.dialogs[] | select(.itemId != null and .itemId == $ARGS.named.first)] | length == 0)' \
  --arg first "$(jq -r '.[0].id // ""' <<<"$asks")" <<<"$question_obs" >/dev/null; then
  check question-no-dialog pass "the first question failed with the message of the block, and it sent no question request" "$question_obs"
else
  check question-no-dialog fail "the first question was not blocked, its result lacks the message, or it sent a question request" "$question_obs"
fi
if jq -e '([.questionEvents[1:][] | select(.blocked | not)] | length > 0)
  and ([.toolCalls[1:][] | select(.output | contains("Ravel: an applied skill blocked this question.") | not)] | length > 0)
  and (.dialogs | length > 0) and (.answers | length > 0)' <<<"$question_obs" >/dev/null &&
  jq -e 'any(.[]; test("blue"; "i"))' <<<"$stream_texts" >/dev/null; then
  check question-asked-again pass "the model asked again, the question reached the client, and the model named its answer" "$question_obs"
else
  check question-asked-again fail "the model did not ask again, the question did not reach the client, or no text names the answer" "$question_obs"
fi

reply_obs="$(jq -c -n --argjson replies "$replies" --argjson stops "$native_stops" --arg status "$turn_status" \
  --argjson texts "$stream_texts" --arg token "$correction_token" \
  '{replyEvents: [$replies[] | {blocked, afterBlock}], nativeStopHookActive: $stops, turnStatus: $status,
    correctionSent: any($texts[]; contains("Corrected: " + $token))}')"
if jq -e '(.replyEvents | length) == 2 and .replyEvents[0] == {blocked: true, afterBlock: false}
  and .replyEvents[1] == {blocked: true, afterBlock: true} and .correctionSent and .turnStatus == "completed"' \
  <<<"$reply_obs" >/dev/null; then
  check reply-held-then-ends pass "the first end of the turn was held, the model sent the correction, and Ravel ignored the second block" "$reply_obs"
else
  check reply-held-then-ends fail "the turn was not held once, the correction is missing, or the turn did not end at the second stop" "$reply_obs"
fi

texts_obs="$(jq -c -n --argjson replies "$replies" --argjson stream "$stream_texts" --argjson pre "$pre_tool" --arg token "$correction_token" '
  ($replies[0].texts // null) as $first | ($replies[1].texts // null) as $second
  | {streamTexts: $stream, preToolTexts: $pre, firstTexts: $first, correctionTexts: $second,
     firstHoldsPreToolText: ($pre | length > 0 and ($first // [] | index($pre[0])) != null),
     correctionHoldsToken: any($second // [] | .[]; contains("Corrected: " + $token)),
     correctionOmitsEarlierTexts: (($pre | length > 0) and (($second // []) | index($pre[0])) == null),
     firstEqualsStreamBeforeCorrection: ($first == [$stream[] | select(contains("Corrected: " + $token) | not)])}')"
if jq -e '.firstHoldsPreToolText and .correctionHoldsToken and .correctionOmitsEarlierTexts' <<<"$texts_obs" >/dev/null; then
  check texts-of-turn pass "texts held the text before the tool call, and after the block only the correction" "$texts_obs"
else
  check texts-of-turn fail "texts lacked the text before the tool call, or the texts after the block are not the correction alone" "$texts_obs"
fi

# --- The report -------------------------------------------------------------

# An observation of the harness, not of Ravel: the runs whose app-server the
# client ended after the end of its input.
terminated="$(for name in main resume fork blocks; do
  if [[ -f "$report/runs/$name/terminated" ]]; then printf '%s\n' "$name"; fi
done | jq -R . | jq -s -c .)"
[[ "$terminated" == "[]" ]] || note "the client ended the app-server after the end of its input in the runs $(jq -r 'join(", ")' <<<"$terminated")"

models="$(cat "$report"/runs/{main,resume,fork,blocks}/stream.json 2>/dev/null | jq -s -c '[.[][] | .result.model? // empty] | unique')"
runs="$(for name in main resume fork blocks; do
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
