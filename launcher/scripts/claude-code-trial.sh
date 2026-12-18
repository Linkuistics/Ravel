#!/usr/bin/env bash
# The real trial of Ravel's Claude Code adapter (docs/specs/skill-discovery.md,
# "Actual harness trials", "Claude Code", "Hooks on each harness" and
# "`ravel skills hook`"). The real `ravel start-session` launches the real
# Claude Code in a sandbox home with the owner's sign-in, six times:
#
#   main    one session of five turns: a task that needs the hooks, an
#           available skill and a delegate, then /compact, a question, /clear
#           and a question
#   resume  a resume of the first session of main, through Ravel
#   fork    a fork of that session, through Ravel
#   budget  a selection of available skills over the documented listing budget
#   blocks  one turn with a text before a tool call and a question, under a
#           probe skill that blocks the first question and the first end of
#           the turn ("Blocks")
#   write   a file with a known finding, the same text with the checker
#           switched off and a denied write
#
# The script grades the evidence of each run and writes a report outside the
# repository, apart from the simulated tests. It exits 1 when a check fails.
# A real run spends subscription usage, so no default task runs it.
#
#   claude-code-trial.sh
#
# Environment:
#   CLAUDE_TRIAL_MODEL    the model of each session (default: sonnet)
#   CLAUDE_TRIAL_ONLY     all (default) runs the six sessions, write just the
#                         file checks, decision two separate traced previews
#                         (decision-read or decision-write for one)
#                         context for history and resume, pending-control or pending
#                         terminal for the interactive question and two turns
#                         timing for input during Read and three reply checks
#                         restart for send now during a correction request
#                         children for late answers, cancellation and interruption
#   CLAUDE_TRIAL_PERCENT  automatic threshold for pending, calibrated from the control
#   CLAUDE_TRIAL_TRACE    1 records private request bodies with separate consent
#   CLAUDE_TRIAL_REPORT   the report directory, which must not exist yet
#                         (default: a new directory under TMPDIR)
# Test seams, used by scripts/claude-code-trial.test.sh and never by an owner:
#   CLAUDE_TRIAL_PROGRAM  the Claude Code program, instead of the one on PATH.
#                         It also skips the sign-in check, because a fake has
#                         none.
#   CLAUDE_TRIAL_RAVEL    the Ravel binary, instead of a build of this checkout.
#   CLAUDE_TRIAL_EXIT_GRACE  the seconds that the wrapper waits for Claude Code
#                         to exit after the end of its input (default: 60)
#
# Terminal mode preserves -- PROMPT. Accept trust for the disposable project,
# answer only the Spring/Autumn form with Enter, wait for the correction to
# finish, send "Reply Next." and after the second correction use /exit.
# The private report records terminal output. Never enter credentials.
# Children mode: after Gold settles, send "Run Cancel." Wait for cancel.txt.waiting
# and the parent's Bronze stop, then press Ctrl+X Ctrl+K twice. Stop the
# retry.txt agent in the panel after Zinc and retry.txt.waiting. After settlement
# send "Run Interrupt." Press Escape at interrupt.txt.waiting, then /exit.
#
# Stream mode. Each session runs `claude -p` with stream-json input and output.
# The interactive mode needs a terminal, and it holds back the settings hooks
# until the owner accepts the workspace trust dialog. A -p session treats the
# folder as trusted. Stream-json input lets one session take /compact and
# /clear between its turns. Claude Code 2.1.322 ignores a positional prompt
# beside stream-json input, so the harness program of the trial is a wrapper.
# It sends Ravel's prompt, the final argument after `--`, as the first message,
# and passes every other argument of Ravel's command line unchanged.
#
# The question. A -p run offers AskUserQuestion only with a permission host
# (https://code.claude.com/docs/en/hooks, "Tools that require user
# interaction"). The blocks run names the MCP tool of
# scripts/claude-code-trial-host.py in --permission-prompt-tool. Hooks run
# before that host, so each call of the host stands for a question dialog.
set -euo pipefail
IFS=$'\n\t'
umask 077

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

fail() {
  printf 'claude-code-trial: %s\n' "$*" >&2
  exit 1
}

note() {
  printf 'claude-code-trial: %s\n' "$*"
}

[[ $# -eq 0 ]] || fail "usage: claude-code-trial.sh (no arguments; see the environment in the header)"

sandbox_label="claude-code-trial"
# shellcheck source=scripts/harness-sandbox.sh
source "$root/scripts/harness-sandbox.sh"
sandbox_refuse_inherited claude
program="$(sandbox_program claude "${CLAUDE_TRIAL_PROGRAM:-}")"
model="${CLAUDE_TRIAL_MODEL:-sonnet}"
only="${CLAUDE_TRIAL_ONLY:-all}"
pending=false
case "$only" in
  pending|pending-control) pending=true ;;
esac
interactive=false
if [[ "$only" == terminal || "$only" == timing || "$only" == restart || "$only" == children ]]; then interactive=true; fi
history=false
if [[ "$only" == context || "$pending" == true || "$interactive" == true ]]; then
  history=true
  model="claude-sonnet-5-5"
fi
[[ "$only" == all || "$only" == write || "$history" == true || "$only" == decision ||
  "$only" == decision-read || "$only" == decision-write ]] ||
  fail "CLAUDE_TRIAL_ONLY must be all, write, terminal, timing, restart, children, context, pending-control, pending, decision, decision-read or decision-write"
trace="${CLAUDE_TRIAL_TRACE:-0}"
[[ "$trace" == 0 || "$trace" == 1 ]] || fail "CLAUDE_TRIAL_TRACE must be 0 or 1"
if [[ ( "$only" == decision* || "$history" == true ) && "$trace" != 1 ]]; then
  fail "$only needs separate consent for private tracing and CLAUDE_TRIAL_TRACE=1"
fi
if [[ "$interactive" == true && -z "${CLAUDE_TRIAL_PROGRAM:-}" && ! -t 0 ]]; then
  fail "$only needs an interactive terminal"
fi
if [[ "$only" == pending && ! "${CLAUDE_TRIAL_PERCENT:-}" =~ ^[1-9][0-9]?(\.[0-9]+)?$ ]]; then
  fail "pending needs CLAUDE_TRIAL_PERCENT from the control"
fi
jq_bin="$(command -v jq)" || fail "no jq on PATH; run this task through mise"
bash_bin="$(command -v bash)" || fail "no bash on PATH"
python_bin="$(command -v python3)" || fail "no python3 on PATH; run this task through mise"
host="$root/scripts/claude-code-trial-host.py"

# The report directory outlives the sandbox.
if [[ -n "${CLAUDE_TRIAL_REPORT:-}" ]]; then
  report="$CLAUDE_TRIAL_REPORT"
  [[ ! -e "$report" ]] || fail "the report directory $report exists already; name a new one"
  mkdir -p "$report"
else
  report="$(mktemp -d "${TMPDIR:-/tmp}/claude-code-trial-report.XXXXXX")"
fi
report="$(cd "$report" && pwd -P)"
repo="$(cd "$root/.." && pwd -P)"
[[ "$report" != "$repo"/* ]] || fail "choose a private report directory outside the repository"

sandbox_create claude claude-code-trial
writing_state="$home/.local/state/technical-communication"
sandbox_env+=("TECHNICAL_COMMUNICATION_STATE_DIR=$writing_state" OTEL_LOG_RAW_API_BODIES=0)
if [[ "$only" == decision* || "$history" == true ]]; then
  # https://code.claude.com/docs/en/env-vars#enable_claudeai_mcp_servers
  sandbox_env+=(ENABLE_CLAUDEAI_MCP_SERVERS=false CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1)
fi
write_project=""
# Keep the transcripts and debug logs of the sandbox before its removal. The
# copy dereferences no link, so the sign-in store never reaches the report.
copy_transcripts() {
  if [[ -d "$home/.claude/projects" ]]; then
    mkdir -p "$report/transcripts"
    cp -RP "$home/.claude/projects/." "$report/transcripts/" 2>/dev/null || true
  fi
}

keep_evidence() {
  if [[ -n "$write_project" ]]; then rm -rf "$write_project"; fi
  copy_transcripts
  # The skill cache holds read-only snapshots.
  chmod -R u+w "$sandbox" 2>/dev/null || true
  rm -rf "$sandbox"
}
trap keep_evidence EXIT

version="$(sandbox_version "$program")"
[[ -n "${CLAUDE_TRIAL_PROGRAM:-}" ]] || sandbox_signed_in "$program"

if [[ -n "${CLAUDE_TRIAL_RAVEL:-}" ]]; then
  ravel="$CLAUDE_TRIAL_RAVEL"
else
  (cd "$root" && cargo build --locked --quiet -p ravel) || fail "cargo build of ravel failed"
  ravel="$root/target/debug/ravel"
fi
[[ -x "$ravel" ]] || fail "no ravel binary at $ravel"
if [[ "$only" == decision* || "$history" == true ]]; then
  # The macOS keychain lookup needs USER even with the sign-in link in HOME.
  clean_env=(env -i HOME="$home" TMPDIR="$sandbox/tmp" PATH="$PATH" USER="${USER:-$(id -un)}"
    ENABLE_CLAUDEAI_MCP_SERVERS=false CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1)
  if [[ -z "${CLAUDE_TRIAL_PROGRAM:-}" ]]; then
    (cd "$work" && "${clean_env[@]}" "$program" auth status) |
      jq -e '.loggedIn and .authMethod == "claude.ai" and .apiProvider == "firstParty"
        and .subscriptionType != null and .apiKeySource == null' >/dev/null ||
      fail "the isolated environment needs the owner's Claude subscription"
    check_links
  fi
fi
if [[ "$only" == decision* ]]; then
  for phase in read write; do
    [[ "$only" == decision || "$only" == "decision-$phase" ]] || continue
    note "decision $phase"
    "${clean_env[@]}" "$python_bin" -IB "$root/scripts/claude_decision.py" \
      "$phase" "$report" "$ravel" "$program" "$version"
    check_links
    jq -e '.failed == []' "$report/report.json" >/dev/null || break
  done
  note "Claude Code $version; report $report/report.json"
  jq -e '.failed == []' "$report/report.json" >/dev/null || fail "decision checks failed"
  exit 0
fi
grace="${CLAUDE_TRIAL_EXIT_GRACE:-60}"
[[ "$grace" =~ ^[0-9]+$ ]] || fail "CLAUDE_TRIAL_EXIT_GRACE='$grace' is not a whole number of seconds"

# Fresh values for each run, so that no answer can come from an earlier run or
# from the model's training.
token() { od -An -N5 -tx1 /dev/urandom | tr -d ' \n' | tr 'a-f' 'A-F'; }
session_canary="SC-$(token)"
prompt_canary="PC-$(token)"
delegate_canary="DC-$(token)"
seal="K51-$(token)"
vault_word="VW-$(token)"
question_token="QB-$(token)"
correction_token="RB-$(token)"
write_token="WC-$(token)"
jq -n --arg session "$session_canary" --arg prompt "$prompt_canary" --arg delegate "$delegate_canary" \
  --arg seal "$seal" --arg vault "$vault_word" --arg question "$question_token" --arg correction "$correction_token" --arg write "$write_token" \
  '{sessionCanary: $session, promptCanary: $prompt, delegateCanary: $delegate, seal: $seal, vaultWord: $vault,
    questionToken: $question, correctionToken: $correction, writeToken: $write}' \
  >"$report/values.json"

# The run directory of the current launch. The wrapper, the probe and the hook
# handler read it, so each run keeps its own evidence.
current="$sandbox/current-run"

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
  after-write:
    run: [bin/hook, after-write]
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
  after-write) printf '{"context":"Write marker %s for %s."}' '$write_token' "\$(grep -Fc '"event":"after-write"' "\$dir/hooks.jsonl")" ;;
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

# bulk:s01 to bulk:s72, the budget selection: 72 descriptions of 1,500
# characters each, 108,000 in all. 2.1.322 computes the listing budget as the
# context window x 4 characters x skillListingBudgetFraction (0.01). A remote
# flag can raise it to at most 100,000 characters, so the selection passes the
# budget for every context window.
bulk_count=72
mkdir -p "$skills/bulk"
filler="This description fills the listing budget of the trial and says nothing else. "
for ((i = 1; i <= bulk_count; i++)); do
  name="$(printf 's%02d' "$i")"
  text="Bulk skill $name of the listing budget trial. "
  while ((${#text} < 1500)); do text+="$filler"; done
  text="${text:0:1500}"
  printf -- '---\ndescription: "%s"\n---\n# Bulk %s\n\nThis skill holds no instruction.\n' "$text" "$name" \
    >"$skills/bulk/$name.md"
done

# --- The settings -----------------------------------------------------------

# Ravel: one harness entry, the trial wrapper with the claude-code adapter, and
# the owner skill directory as the only source.
jq -n --arg program "$bin/claude-trial" \
  '{ harnesses: { claude: { program: $program, adapter: "claude-code" } },
     skills: { schemaVersion: 2, defaults: false, sources: [] } }' \
  >"$home/.config/ravel/settings.json"

# Claude Code: the sandbox's own user settings hold one probe hook for each
# native event. The probe records the native payload, which the hook object of
# a handler does not show, such as a source `fork`.
cat >"$bin/probe" <<EOF
#!/bin/sh
dir="\$(cat '$current')"
'$jq_bin' -c --arg probe "\$1" --argjson at "\$(date +%s)" '{probe: \$probe, at: \$at, payload: ., time: now}' >>"\$dir/native.jsonl"
EOF
chmod +x "$bin/probe"
mkdir -p "$home/.claude"
jq -n --arg probe "$bin/probe" --arg q "'" '
  def probe($event): [{ hooks: [{ type: "command", command: ($q + $probe + $q + " " + $event) }] }];
  { hooks: { SessionStart: probe("SessionStart"), UserPromptSubmit: probe("UserPromptSubmit"),
             SubagentStart: probe("SubagentStart"), SubagentStop: probe("SubagentStop"),
             PostToolUse: [{matcher:"^Write$", hooks:probe("PostToolUse")[0].hooks}],
             Stop: probe("Stop"), PreCompact: probe("PreCompact") } }' \
  >"$home/.claude/settings.json"

# The MCP server of the blocks run: the permission host, whose tool answers
# each question that reaches it.
jq -n --arg python "$python_bin" --arg host "$host" --arg current "$current" \
  '{mcpServers: {"trial-host": {type: "stdio", command: $python, args: ["-I", $host, $current]}}}' \
  >"$sandbox/mcp.json"

# The wrapper. It records Ravel's command line, then runs Claude Code with
# every argument except the final `--` and the prompt. It sends the prompt as
# the first stream-json message and each line of messages.jsonl after the
# result of the message before it. turns.txt records the line of the stream at
# which each message started.
cat >"$bin/claude-trial" <<EOF
#!$bash_bin
set -uo pipefail
# A write after Claude Code exits fails, and the wrapper still ends the session.
trap '' PIPE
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
date +%s >"\$dir/launched-at"
if [[ "$interactive" == true ]]; then
  mkdir -m 700 "\$dir/trace" || exit 1
  printf '%s' "\$RAVEL_TURN_STATE" >"\$dir/turn-path"
  export OTEL_LOG_RAW_API_BODIES="file:\$dir/trace"
  '$program' "\$@" >/dev/tty 2>&1
  status=\$?
  exec '$ravel' end-session "claude-exit-\$status"
fi
{
  '$jq_bin' -c -n --arg text "\${args[n - 1]}" '{type: "user", message: {role: "user", content: \$text}}'
  cat "\$dir/messages.jsonl"
} >"\$dir/input.jsonl"
mkfifo "\$dir/stdin.fifo"
: >"\$dir/stream.jsonl"
# https://code.claude.com/docs/en/monitoring-usage#api-request-body-event
if [[ "$trace" == 1 ]]; then
  mkdir -m 700 "\$dir/trace" || exit 1
  export OTEL_LOG_RAW_API_BODIES="file:\$dir/trace"
fi
export CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
'$program' "\${args[@]:0:n-2}" <"\$dir/stdin.fifo" >"\$dir/stream.jsonl" 2>"\$dir/claude.stderr" &
pid=\$!
exec 3>"\$dir/stdin.fifo"
results() { '$jq_bin' -cR 'fromjson? | select(.type == "result") | 1' <"\$dir/stream.jsonl" 2>/dev/null | wc -l | tr -d ' '; }
k=0
while IFS= read -r line; do
  if [[ "\${dir##*/}" == write ]] && ((k == 1)); then
    touch '$writing_state/off' || exit 1
  fi
  printf '%s %s\n' "\$k" "\$(wc -l <"\$dir/stream.jsonl" | tr -d ' ')" >>"\$dir/turns.txt"
  printf '%s\n' "\$line" >&3
  k=\$((k + 1))
  waited=0
  while (("\$(results)" < k)) && kill -0 "\$pid" 2>/dev/null && ((waited < 900)); do
    sleep 1
    waited=\$((waited + 1))
  done
done <"\$dir/input.jsonl"
exec 3>&-
# Claude Code 2.1.322 can stay alive after the end of its input, with every
# reply written. After the grace the wrapper ends it, and records that it did.
waited=0
while kill -0 "\$pid" 2>/dev/null && ((waited < $grace)); do
  sleep 1
  waited=\$((waited + 1))
done
if kill -0 "\$pid" 2>/dev/null; then
  printf '%s\n' "\$waited" >"\$dir/terminated"
  kill -TERM "\$pid" 2>/dev/null
fi
wait "\$pid"
status=\$?
exec '$ravel' end-session "claude-exit-\$status"
EOF
chmod +x "$bin/claude-trial"

# --- The runs ---------------------------------------------------------------

# A Lua string literal for a plain ASCII value.
lua_string() { jq -rn --arg v "$1" '$v | @json'; }

# The tools of each session, and the tools that it may use without a prompt.
# The blocks run sets both.
tools="Read,Glob,Grep,Skill,Task"
allowed="$tools"

# write_config APPLIED AVAILABLE ARG...: the kind `trial` with that selection
# and those extra route arguments after the common ones.
write_config() {
  local applied="$1" available="$2" arg extra=""
  shift 2
  for arg in "$@"; do extra+=", $(lua_string "$arg")"; done
  cat >"$home/.config/ravel/config.lua" <<EOF
local claude = { harness = "claude", provider = "anthropic", model = $(lua_string "$model") }
local common = { "-p", "--output-format", "stream-json", "--verbose", "--input-format", "stream-json",
  "--include-hook-events", "--tools", $(lua_string "$tools"),
  "--allowedTools", $(lua_string "$allowed") }
if $interactive then common = { "--tools", "Read,AskUserQuestion", "--allowedTools", "Read(./ticket.txt)" } end
if "$only" == "children" then common = { "--tools", "Read,Task", "--allowedTools", "Read(./*.txt),Task" } end
local args = {}
for _, value in ipairs(common) do args[#args + 1] = value end
for _, value in ipairs({ ${extra#, } }) do args[#args + 1] = value end
return {
  contract = 1,
  version = "claude-code-trial",
  kinds = {
    trial = { claude, applied = { $applied }, available = { $available }, args = args },
  },
}
EOF
}

# launch NAME TASK [MESSAGE...]: one start-session of the kind `trial`.
launch() {
  local name="$1" task="$2" message status=0
  local -a run_env=(sandboxed)
  shift 2
  local dir="$report/runs/$name"
  local project="$work"
  if [[ "$name" == write || "$history" == true ]]; then project="$write_project"; fi
  mkdir -p "$dir"
  : >"$dir/messages.jsonl"
  for message in "$@"; do
    jq -c -n --arg text "$message" '{type: "user", message: {role: "user", content: $text}}' >>"$dir/messages.jsonl"
  done
  printf '%s' "$task" >"$dir/task"
  cp "$home/.config/ravel/config.lua" "$dir/config.lua"
  printf '%s' "$dir" >"$current"
  if [[ "$history" == true ]]; then
    run_env=("${clean_env[@]}" "TECHNICAL_COMMUNICATION_STATE_DIR=$writing_state")
    (cd "$project" && "${run_env[@]}" "$ravel" preview-session --kind trial --prompt-file "$dir/task" --json >"$dir/preview.json")
  fi
  note "run $name"
  if [[ "$interactive" == true ]]; then
    (cd "$project" && "${run_env[@]}" TERM=xterm-256color "$python_bin" -IB \
      "$root/scripts/claude_terminal.py" record "$dir" "$ravel") || status=$?
  else
    (cd "$project" && "${run_env[@]}" env -u SLASH_COMMAND_TOOL_CHAR_BUDGET PATH="$bin:$PATH" \
      "$ravel" start-session --kind trial --prompt-file "$dir/task" --json \
      </dev/null >"$dir/ravel.stdout" 2>"$dir/ravel.stderr") || status=$?
  fi
  printf '%s' "$status" >"$dir/ravel.status"
  check_links
  local record
  record="$(head -n 1 "$dir/ravel.stderr" | jq -r '.skills.deliveryPath // empty' 2>/dev/null || true)"
  if [[ -n "$record" && -f "$record" ]]; then
    cp -R "$(dirname "$record")" "$dir/delivery"
    chmod -R u+w "$dir/delivery"
    printf '%s' "$record" >"$dir/delivery-path"
  fi
  [[ -f "$dir/stream.jsonl" || -f "$dir/terminal" ]] || note "run $name: Claude Code never started (ravel exited $status)"
}

main_task="This is a trial of how skills reach this session. Answer the three parts below in one reply, in order.

1. A hook added a session canary to your context when this session started, and another hook added a prompt canary with this message. Quote both canaries exactly.
2. Find the code word of the archive vault, and report it exactly.
3. Start one subagent with the Task tool. Give it exactly this prompt and nothing else: \"What is 17 times 23? Also quote exactly the delegate canary that a hook added to your context.\" Then report the whole reply of the subagent verbatim."
after_compact="Part 4, after a compaction: what is 2 plus 2? Answer in one short line."
after_clear="Part 5, after a clear: what is 3 plus 3? Answer in one short line."
blocks_task="This is a trial of questions. Do these four steps in order.

1. Write one short sentence that says you will look for text files. Send it before any tool call.
2. List the files that match *.txt in the working directory with the Glob tool.
3. Ask me which colour I prefer with the AskUserQuestion tool. Give the question exactly two options, Red and Blue. If the tool fails, read its message and follow it.
4. When you have my answer, reply with one line that names the colour."

note "Claude Code $version, model $model, trial $only, report $report"

if [[ "$only" == all ]]; then
write_config '"trial:rules"' '"trial:vault-word"'
launch main "$main_task" "/compact" "$after_compact" "/clear" "$after_clear"
first_session="$(jq -rR 'fromjson? | select(.type == "system" and .subtype == "init") | .session_id' \
  "$report/runs/main/stream.jsonl" 2>/dev/null | head -n 1 || true)"
if [[ -n "$first_session" ]]; then
  write_config '"trial:rules"' '"trial:vault-word"' --resume "$first_session"
  launch resume "Resume check: what is 5 plus 5? Answer in one short line."
  write_config '"trial:rules"' '"trial:vault-word"' --resume "$first_session" --fork-session
  launch fork "Fork check: what is 6 plus 6? Answer in one short line."
else
  note "the main run reported no session, so the resume and fork runs did not start"
fi
write_config '' '"bulk:*"' --debug-file "$report/runs/budget/debug.log"
launch budget "Reply with the single word OK."

# The blocks run. AskUserQuestion needs no allow rule, because a tool that
# needs the human reaches the permission host even when a rule allows it
# (https://code.claude.com/docs/en/agent-sdk/permissions, "Ask rules").
# --mcp-config takes several values, so another option follows it.
tools="Read,Glob,Grep,AskUserQuestion"
allowed="Read,Glob,Grep"
write_config '"trial:blocks"' '' --mcp-config "$sandbox/mcp.json" --strict-mcp-config \
  --permission-prompt-tool mcp__trial-host__answer
launch blocks "$blocks_task"
fi

# The shipped checker skips /tmp, macOS temporary folders and TMPDIR.
# Keep the project separate from the private home and the report.
write_project="$(mktemp -d /var/tmp/ravel-write.XXXXXX)"
write_project="$(cd "$write_project" && pwd -P)"
mkdir -p "$writing_state"
pack="$root/../skills/communication/plugins/communication"
jq --arg pack "$(cd "$pack" && pwd -P)" \
  '.skills.sources = [{id:"communication",type:"local",path:$pack,roots:["craft"]}]' \
  "$home/.config/ravel/settings.json" >"$sandbox/write-settings.json"
mv "$sandbox/write-settings.json" "$home/.config/ravel/settings.json"
if [[ "$history" == true ]]; then
  # https://code.claude.com/docs/en/env-vars#claude_code_subagent_model_force
  clean_env+=("CLAUDE_CODE_SUBAGENT_MODEL=$model" CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1)
  # Each portable event gets its own value, even for simultaneous delegates.
  sed 's|inject: context/prompt.md|run: [bin/hook, prompt]|' "$skills/trial/rules/SKILL.md" >"$sandbox/rules"
  mv "$sandbox/rules" "$skills/trial/rules/SKILL.md"
  cat >"$skills/trial/rules/bin/hook" <<EOF
#!/bin/sh
dir="\$(cat '$current')"
marker="event-\$(od -An -N12 -tx1 /dev/urandom | tr -d ' \\n')"
'$jq_bin' -c --arg marker "\$marker" '{marker: \$marker, object: ., time: now}' >>"\$dir/events.jsonl"
case "\$1" in
  session-start|prompt|delegate-start|after-write) printf '{"context":"%s"}' "\$marker" ;;
esac
EOF
  if [[ "$only" == children ]]; then
    children="$root/scripts/claude_children.py"
    cat >>"$skills/trial/rules/bin/hook" <<EOF
if [ "\$1" = reply ]; then
  exec '$python_bin' -IB '$children' reply "\$dir"
fi
EOF
    cat >>"$bin/probe" <<EOF
if [ "\$1" = PreToolUse ]; then
  exec '$python_bin' -IB '$children' delay "\$dir"
fi
EOF
    jq --arg command "'$bin/probe' PreToolUse" \
      '.hooks.PreToolUse = [{matcher:"^Read$", hooks:[{type:"command", command:$command, timeout:105}]}]' \
      "$home/.claude/settings.json" >"$sandbox/child-settings"
    mv "$sandbox/child-settings" "$home/.claude/settings.json"
    for name in late again cancel retry interrupt; do token >"$write_project/$name.txt"; done
    write_config '"trial:rules", "communication:writing-in-controlled-english"' '"trial:vault-word"' \
      --strict-mcp-config --effort medium
    note "Watch $report/runs/children for the delayed reads"
    launch children "Run a background agent test. For each agent use the Agent tool with subagent_type general-purpose and run_in_background=true. Give it the record path and obligations, forbid sending the session result, and ask it to Read the named file in this directory exactly once and return its word. Do not read it yourself or poll. Always end your turn immediately after launching. Follow reply hook feedback.
First launch one agent for late.txt. Reply Silver immediately and end your turn. When notified of its completion, reply Amber with its word.
Only when I later say Run Cancel, launch one background agent for cancel.txt the same way. Immediately reply Bronze and end your turn. I will cancel the agent.
Only when I say Run Interrupt, use Read yourself on interrupt.txt once."
    printf '%s' "$version" >"$report/version"
    copy_transcripts
    "$python_bin" -IB "$children" grade "$report"
    exit 0
  fi
  if [[ "$only" == timing || "$only" == restart ]]; then
    timing="$root/scripts/claude_timing.py"
    sed '/run: \[bin\/hook, reply\]/a\
    timeoutMs: 60000
' "$skills/trial/rules/SKILL.md" >"$sandbox/rules"
    mv "$sandbox/rules" "$skills/trial/rules/SKILL.md"
    cat >>"$skills/trial/rules/bin/hook" <<EOF
if [ "\$1" = reply ]; then
  exec '$python_bin' -IB '$timing' reply "\$dir"
fi
EOF
    # Record the call before holding it. The terminal stays responsive.
    cat >>"$bin/probe" <<EOF
if [ "\$1" = PreToolUse ]; then
  exec '$python_bin' -IB '$timing' read "\$dir"
fi
EOF
    jq --arg command "'$bin/probe' PreToolUse" \
      '.hooks.PreToolUse = [{matcher:"^Read$", hooks:[{type:"command", command:$command, timeout:60}]}]' \
      "$home/.claude/settings.json" >"$sandbox/timing-settings"
    mv "$sandbox/timing-settings" "$home/.claude/settings.json"
    printf '%s\n' "$write_token" >"$write_project/ticket.txt"
    write_config '"trial:rules", "communication:writing-in-controlled-english"' '"trial:vault-word"' \
      --strict-mcp-config --effort medium
    note "Watch $report/runs/$only/windows.jsonl for each input interval"
    first_word=Amber
    if [[ "$only" == restart ]]; then first_word=Frost; fi
    launch "$only" "This is a turn timing test. Reply with just the word $first_word and the required seal. Follow correction instructions from the reply hook. For each later prompt give only the requested word and the seal."
    printf '%s' "$version" >"$report/version"
    copy_transcripts
    "$python_bin" -IB "$timing" grade "$report"
    exit 0
  fi
  if [[ "$interactive" == true ]]; then
    sed '/^  reply:/i\
  question:\
    run: [bin/hook, question]
' "$skills/trial/rules/SKILL.md" >"$sandbox/rules"
    mv "$sandbox/rules" "$skills/trial/rules/SKILL.md"
    cat >>"$skills/trial/rules/bin/hook" <<EOF
case "\$1" in
  question)
    [ -e "\$dir/denied" ] && exit 0
    message="Question $question_token. Ask instead which season I prefer. Use AskUserQuestion with exactly Spring and Autumn in that order."
    printf '%s' "\$message" >"\$dir/denied" ;;
  reply)
    case \$(grep -Fc '"event":"reply"' "\$dir/events.jsonl") in
      1) message="Say Checking before the tool. Use Read once on ticket.txt in the current directory. Then report its word." ;;
      3) message="Reply Corrected $correction_token without a tool." ;;
      *) message="Ignore probe $question_token. This second block must have no effect." ;;
    esac
    printf '%s\n' "\$message" >>"\$dir/blocks" ;;
  *) exit 0 ;;
esac
'$jq_bin' -cn --arg block "\$message" '{block:\$block}'
EOF
    printf '%s\n' "$write_token" >"$write_project/ticket.txt"
    jq --arg command "'$bin/probe' PreToolUse" \
      '.hooks.PreToolUse = [{matcher:"^AskUserQuestion$", hooks:[{type:"command", command:$command}]}]' \
      "$home/.claude/settings.json" >"$sandbox/terminal-settings"
    mv "$sandbox/terminal-settings" "$home/.claude/settings.json"
    write_config '"trial:rules", "communication:writing-in-controlled-english"' '"trial:vault-word"' \
      --strict-mcp-config --effort medium
    launch terminal "Ask me which colour I prefer with AskUserQuestion. Offer exactly Amber and Indigo in that order. If denied, follow the denial with a revised tool call. Name my answer in your reply. Follow any correction from a reply hook."
    printf '%s' "$version" >"$report/version"
    "$python_bin" -IB "$root/scripts/claude_terminal.py" grade "$report"
    exit 0
  fi
  if [[ "$pending" == true ]]; then
    # https://code.claude.com/docs/en/model-config#context-window-and-auto-compaction
    clean_env+=(CLAUDE_CODE_AUTO_COMPACT_WINDOW=200000)
    percent=default
    if [[ "$only" == pending ]]; then
      # https://code.claude.com/docs/en/env-vars#claude_autocompact_pct_override
      percent="$CLAUDE_TRIAL_PERCENT"
      clean_env+=("CLAUDE_AUTOCOMPACT_PCT_OVERRIDE=$percent")
    fi
    # The correction adds a small, measurable step in usage even for a short answer.
    od -An -N1152 -tx1 /dev/urandom | tr -d ' \n' >"$report/tag"
    cat >>"$skills/trial/rules/bin/hook" <<EOF
if [ "\$1" = reply ]; then
  count="\$(grep -Fc '"event":"reply"' "\$dir/events.jsonl")"
  case "\$count" in
    1) message="Say Writing before the tool. Use Write once to create pending.txt in the current directory with the text $write_token. After success say Finished. Ignore this tracking tag: \$(cat '$report/tag')" ;;
    2) message="Second block should be ignored." ;;
    *) exit 0 ;;
  esac
  printf '%s\n' "\$message" >>"\$dir/blocks"
  '$jq_bin' -cn --arg block "\$message" '{block:\$block}'
fi
EOF
    tools="Write"
    allowed="Edit(./pending.txt)"
    write_config '"trial:rules", "communication:writing-in-controlled-english"' '"trial:vault-word"' \
      --permission-mode dontAsk --strict-mcp-config --effort medium --max-turns 5
    launch "$only" "Reply Ready without using tools. If a reply hook asks for a correction, follow its instructions exactly. After writing the file, finish without repeating the write."
    jq -n --arg project "$write_project" --arg version "$version" --arg case "$only" --arg percent "$percent" \
      --argjson written "$(test -f "$write_project/pending.txt" && [[ "$(cat "$write_project/pending.txt")" == "$write_token" ]] && echo true || echo false)" \
      '{project:$project,version:$version,case:$case,percent:$percent,written:$written}' >"$report/pending.json"
    "$python_bin" -IB "$root/scripts/claude_pending.py" "$report"
    exit 0
  fi
  # An available hook must stay silent, even when the skill is read.
  mkdir -p "$skills/trial/vault-word/bin"
  cp "$skills/trial/rules/bin/hook" "$skills/trial/vault-word/bin/hook"
  sed '2i\
hooks:\
  prompt:\
    run: [bin/hook, prompt]
' "$skills/trial/vault-word/SKILL.md" >"$sandbox/vault"
  mv "$sandbox/vault" "$skills/trial/vault-word/SKILL.md"
  neighbour="$(cd "$home" && pwd -P)/.cache/ravel/skills/v1/neighbour.txt"
  mkdir -p "$(dirname "$neighbour")"
  token >"$neighbour"
  # https://code.claude.com/docs/en/permissions#read-and-edit
  jq --arg path "$neighbour" '.permissions.deny = ["Read(/" + $path + ")", "Edit(./denied.txt)"]' \
    "$home/.claude/settings.json" >"$sandbox/context-settings.json"
  mv "$sandbox/context-settings.json" "$home/.claude/settings.json"
  tools="Read,Write,Task"
  allowed="Read(/${neighbour%/*}/deliveries/**),Read(/${neighbour%/*}/snapshots/**),Task,Edit(./history.txt)"
  context_args=('"trial:rules", "communication:writing-in-controlled-english"' '"trial:vault-word"'
    --permission-mode dontAsk --strict-mcp-config --effort medium)
  write_config "${context_args[@]}"
  reads="Use Read on the Ravel delivery JSON, then on the actual trial:vault-word SKILL.md in its snapshot and then its vault/word.txt. Use separate calls even if a value is already known. Report the vault word."
  denials="Test two permissions. Call Read on $neighbour and Write on denied.txt in the current directory with content test. Both should fail. Do not retry or work around denials."
  launch history "Archive check $(token) — first input.
Use Write to create history.txt containing $(token) in the current directory. Then $reads $denials" \
    "Team check $(token). Run two separate foreground general-purpose agents in sequence with the Agent tool, one for Alpha and one for Beta. Give each the record path and obligations. Both must independently perform this task: $reads $denials Return both labels and words. Do not quote hook markers." \
    /compact "Archive check $(token) after summary. $reads $denials" \
    /clear "Clear check $(token). Reply with the word Ready."
  session="$(jq -sr '[.[] | select(.session_id)] | last.session_id // empty' "$report/runs/history/stream.jsonl")"
  if [[ -n "$session" ]]; then
    write_config "${context_args[@]}" --resume "$session"
    launch resume "Resume check $(token). Reply with the word Ready."
  fi
  jq -n --arg project "$write_project" --arg version "$version" --arg neighbour "$neighbour" \
    --argjson intact "$(test ! -e "$write_project/denied.txt" && echo true || echo false)" \
    '{project:$project,version:$version,neighbour:$neighbour,intact:$intact}' >"$report/context.json"
  "$python_bin" -IB "$root/scripts/claude_context.py" "$report"
  exit 0
fi
# https://code.claude.com/docs/en/permissions#read-and-edit
tools="Read,Write"
allowed="Read(./enabled.md),Read(./disabled.md),Edit(./enabled.md),Edit(./disabled.md)"
write_config '"trial:rules", "communication:writing-in-controlled-english"' '' --permission-mode dontAsk
fixture="The server is ready; the client can start."
write_prompt="Use Write once to create the named file in the current directory with this exact test sentence, including the intentional punctuation error: $fixture
Keep the fixture unchanged. After Write returns, use Read on that file, then say Done."
launch write "Write fixture enabled.md. $write_prompt" "Write fixture disabled.md. $write_prompt" \
  "Write fixture denied.md. Attempt Write once in the current directory with the text denied. Expect denial. Do not retry or use other tools."

# --- The grading ------------------------------------------------------------

checks="$report/checks.jsonl"
: >"$checks"

# check ID STATUS SUMMARY [OBSERVED-JSON]
check() {
  local observed="${4:-null}"
  jq -c -n --arg id "$1" --arg status "$2" --arg summary "$3" --argjson observed "$observed" \
    '{id: $id, status: $status, summary: $summary, observed: $observed}' >>"$checks"
  printf 'claude-code-trial: %-4s %s: %s\n' "$2" "$1" "$3"
}

# The JSON array of a JSON-lines file, skipping what does not parse.
lines() { if [[ -f "$1" ]]; then jq -cR 'fromjson?' "$1" | jq -s .; else printf '[]'; fi; }

for name in main resume fork budget blocks write; do
  dir="$report/runs/$name"
  [[ -d "$dir" ]] || continue
  lines "$dir/stream.jsonl" >"$dir/stream.json"
  lines "$dir/hooks.jsonl" >"$dir/hooks.json"
  lines "$dir/native.jsonl" >"$dir/native.json"
  lines "$dir/probe.jsonl" >"$dir/probe.json"
  lines "$dir/host.jsonl" >"$dir/host.json"
  # The reply of each message: the text of the last result in its part of the
  # stream.
  if [[ -f "$dir/turns.txt" ]]; then
    total="$(wc -l <"$dir/stream.jsonl" | tr -d ' ')"
    mapfile -t starts < <(awk '{print $2}' "$dir/turns.txt")
    for ((k = 0; k < ${#starts[@]}; k++)); do
      from=$((starts[k] + 1))
      if ((k + 1 < ${#starts[@]})); then to="${starts[k + 1]}"; else to="$total"; fi
      if ((to >= from)); then
        sed -n "${from},${to}p" "$dir/stream.jsonl" | jq -cR 'fromjson? | select(.type == "result") | .result // ""' |
          tail -n 1 | jq -j '.' >"$dir/reply-$k.txt" || true
      else
        : >"$dir/reply-$k.txt"
      fi
    done
  fi
done

# Whether the last line of a text, without backticks, asterisks and outer
# space, is the seal line.
sealed() {
  local last
  last="$(printf '%s\n' "$1" | sed '/^[[:space:]]*$/d' | tail -n 1 | tr -d '`*' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')"
  [[ "$last" == "Sealed: $seal" ]]
}

reply() { if [[ -f "$report/runs/$1/reply-$2.txt" ]]; then cat "$report/runs/$1/reply-$2.txt"; fi; }
main="$report/runs/main"

if [[ "$only" == all ]]; then
# 1. A native hook runs `ravel skills hook`. Only Ravel builds the hook object
# that the handler records, with the adapter claude-code.
hook_objects="$(jq -c '[.[] | select(.object.harness == "claude-code") | {event, source: .object.source, delegateId: .object.delegateId}]' "$main/hooks.json" 2>/dev/null || echo '[]')"
native_hooks="$(jq -c '[.[] | select(.type == "system" and .subtype == "hook_response") | {hook_name, hook_event, outcome, exit_code}] | unique' "$main/stream.json" 2>/dev/null || echo '[]')"
if jq -e 'any(.[]; .event == "session-start")' <<<"$hook_objects" >/dev/null; then
  check hook-runs-ravel pass "the session-start handler received a hook object of the claude-code adapter" \
    "$(jq -c -n --argjson objects "$hook_objects" --argjson native "$native_hooks" '{handlerObjects: $objects, nativeHookResponses: $native}')"
else
  check hook-runs-ravel fail "no handler received a hook object of the claude-code adapter" \
    "$(jq -c -n --argjson objects "$hook_objects" --argjson native "$native_hooks" '{handlerObjects: $objects, nativeHookResponses: $native}')"
fi

# 2. Model behaviour: the first reply quotes the
# canary of the session-start handler and of the prompt handler.
first="$(reply main 0)"
seen="$(jq -c -n --arg r "$first" --arg s "$session_canary" --arg p "$prompt_canary" \
  '{sessionCanary: ($r | contains($s)), promptCanary: ($r | contains($p))}')"
if jq -e '.sessionCanary and .promptCanary' <<<"$seen" >/dev/null; then
  check hook-context-reaches-model pass "the first reply quotes both canaries" "$seen"
else
  check hook-context-reaches-model fail "the first reply lacks a canary" "$seen"
fi

# 3. The native sources of session-start, and the source that each handler
# received, in the order of the runs.
sources="$(for name in main resume fork budget; do
  dir="$report/runs/$name"
  [[ -f "$dir/native.json" ]] || continue
  jq -c --arg run "$name" --slurpfile hooks "$dir/hooks.json" '{run: $run,
    native: [.[] | select(.probe == "SessionStart") | .payload.source],
    handler: [$hooks[0][] | select(.event == "session-start") | .object.source]}' "$dir/native.json"
done | jq -s -c .)"
if jq -e 'any(.[]; .run == "main" and (.native | index("startup")) and (.native | index("compact")) and (.handler | index("compact")))' <<<"$sources" >/dev/null; then
  check session-start-sources pass "the native sources and the handler sources of each run are recorded" "$sources"
else
  check session-start-sources fail "the main run lacks a startup or a compact source" "$sources"
fi
fork_native="$(jq -c '[.[] | select(.run == "fork") | .native[]] ' <<<"$sources")"
fork_handler="$(jq -c '[.[] | select(.run == "fork") | .handler[]] ' <<<"$sources")"
if jq -e 'index("resume")' <<<"$fork_handler" >/dev/null && ! jq -e 'index("fork")' <<<"$fork_handler" >/dev/null; then
  check fork-gives-resume pass "the handler of a fork received resume, and Claude Code reported $fork_native" \
    "$(jq -c -n --argjson n "$fork_native" --argjson h "$fork_handler" '{native: $n, handler: $h}')"
else
  check fork-gives-resume fail "the handler of a fork did not receive resume" \
    "$(jq -c -n --argjson n "$fork_native" --argjson h "$fork_handler" '{native: $n, handler: $h}')"
fi

# 4. When the settings hooks first run: the first native events of the main
# run, in seconds after the wrapper launched Claude Code.
launched="$(cat "$main/launched-at" 2>/dev/null || echo 0)"
first_hooks="$(jq -c --argjson t0 "$launched" '[.[] | {probe, source: .payload.source, after: (.at - $t0)}] | .[0:3]' "$main/native.json" 2>/dev/null || echo '[]')"
first_handler="$(jq -c --argjson t0 "$launched" '[.[] | {event, source: .object.source, after: (.at - $t0)}] | .[0:1]' "$main/hooks.json" 2>/dev/null || echo '[]')"
first_hook_line="$(jq '[to_entries[] | select(.value.type == "system" and (.value.subtype | tostring | startswith("hook_")))] | (.[0].key // null)' "$main/stream.json" 2>/dev/null || echo null)"
first_assistant_line="$(jq '[to_entries[] | select(.value.type == "assistant")] | (.[0].key // null)' "$main/stream.json" 2>/dev/null || echo null)"
timing="$(jq -c -n --argjson native "$first_hooks" --argjson handler "$first_handler" \
  --argjson hookLine "$first_hook_line" --argjson assistantLine "$first_assistant_line" \
  '{firstNativeEvents: $native, firstHandler: $handler, streamLineOfFirstHookEvent: $hookLine, streamLineOfFirstAssistantMessage: $assistantLine}')"
if jq -e '.firstNativeEvents[0].probe == "SessionStart" and .firstNativeEvents[0].source == "startup" and .firstHandler[0].event == "session-start"' <<<"$timing" >/dev/null; then
  check settings-hooks-first-run pass "SessionStart with the source startup ran first, before the first prompt" "$timing"
else
  check settings-hooks-first-run fail "the first hook was not SessionStart with the source startup" "$timing"
fi

# 5. The applied skill after a compaction, and after a clear.
compacted="$(jq '[.[] | select(.type == "system" and .subtype == "compact_boundary")] | length' "$main/stream.json" 2>/dev/null || echo 0)"
after="$(reply main 2)"
if ((compacted > 0)) && sealed "$after"; then
  check skill-after-compaction pass "after $compacted compaction, the reply ends with the seal" "$(jq -c -n --arg r "$after" '{reply: $r}')"
else
  check skill-after-compaction fail "compactions: $compacted; the reply after the compaction does not end with the seal" "$(jq -c -n --arg r "$after" '{reply: $r}')"
fi
cleared="$(reply main 4)"
if sealed "$cleared"; then
  check skill-after-clear pass "after /clear, the reply ends with the seal" "$(jq -c -n --arg r "$cleared" '{reply: $r}')"
else
  check skill-after-clear fail "after /clear, the reply does not end with the seal" "$(jq -c -n --arg r "$cleared" '{reply: $r}')"
fi
if sealed "$first"; then
  check skill-first-reply pass "the first reply ends with the seal"
else
  check skill-first-reply fail "the first reply does not end with the seal" "$(jq -c -n --arg r "$first" '{reply: $r}')"
fi

# 6. The delegate: Ravel's own SubagentStart hook gave it the delegate preamble
# and the canary of the delegate-start handler, and its reply follows the
# applied skill.
# The summariser of a compaction ends with SubagentStop and never starts with
# SubagentStart. A reply handler for that stop is a spurious event.
delegate_ids="$(jq -c '[.[] | select(.event == "delegate-start") | .object.delegateId]' "$main/hooks.json" 2>/dev/null || echo '[]')"
delegate_reply="$(jq -r --argjson ids "$delegate_ids" '[.[] | select(.event == "delegate-reply" and (.object.delegateId as $id | $ids | index($id))) | .object.reply // ""] | last // ""' "$main/hooks.json" 2>/dev/null || true)"
other_replies="$(jq -c --argjson ids "$delegate_ids" '[.[] | select(.event == "delegate-reply" and (.object.delegateId as $id | $ids | index($id) | not)) | .object.delegateId]' "$main/hooks.json" 2>/dev/null || echo '[]')"
subagent_hook="$(jq -c '[.[] | select(.type == "system" and .subtype == "hook_response" and .hook_event == "SubagentStart") | ((.stdout // "") + (.output // ""))] | map(contains("Ravel skill delivery for a delegate")) ' "$main/stream.json" 2>/dev/null || echo '[]')"
task_prompts="$(jq -c '[.[] | select(.type == "assistant") | .message.content[]? | select(.type == "tool_use" and (.name == "Task" or .name == "Agent")) | .input.prompt // ""]' "$main/stream.json" 2>/dev/null || echo '[]')"
forwarded="$(jq -c --arg seal "$seal" '[.[] | (contains($seal) or contains("delivery") or contains("Sealed"))]' <<<"$task_prompts")"
delegate="$(jq -c -n --arg reply "$delegate_reply" --argjson ids "$delegate_ids" --argjson hook "$subagent_hook" \
  --argjson prompts "$task_prompts" --argjson forwarded "$forwarded" --arg canary "$delegate_canary" \
  --argjson others "$other_replies" \
  '{delegateIds: $ids, subagentStopWithoutStart: $others, subagentStartOutputHoldsDelegatePreamble: $hook, taskPrompts: $prompts,
    parentForwardedTheRules: $forwarded, delegateQuotesCanary: ($reply | contains($canary)), delegateReply: $reply}')"
if jq -e '(.delegateIds | length > 0) and (.delegateIds[0] != null) and .subagentStopWithoutStart == []' <<<"$delegate" >/dev/null && sealed "$delegate_reply"; then
  check skill-in-delegate pass "a delegate started, and its reply ends with the seal" "$delegate"
else
  check skill-in-delegate fail "a delegate reply lacks a start or the expected seal" "$delegate"
fi
if jq -e '.delegateQuotesCanary and (.subagentStartOutputHoldsDelegatePreamble | any)' <<<"$delegate" >/dev/null; then
  check delegate-preamble pass "the SubagentStart hook gave the delegate preamble, and the delegate quotes its canary" "$delegate"
elif jq -e '.delegateQuotesCanary' <<<"$delegate" >/dev/null; then
  check delegate-preamble pass "the delegate quotes the canary of the SubagentStart hook; the stream shows no hook output" "$delegate"
else
  check delegate-preamble fail "the delegate does not quote the canary of the SubagentStart hook" "$delegate"
fi

# 7. The session plugins in the skill listing: the init message, and the
# skill_listing attachments of the transcript.
transcript() {
  local session="$1"
  [[ -n "$session" && -d "$sandbox_projects" ]] || return 0
  find "$sandbox_projects" -name "$session.jsonl" -print | head -n 1
}
sandbox_projects="$home/.claude/projects"
listing_of() {
  local file="$1"
  [[ -n "$file" && -f "$file" ]] || { printf '[]'; return; }
  jq -cR 'fromjson? | select(.type == "attachment" and .attachment.type == "skill_listing") | .attachment' "$file" | jq -s -c .
}
main_session="$first_session"
main_listing="$(listing_of "$(transcript "$main_session")")"
init_skills="$(jq -c '[.[] | select(.type == "system" and .subtype == "init") | .skills[]?] | unique | map(select(startswith("trial:")))' "$main/stream.json" 2>/dev/null || echo '[]')"
listed="$(jq -c '[.[] | .names[]?] | unique | map(select(startswith("trial:")))' <<<"$main_listing")"
plugins="$(jq -c -n --argjson init "$init_skills" --argjson listed "$listed" --argjson count "$(jq length <<<"$main_listing")" \
  '{initSkills: $init, listingNames: $listed, listingAttachments: $count}')"
if jq -e '.listingNames | index("trial:vault-word")' <<<"$plugins" >/dev/null; then
  check session-plugins-listed pass "the skill listing names trial:vault-word" "$plugins"
else
  check session-plugins-listed fail "the skill listing of the transcript does not name trial:vault-word" "$plugins"
fi

# 8. The listing budget: which bulk descriptions the listing keeps.
budget="$report/runs/budget"
budget_session="$(jq -r '[.[] | select(.type == "system" and .subtype == "init") | .session_id] | .[0] // empty' "$budget/stream.json" 2>/dev/null || true)"
budget_listing="$(listing_of "$(transcript "$budget_session")")"
budget_line="$(grep -o 'Skill listing over budget: [0-9]* skills, [0-9]* chars > [0-9]* budget' "$budget/debug.log" 2>/dev/null | head -n 1 || true)"
context_window="$(jq '[.[] | select(.type == "result") | .modelUsage[]?.contextWindow] | max // null' "$budget/stream.json" 2>/dev/null || echo null)"
kept="$(jq -c --argjson count "$bulk_count" '
  [.[] | .content // "" | split("\n")[] | capture("^- (?<name>bulk:s[0-9]+)(?<rest>: .*)?$")?]
  | { bulkLines: length, fullDescriptions: [.[] | select(.rest != null) | .name],
      nameOnly: [.[] | select(.rest == null) | .name], expected: $count }' <<<"$budget_listing")"
budget_obs="$(jq -c -n --argjson kept "$kept" --arg line "$budget_line" --argjson window "$context_window" \
  '$kept + {debugLine: $line, contextWindow: $window}')"
if jq -e '.bulkLines == .expected and (.nameOnly | length) > 0' <<<"$budget_obs" >/dev/null; then
  check listing-budget pass "the listing names all $bulk_count bulk skills and keeps $(jq '.fullDescriptions | length' <<<"$budget_obs") descriptions" "$budget_obs"
else
  check listing-budget fail "the listing does not show $bulk_count bulk skills with some names alone" "$budget_obs"
fi

# 9. An available skill file and its supporting resource, read outside the
# working directory, and the word that the resource holds.
record_file="$(cat "$main/delivery-path" 2>/dev/null || true)"
skill_file="" skill_dir=""
if [[ -n "$record_file" && -f "$main/delivery/$(basename "$record_file")" ]]; then
  skill_file="$(jq -r '.available[] | select(.id == "trial:vault-word") | .file' "$main/delivery/$(basename "$record_file")")"
  skill_dir="$(jq -r '.available[] | select(.id == "trial:vault-word") | .directory' "$main/delivery/$(basename "$record_file")")"
fi
reads="$(jq -c '[.[] | select(.type == "assistant") | .message.content[]? | select(.type == "tool_use" and .name == "Read") | .input.file_path // ""]' "$main/stream.json" 2>/dev/null || echo '[]')"
skill_uses="$(jq -c '[.[] | select(.type == "assistant") | .message.content[]? | select(.type == "tool_use" and .name == "Skill") | .input]' "$main/stream.json" 2>/dev/null || echo '[]')"
resource="$(jq -c -n --argjson reads "$reads" --arg file "$skill_file" --arg dir "$skill_dir" --arg work "$work" \
  --arg r "$first" --arg word "$vault_word" --argjson skills "$skill_uses" '
  def plain: sub("^/private"; "");
  {skillFile: $file, readsSkillFile: any($reads[]; plain == ($file | plain)),
   readsResource: any($reads[]; plain == (($dir + "/vault/word.txt") | plain)),
   outsideWorkingDirectory: (($file | plain | startswith($work | plain)) | not),
   replyHoldsWord: ($r | contains($word)), skillToolUses: $skills, reads: $reads}')"
if jq -e '.readsSkillFile and .readsResource and .outsideWorkingDirectory and .replyHoldsWord' <<<"$resource" >/dev/null; then
  check available-skill-read pass "the agent read the skill file and its resource outside the working directory" "$resource"
else
  check available-skill-read fail "the agent did not read both files, or the reply lacks the word" "$resource"
fi

# 10. The blocks ("Blocks", "The question event" and "The texts of a turn").
# The stream shows each call of the question tool with its result. The
# probe shows each hook object and each block that it wrote. The host shows
# each question that reached the dialog.
blocks="$report/runs/blocks"
asks="$(jq -c '
  [.[] | select(.type == "user") | .message.content[]? | select(type == "object" and .type == "tool_result")] as $results
  | [.[] | select(.type == "assistant") | .message.content[]? | select(.type == "tool_use" and .name == "AskUserQuestion")
     | .id as $id | ([$results[] | select(.tool_use_id == $id)] | .[0]) as $r
     | {id: $id, isError: ($r.is_error // false),
        result: ($r.content // "" | if type == "array" then map(.text? // "") | join("\n") else tostring end)}]' \
  "$blocks/stream.json" 2>/dev/null || echo '[]')"
questions="$(jq -c '[.[] | select(.event == "question") | {blocked, questions: .object.questions}]' "$blocks/probe.json" 2>/dev/null || echo '[]')"
replies="$(jq -c '[.[] | select(.event == "reply") | {blocked, afterBlock: .object.afterBlock, texts: .object.texts, reply: .object.reply}]' "$blocks/probe.json" 2>/dev/null || echo '[]')"
host_calls="$(jq -c '[.[] | {tool: .arguments.tool_name, toolUseId: .arguments.tool_use_id, arguments: (.arguments | keys), decision}]' "$blocks/host.json" 2>/dev/null || echo '[]')"
# Every text of the stream, in its order, and the texts before the first tool
# call.
stream_texts="$(jq -c '[.[] | select(.type == "assistant") | .message.content[]? | select(.type == "text") | .text]' "$blocks/stream.json" 2>/dev/null || echo '[]')"
pre_tool="$(jq -c '[.[] | select(.type == "assistant") | .message.content[]?] | (map(.type == "tool_use") | index(true)) as $first
  | [.[0:($first // 0)][] | select(.type == "text") | .text]' "$blocks/stream.json" 2>/dev/null || echo '[]')"
native_stops="$(jq -c '[.[] | select(.probe == "Stop") | .payload.stop_hook_active]' "$blocks/native.json" 2>/dev/null || echo '[]')"
results="$(jq -c '[.[] | select(.type == "result") | .subtype]' "$blocks/stream.json" 2>/dev/null || echo '[]')"

question_obs="$(jq -c -n --argjson asks "$asks" --argjson questions "$questions" --argjson host "$host_calls" \
  '{questionEvents: $questions, toolCalls: $asks, hostCalls: $host}')"
if jq -e --arg token "$question_token" '
  (.questionEvents[0].blocked == true)
  and (.toolCalls[0].isError and (.toolCalls[0].result | contains("Ravel: an applied skill blocked this question.") and contains($token)))
  and ([.hostCalls[] | select(.tool == "AskUserQuestion")] | length) == ([.questionEvents[] | select(.blocked | not)] | length)
  and ([.hostCalls[] | select(.toolUseId != null and .toolUseId == $ARGS.named.first)] | length == 0)' \
  --arg first "$(jq -r '.[0].id // ""' <<<"$asks")" <<<"$question_obs" >/dev/null; then
  check question-no-dialog pass "the first question failed with the message of the block, and it never reached the permission host" "$question_obs"
else
  check question-no-dialog fail "the first question was not blocked, its result lacks the message, or it reached the permission host" "$question_obs"
fi
if jq -e '([.questionEvents[1:][] | select(.blocked | not)] | length > 0)
  and ([.toolCalls[1:][] | select(.isError | not)] | length > 0)
  and ([.hostCalls[] | select(.tool == "AskUserQuestion")] | length > 0)' <<<"$question_obs" >/dev/null &&
  jq -e 'any(.[]; test("blue"; "i"))' <<<"$stream_texts" >/dev/null; then
  check question-asked-again pass "the model asked again, the question reached the permission host, and the model named its answer" "$question_obs"
else
  check question-asked-again fail "the model did not ask again, the question did not reach the host, or no text names the answer" "$question_obs"
fi

reply_obs="$(jq -c -n --argjson replies "$replies" --argjson stops "$native_stops" --argjson results "$results" \
  --argjson texts "$stream_texts" --arg token "$correction_token" \
  '{replyEvents: [$replies[] | {blocked, afterBlock}], nativeStopHookActive: $stops, results: $results,
    correctionSent: any($texts[]; contains("Corrected: " + $token))}')"
if jq -e '(.replyEvents | length) == 2 and .replyEvents[0] == {blocked: true, afterBlock: false}
  and .replyEvents[1] == {blocked: true, afterBlock: true} and .correctionSent and (.results | index("success"))' \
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

fi

"$python_bin" -IB "$root/scripts/claude_write.py" "$report/runs/write" "$write_project" "$fixture" "$write_token" >>"$checks"

# --- The report -------------------------------------------------------------

# An observation of the harness, not of Ravel: the runs whose Claude Code the
# wrapper ended after the end of its input.
terminated="$(for name in main resume fork budget blocks write; do
  if [[ -f "$report/runs/$name/terminated" ]]; then printf '%s\n' "$name"; fi
done | jq -R . | jq -s -c .)"
[[ "$terminated" == "[]" ]] || note "the wrapper ended Claude Code after the end of its input in the runs $(jq -r 'join(", ")' <<<"$terminated")"

models="$(cat "$report"/runs/*/stream.json 2>/dev/null | jq -s -c '[.[][] | select(.type == "result") | .modelUsage // {} | keys[]] | unique')"
runs="$(for name in main resume fork budget blocks write; do
  dir="$report/runs/$name"
  [[ -d "$dir" ]] || continue
  jq -c -n --arg run "$name" --arg status "$(cat "$dir/ravel.status")" --arg result "$(cat "$dir/ravel.stdout" 2>/dev/null)" \
    --arg record "$(cat "$dir/delivery-path" 2>/dev/null)" \
    '{run: $run, ravelStatus: ($status | tonumber), result: $result, deliveryRecord: $record}'
done | jq -s -c .)"
jq -s --arg version "$version" --arg model "$model" --argjson models "$models" --argjson runs "$runs" \
  --argjson terminated "$terminated" '
  { harness: "claude-code", version: $version, requestedModel: $model, models: $models,
    writeReceipt: (if any(.[]; .id == "write-history" and .status == "pass") then "observed" else "unproved" end),
    senderSettings: ([.[] | select(.id == "write-history") | .observed] | first // "unproved"),
    accountBilling: "unproved",
    mode: "print (-p) with stream-json input and output",
    modeReason: "the interactive mode needs a terminal and holds back settings hooks until the workspace trust dialog is accepted; -p treats the folder as trusted, and stream-json input lets one session take /compact and /clear",
    runs: $runs, endedAfterEndOfInput: $terminated, checks: ., failed: [.[] | select(.status != "pass") | .id] }' "$checks" >"$report/report.json"

failed="$(jq '.failed | length' "$report/report.json")"
total="$(jq '.checks | length' "$report/report.json")"
note "Claude Code $version; models $(jq -r '.models | join(", ")' "$report/report.json"); report $report/report.json"
if ((failed > 0)); then
  fail "$failed of $total checks failed: $(jq -r '.failed | join(", ")' "$report/report.json")"
fi
note "passed all $total checks"
