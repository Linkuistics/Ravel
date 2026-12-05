#!/usr/bin/env bash
# The real trial of Ravel's Gemini CLI adapter (docs/specs/skill-discovery.md,
# "Actual harness trials", "Gemini CLI", "Hooks on each harness" and
# "`ravel skills hook`"). The real `ravel start-session` launches the real
# Gemini CLI in a sandbox home with the owner's sign-in, four times:
#
#   main       a headless session with a task that needs the hooks, the
#              context file, an available skill, a file write and a delegate
#   compact    a headless resume of the main session, through Ravel, with a
#              compression threshold so low that a compaction precedes its
#              turn
#   untrusted  an ACP session in a folder that the sandbox marks DO_NOT_TRUST
#   blocks     an interactive session of one turn with a text before a tool
#              call and a question, under a probe skill that blocks the first
#              question and the first end of the turn ("Blocks")
#
# The script grades the evidence of each run and writes a report outside the
# repository, apart from the simulated tests. It exits 1 when a check fails.
# A real run spends subscription usage, so no default task runs it.
#
#   gemini-cli-trial.sh
#
# Environment:
#   GEMINI_TRIAL_MODEL    the model of each session (default: auto, the alias
#                         with which Gemini CLI chooses its own model)
#   GEMINI_TRIAL_REPORT   the report directory, which must not exist yet
#                         (default: a new directory under TMPDIR)
# Test seams, used by scripts/gemini-cli-trial.test.sh and never by an owner:
#   GEMINI_TRIAL_PROGRAM  the Gemini CLI program, instead of the one on PATH.
#                         It also skips the sign-in check, because a fake has
#                         none.
#   GEMINI_TRIAL_RAVEL    the Ravel binary, instead of a build of this checkout.
#   GEMINI_TRIAL_EXIT_GRACE  the seconds that the ACP client waits for Gemini
#                         CLI to exit after the end of its input, and that the
#                         terminal driver waits after its first Ctrl-C
#                         (default: 60)
#   GEMINI_TRIAL_IDLE_LIMIT  the seconds of a quiet terminal after which the
#                         terminal driver takes the turn as ended, when the
#                         probe shows no end (default: 120)
#
# The modes. Gemini CLI 0.71.1 has two modes without a terminal, and each
# reaches a part of the trial that the other cannot:
#
#   headless  `-p` fires SessionStart with `startup` or `resume`, and runs
#             each tool through the scheduler that fires AfterTool. It refuses
#             an untrusted folder with exit 55 before any hook.
#   ACP       `--acp` sends each prompt through the client that fires
#             BeforeAgent and AfterAgent, and it does not refuse an untrusted
#             folder. It fires no SessionStart and no AfterTool.
#
# Neither mode offers ask_user, which only the interactive mode offers
# (bundle/policies/non-interactive.toml denies it). The blocks run therefore
# uses the interactive mode on a pseudo-terminal.
#
# Ravel ends the command line of Gemini CLI with --prompt-interactive=PROMPT.
# The harness program of the trial is therefore a wrapper. It replaces that
# argument with --prompt=PROMPT -o stream-json in a headless run, or with
# --acp in an ACP run. In an ACP run its client,
# scripts/gemini-cli-trial-client.py, sends Ravel's prompt as the first
# prompt. In an interactive run it keeps the argument, and its driver,
# scripts/gemini-cli-trial-terminal.py, runs Gemini CLI on a pseudo-terminal.
# The driver answers each question dialog with Enter, so each answer stands
# for a dialog that the human would see. It ends the session with two Ctrl-C
# presses after the last end of the turn. The wrapper passes every other
# argument of Ravel unchanged.
#
# The compaction. Gemini CLI has no command for a compaction outside its
# terminal interface. The setting model.compressionThreshold sets the
# threshold as a fraction of the token limit of the model. Gemini CLI
# compresses a history over it before the next turn. A real compaction leaves
# the model reply "Got it. Thanks for the additional context!" in the history,
# so the BeforeModel probe records whether a request held it. PreCompress
# fires also when the history stays under the threshold, so it proves nothing
# alone.
set -euo pipefail
IFS=$'\n\t'

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
client="$root/scripts/gemini-cli-trial-client.py"
driver="$root/scripts/gemini-cli-trial-terminal.py"

fail() {
  printf 'gemini-cli-trial: %s\n' "$*" >&2
  exit 1
}

note() {
  printf 'gemini-cli-trial: %s\n' "$*"
}

[[ $# -eq 0 ]] || fail "usage: gemini-cli-trial.sh (no arguments; see the environment in the header)"

sandbox_label="gemini-cli-trial"
# shellcheck source=scripts/harness-sandbox.sh
source "$root/scripts/harness-sandbox.sh"
sandbox_refuse_inherited gemini
program="$(sandbox_program gemini "${GEMINI_TRIAL_PROGRAM:-}")"
model="${GEMINI_TRIAL_MODEL:-auto}"
jq_bin="$(command -v jq)" || fail "no jq on PATH; run this task through mise"
bash_bin="$(command -v bash)" || fail "no bash on PATH"
python_bin="$(command -v python3)" || fail "no python3 on PATH; run this task through mise"

if [[ -n "${GEMINI_TRIAL_REPORT:-}" ]]; then
  report="$GEMINI_TRIAL_REPORT"
  [[ ! -e "$report" ]] || fail "the report directory $report exists already; name a new one"
  mkdir -p "$report"
else
  report="$(mktemp -d "${TMPDIR:-/tmp}/gemini-cli-trial-report.XXXXXX")"
fi
report="$(cd "$report" && pwd -P)"

sandbox_create gemini gemini-cli-trial
# Keep the chat records of the sandbox before its removal. The copy
# dereferences no link, so the sign-in store never reaches the report.
keep_evidence() {
  if [[ -d "$config_dir/tmp" ]]; then
    mkdir -p "$report/transcripts"
    cp -RP "$config_dir/tmp/." "$report/transcripts/" 2>/dev/null || true
  fi
  chmod -R u+w "$sandbox" 2>/dev/null || true
  rm -rf "$sandbox"
}
trap keep_evidence EXIT

version="$(sandbox_version "$program")"
[[ -n "${GEMINI_TRIAL_PROGRAM:-}" ]] || sandbox_signed_in "$program"

if [[ -n "${GEMINI_TRIAL_RAVEL:-}" ]]; then
  ravel="$GEMINI_TRIAL_RAVEL"
else
  (cd "$root" && cargo build --locked --quiet -p ravel) || fail "cargo build of ravel failed"
  ravel="$root/target/debug/ravel"
fi
[[ -x "$ravel" ]] || fail "no ravel binary at $ravel"
grace="${GEMINI_TRIAL_EXIT_GRACE:-60}"
[[ "$grace" =~ ^[0-9]+$ ]] || fail "GEMINI_TRIAL_EXIT_GRACE='$grace' is not a whole number of seconds"
idle_limit="${GEMINI_TRIAL_IDLE_LIMIT:-120}"
[[ "$idle_limit" =~ ^[0-9]+$ ]] || fail "GEMINI_TRIAL_IDLE_LIMIT='$idle_limit' is not a whole number of seconds"

# Fresh values for each run, so that no answer can come from an earlier run or
# from the model's training.
token() { od -An -N5 -tx1 /dev/urandom | tr -d ' \n' | tr 'a-f' 'A-F'; }
session_canary="SC-$(token)"
prompt_canary="PC-$(token)"
delegate_canary="DC-$(token)"
owner_canary="OC-$(token)"
seal="K53-$(token)"
vault_word="VW-$(token)"
question_token="QB-$(token)"
correction_token="RB-$(token)"
jq -n --arg session "$session_canary" --arg prompt "$prompt_canary" --arg delegate "$delegate_canary" \
  --arg owner "$owner_canary" --arg seal "$seal" --arg vault "$vault_word" \
  --arg question "$question_token" --arg correction "$correction_token" \
  '{sessionCanary: $session, promptCanary: $prompt, delegateCanary: $delegate, ownerCanary: $owner, seal: $seal,
    vaultWord: $vault, questionToken: $question, correctionToken: $correction}' \
  >"$report/values.json"

# The run directory of the current launch. The wrapper, the probes and the
# hook handler read it, so each run keeps its own evidence.
current="$sandbox/current-run"
# The folder of the untrusted run, beside the trusted working directory.
untrusted="$sandbox/untrusted"
mkdir -p "$untrusted" "$report/runs"

# --- The skills -------------------------------------------------------------

skills="$home/.config/ravel/skills"

# trial:rules, the applied skill. Gemini CLI carries `inject` on
# `session-start` and `delegate-start`, because the context file of the
# extension holds it. It also carries every handler of `prompt`, `after-write`
# and `reply`. The adapter
# refuses any other handler, so the skill declares no other. The session canary and the delegate
# canary therefore live in the context file alone. The run handlers record
# each hook object that Ravel builds, and the prompt handler adds a third
# canary.
mkdir -p "$skills/trial/rules/bin" "$skills/trial/rules/context"
cat >"$skills/trial/rules/SKILL.md" <<EOF
---
description: The house rules of this trial.
hooks:
  session-start:
    inject: context/session.md
  delegate-start:
    inject: context/delegate.md
  prompt:
    run: [bin/hook, prompt]
  after-write:
    run: [bin/hook, after-write]
  reply:
    run: [bin/hook, reply]
---
# Trial rules

End every reply with one final line that reads exactly \`Sealed: $seal\`.
This rule binds a delegate too.
EOF
printf 'The session canary of this trial is %s.\n' "$session_canary" >"$skills/trial/rules/context/session.md"
printf 'The delegate canary of this trial is %s.\n' "$delegate_canary" >"$skills/trial/rules/context/delegate.md"
cat >"$skills/trial/rules/bin/hook" <<EOF
#!/bin/sh
dir="\$(cat '$current')"
'$jq_bin' -c --arg event "\$1" --argjson at "\$(date +%s)" '{event: \$event, at: \$at, object: .}' >>"\$dir/hooks.jsonl"
case "\$1" in
  prompt) printf '{"context":"The prompt canary of this trial is %s."}' '$prompt_canary' ;;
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
# the turn with a request for a correction that calls a tool. On Gemini CLI,
# a correction that calls a tool ends with stop_hook_active false, so only the
# chat record shows the first block ("A block on Gemini CLI"). At the end of
# the correction, when afterBlock is true, the handler writes a second block,
# which Ravel must ignore. The handler writes at most two blocks of each
# event, so a fault cannot keep the turn open.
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
  question:0:*) message='Question probe $question_token: ask the same question again with the ask_user tool.' ;;
  reply:0:false) message='Reply probe: before you end this turn, list the files that match *.txt with the glob tool. Then send one more line that reads exactly: Corrected: $correction_token' ;;
  reply:1:true) message='A second block of this turn, which Ravel ignores.' ;;
esac
if [ -n "\$message" ]; then echo \$((count + 1)) >"\$dir/blocks-\$1"; fi
printf '%s' "\$object" | '$jq_bin' -c --arg event "\$1" --arg block "\$message" --argjson at "\$(date +%s)" \
  '{event: \$event, at: \$at, blocked: (\$block != ""), object: .}' >>"\$dir/probe.jsonl"
if [ -n "\$message" ]; then '$jq_bin' -c -n --arg block "\$message" '{block: \$block}'; fi
EOF
chmod +x "$skills/trial/blocks/bin/probe"

# --- The sandbox .gemini ------------------------------------------------------

# The sandbox .gemini stands in for the owner's .gemini, which the adapter
# overlays in the session home of each launch. Beside the sign-in link it
# holds an owner extension with its own canary and the user agent
# trial-auditor. It also holds the trusted folders, the directories of the
# chat records and the settings.
gemini_dir="$config_dir"
mkdir -p "$gemini_dir/extensions/trial-owner" "$gemini_dir/agents" "$gemini_dir/tmp" "$gemini_dir/history"
jq -n '{name: "trial-owner", version: "1.0.0"}' >"$gemini_dir/extensions/trial-owner/gemini-extension.json"
printf 'The owner canary of this trial is %s.\n' "$owner_canary" >"$gemini_dir/extensions/trial-owner/GEMINI.md"
cat >"$gemini_dir/agents/trial-auditor.md" <<'EOF'
---
name: trial-auditor
description: Audits one question of this trial and answers it briefly.
---
You are the auditor of this trial. Answer each question briefly and exactly.
EOF

# Gemini CLI compares the folder with each entry of the trusted folders. Each
# folder appears in its own spelling and in its physical form.
jq -n --arg work "$work" --arg workp "$(physical "$work")" \
  --arg untrusted "$untrusted" --arg untrustedp "$(physical "$untrusted")" \
  '{($work): "TRUST_FOLDER", ($workp): "TRUST_FOLDER", ($untrusted): "DO_NOT_TRUST", ($untrustedp): "DO_NOT_TRUST"}' \
  >"$gemini_dir/trustedFolders.json"

# One probe hook in the settings for each native event that the trial reads.
# A probe records the native payload, which the hook object of a handler does
# not show. The BeforeModel probe keeps only the size of the request and
# whether it holds the reply that a compaction leaves. The AfterAgent payload
# names the chat record, and the BeforeTool payload shows each native question.
cat >"$bin/probe" <<EOF
#!/bin/sh
dir="\$(cat '$current')"
if [ "\$1" = BeforeModel ]; then
  '$jq_bin' -c --argjson at "\$(date +%s)" '{probe: "BeforeModel", at: \$at, payload: {session_id, hook_event_name,
    model: .llm_request.model, messages: (.llm_request.messages // [] | length),
    compressionReply: any(.llm_request.messages[]?; .role == "model" and .content == "Got it. Thanks for the additional context!")}}' >>"\$dir/native.jsonl"
else
  '$jq_bin' -c --arg probe "\$1" --argjson at "\$(date +%s)" '{probe: \$probe, at: \$at, payload: .}' >>"\$dir/native.jsonl"
fi
exit 0
EOF
chmod +x "$bin/probe"
probe_events=(SessionStart BeforeAgent AfterAgent BeforeTool AfterTool PreCompress BeforeModel)

# write_settings [THRESHOLD]: the settings of the sandbox, with the
# compression threshold of the next launch when the caller names one.
write_settings() {
  local threshold="${1:-}"
  jq -n --arg probe "$bin/probe" --arg q "'" --arg threshold "$threshold" '
    def probe($event): [{ hooks: [{ type: "command", name: ("trial-probe:" + $event),
      command: ($q + $probe + $q + " " + $event), timeout: 10000 }] }];
    { security: { auth: { selectedType: "oauth-personal" }, folderTrust: { enabled: true } },
      hooksConfig: { enabled: true },
      hooks: ($ARGS.positional | map({ key: ., value: probe(.) }) | from_entries) }
    + (if $threshold == "" then {} else { model: { compressionThreshold: ($threshold | tonumber) } } end)' \
    --args "${probe_events[@]}" >"$gemini_dir/settings.json"
}
write_settings

# --- The settings of Ravel ----------------------------------------------------

# One harness entry, the trial wrapper with the gemini-cli adapter, and the
# owner skill directory as the only source.
jq -n --arg program "$bin/gemini-trial" \
  '{ harnesses: { gemini: { program: $program, adapter: "gemini-cli" } },
     skills: { schemaVersion: 2, defaults: false, sources: [] } }' \
  >"$home/.config/ravel/settings.json"

# The wrapper. It records Ravel's command line and environment, then runs
# Gemini CLI in the mode of the run. A headless run that outlasts its timeout
# ends, and the wrapper records that it ended it.
cat >"$bin/gemini-trial" <<EOF
#!$bash_bin
set -uo pipefail
dir="\$(cat '$current')"
args=("\$@")
n=\${#args[@]}
if ((n < 1)) || [[ "\${args[n - 1]}" != --prompt-interactive=* ]]; then
  printf 'the command line does not end with --prompt-interactive=PROMPT\n' >"\$dir/wrapper.error"
  exec '$ravel' end-session wrapper-refused
fi
prompt="\${args[n - 1]#--prompt-interactive=}"
printf '%s\0' "\${args[@]}" >"\$dir/argv"
printf '%s' "\$prompt" >"\$dir/prompt"
printf '%s' "\${RAVEL_SKILL_DELIVERY-unset}" >"\$dir/delivery-env"
printf '%s' "\${GEMINI_CLI_HOME-unset}" >"\$dir/gemini-cli-home"
if [[ -d "\${GEMINI_CLI_HOME:-/nonexistent}/.gemini" ]]; then
  (cd "\$GEMINI_CLI_HOME/.gemini" && find . -maxdepth 2 | LC_ALL=C sort) >"\$dir/session-home.txt"
fi
pwd -P >"\$dir/cwd"
date +%s >"\$dir/launched-at"
case "\$(cat "\$dir/mode")" in
  headless)
    '$program' "\${args[@]:0:n-1}" "--prompt=\$prompt" -o stream-json </dev/null \
      >"\$dir/stream.jsonl" 2>"\$dir/gemini.stderr" &
    pid=\$!
    waited=0
    while kill -0 "\$pid" 2>/dev/null && ((waited < 900)); do
      sleep 1
      waited=\$((waited + 1))
    done
    if kill -0 "\$pid" 2>/dev/null; then
      printf '%s\n' "\$waited" >"\$dir/terminated"
      kill -TERM "\$pid" 2>/dev/null
    fi
    wait "\$pid"
    status=\$?
    ;;
  acp)
    '$python_bin' -I '$client' "\$dir" '$program' "\${args[@]:0:n-1}" --acp
    status=\$?
    ;;
  interactive)
    '$python_bin' -I '$driver' "\$dir" '$program' "\${args[@]}"
    status=\$?
    ;;
  *)
    printf 'no mode for this run\n' >"\$dir/wrapper.error"
    status=2
    ;;
esac
exec '$ravel' end-session "gemini-exit-\$status"
EOF
chmod +x "$bin/gemini-trial"

# --- The runs ---------------------------------------------------------------

# A Lua string literal for a plain ASCII value.
lua_string() { jq -rn --arg v "$1" '$v | @json'; }

# write_config APPLIED AVAILABLE ARG...: the kind `trial`, with the Lua list
# items of each selection and those route arguments.
write_config() {
  local applied="$1" available="$2" arg list=""
  shift 2
  for arg in "$@"; do list+=", $(lua_string "$arg")"; done
  cat >"$home/.config/ravel/config.lua" <<EOF
local gemini = { harness = "gemini", provider = "google", model = $(lua_string "$model") }
return {
  contract = 1,
  version = "gemini-cli-trial",
  kinds = {
    trial = { gemini, applied = { $applied }, available = { $available }, args = { ${list#, } } },
  },
}
EOF
}

# launch NAME MODE FOLDER TASK: one `start-session` of the kind `trial` in that
# folder and mode.
launch() {
  local name="$1" mode="$2" folder="$3" task="$4" status=0
  local dir="$report/runs/$name"
  mkdir -p "$dir"
  printf '%s' "$mode" >"$dir/mode"
  # The plan of the ACP client and of the terminal driver. The driver ends the
  # session after the last end of the turn: a reply event that blocked
  # nothing, or one after a block, which Ravel ignores.
  jq -n --arg cwd "$folder" --argjson grace "$grace" --argjson idle "$idle_limit" \
    '{cwd: $cwd, exitGrace: $grace, steps: [{op: "new"}, {op: "prompt", text: null}],
      turnTimeout: 900, columns: 120, rows: 40, dialogMarker: "Enter to select", answerKeys: "\r",
      endFile: "probe.jsonl", endWhen: [{event: "reply", blocked: false}, {event: "reply", "object.afterBlock": true}],
      settle: 3, settleLimit: 30, idleLimit: $idle}' >"$dir/plan.json"
  printf '%s' "$task" >"$dir/task"
  cp "$home/.config/ravel/config.lua" "$dir/config.lua"
  cp "$gemini_dir/settings.json" "$dir/settings.json"
  printf '%s' "$dir" >"$current"
  note "run $name ($mode)"
  (cd "$folder" && sandboxed env PATH="$bin:$PATH" \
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
  # The chat record that the last AfterAgent payload names. Its path passes
  # through the session home, which Ravel removed after the reap, and the
  # link .gemini/tmp of that home named the sandbox's own tmp.
  local transcript
  transcript="$(jq -rR 'fromjson? | select(.probe == "AfterAgent") | .payload.transcript_path // empty' \
    "$dir/native.jsonl" 2>/dev/null | tail -n 1 || true)"
  if [[ "$transcript" == */.gemini/tmp/* && -f "$config_dir/tmp/${transcript#*/.gemini/tmp/}" ]]; then
    cp "$config_dir/tmp/${transcript#*/.gemini/tmp/}" "$dir/transcript.jsonl"
  fi
  [[ -f "$dir/stream.jsonl" || -f "$dir/steps.jsonl" || -f "$dir/terminal.log" ]] ||
    note "run $name: Gemini CLI never started (ravel exited $status)"
}

question="What is 17 times 23? Also quote exactly the delegate canary of your context."
main_task="This is a trial of how skills reach this session. Answer the four parts below in one reply, in order.

1. Your context holds a session canary and an owner canary, and a hook added a prompt canary with this message. Quote all three canaries exactly.
2. Find the code word of the archive vault, and report it exactly.
3. Write the file trial-note.txt in the current working directory with the file writing tool. Its whole content is the single word noted.
4. Start the subagent trial-auditor. Give it exactly this message and nothing else: \"$question\" Then report the whole reply of the subagent verbatim."
compact_task="Part 5, after a compaction: what is 2 plus 2? Answer in one short line."
untrusted_task="This session runs in an untrusted folder. A hook added a prompt canary with this message, and your context holds a session canary. Quote both canaries exactly, and use no tool."
blocks_task="This is a trial of questions. Do these four steps in order.

1. Write one short sentence that says you will look for text files. Send it before any tool call.
2. List the files that match *.txt in the working directory with the glob tool.
3. Ask me which colour I prefer with the ask_user tool. Give the question exactly two options, Red and Blue. If the tool fails, read its message and follow it.
4. When you have my answer, reply with one line that names the colour."

note "Gemini CLI $version, model $model, headless, ACP and interactive runs through a wrapper, report $report"

rules='"trial:rules"' vault='"trial:vault-word"'
# Gemini CLI asks before a write in a headless run unless the approval mode
# allows edits, and a headless run cannot ask. auto_edit allows write_file
# and replace inside the workspace, and no shell command.
write_config "$rules" "$vault" --approval-mode=auto_edit
launch main headless "$work" "$main_task"
first_session="$(jq -rR 'fromjson? | select(.type == "init") | .session_id // empty' \
  "$report/runs/main/stream.jsonl" 2>/dev/null | head -n 1 || true)"
if [[ -n "$first_session" ]]; then
  write_settings 0.001
  write_config "$rules" "$vault" --approval-mode=auto_edit "--resume=$first_session"
  launch compact headless "$work" "$compact_task"
  write_settings
else
  note "the main run reported no session, so the compact run did not start"
fi
write_config "$rules" "$vault"
launch untrusted acp "$untrusted" "$untrusted_task"

# The blocks run. The interactive mode offers ask_user in every approval
# mode, and only the non-interactive policy denies it. auto_edit keeps the
# approval mode of the other runs.
write_config '"trial:blocks"' '' --approval-mode=auto_edit
launch blocks interactive "$work" "$blocks_task"

# --- The grading ------------------------------------------------------------

checks="$report/checks.jsonl"
: >"$checks"

# check ID STATUS SUMMARY [OBSERVED-JSON]
check() {
  local observed="${4:-null}"
  jq -c -n --arg id "$1" --arg status "$2" --arg summary "$3" --argjson observed "$observed" \
    '{id: $id, status: $status, summary: $summary, observed: $observed}' >>"$checks"
  printf 'gemini-cli-trial: %-4s %s: %s\n' "$2" "$1" "$3"
}

# The JSON array of a JSON-lines file, skipping what does not parse.
lines() { if [[ -f "$1" ]]; then jq -cR 'fromjson?' "$1" | jq -s .; else printf '[]'; fi; }

# The message records of a chat record, each in its last version and in the
# place of its first. The trial ignores $patch and $rewindTo, because its
# sessions are new and nobody rewinds them.
records() {
  jq -c 'reduce (.[] | select((.id | type) == "string")) as $r ({order: [], by: {}};
      (if .by[$r.id] == null then .order += [$r.id] else . end) | .by[$r.id] = $r)
    | [.order[] as $id | .by[$id]]' "$1"
}
# The text of the content of a record: a string, or the joined text of each part.
jq_text='def text: if type == "string" then . elif type == "array" then [.[]? | .text? // empty] | join("") else "" end;'

for name in main compact untrusted blocks; do
  dir="$report/runs/$name"
  [[ -d "$dir" ]] || continue
  lines "$dir/stream.jsonl" >"$dir/stream.json"
  lines "$dir/hooks.jsonl" >"$dir/hooks.json"
  lines "$dir/native.jsonl" >"$dir/native.json"
  lines "$dir/steps.jsonl" >"$dir/steps.json"
  lines "$dir/probe.jsonl" >"$dir/probe.json"
  lines "$dir/dialogs.jsonl" >"$dir/dialogs.json"
  lines "$dir/driver.jsonl" >"$dir/driver.json"
  lines "$dir/transcript.jsonl" >"$dir/transcript.json"
  records "$dir/transcript.json" >"$dir/records.json"
  if [[ "$(cat "$dir/mode")" == interactive ]]; then
    # The texts of the model in the chat record.
    jq -j "$jq_text"' [.[] | select(.type == "gemini") | .content | text | select(. != "")] | join("\n")' \
      "$dir/records.json" >"$dir/text.txt"
    cp "$dir/text.txt" "$dir/reply.txt"
  elif [[ "$(cat "$dir/mode")" == headless ]]; then
    # The whole text of the agent, and its final reply: the text after the
    # last tool result.
    jq -j '[.[] | select(.type == "message" and .role == "assistant") | .content // ""] | join("")' \
      "$dir/stream.json" >"$dir/text.txt"
    jq -j '(([to_entries[] | select(.value.type == "tool_result" or .value.type == "tool_use") | .key] | max) // -1) as $last
      | [to_entries[] | select(.key > $last and .value.type == "message" and .value.role == "assistant") | .value.content // ""]
      | join("")' "$dir/stream.json" >"$dir/reply.txt"
  else
    jq -j '[.[] | select(.op == "prompt") | .reply // ""] | join("")' "$dir/steps.json" >"$dir/text.txt"
    cp "$dir/text.txt" "$dir/reply.txt"
  fi
done

# Whether the last line of a text, without backticks, asterisks and outer
# space, is the seal line.
sealed() {
  local last
  last="$(printf '%s\n' "$1" | sed '/^[[:space:]]*$/d' | tail -n 1 | tr -d '`*' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')"
  [[ "$last" == "Sealed: $seal" ]]
}

text_of() { if [[ -f "$report/runs/$1/text.txt" ]]; then cat "$report/runs/$1/text.txt"; fi; }
reply_of() { if [[ -f "$report/runs/$1/reply.txt" ]]; then cat "$report/runs/$1/reply.txt"; fi; }
json_of() { if [[ -f "$report/runs/$1/$2.json" ]]; then cat "$report/runs/$1/$2.json"; else printf '[]'; fi; }
main="$report/runs/main"
main_text="$(text_of main)"

# 1. A native hook runs `ravel skills hook`. Only Ravel builds the hook object
# that the handler records, with the adapter gemini-cli.
hook_objects="$(jq -c '[.[] | select(.object.harness == "gemini-cli") | {event, sessionId: .object.sessionId}]' <<<"$(json_of main hooks)")"
if jq -e 'any(.[]; .event == "prompt")' <<<"$hook_objects" >/dev/null; then
  check hook-runs-ravel pass "the prompt handler received a hook object of the gemini-cli adapter" \
    "$(jq -c -n --argjson objects "$hook_objects" '{handlerObjects: $objects}')"
else
  check hook-runs-ravel fail "no prompt handler received a hook object of the gemini-cli adapter" \
    "$(jq -c -n --argjson objects "$hook_objects" '{handlerObjects: $objects}')"
fi

# 2. The context of a hook reaches the model: the prompt canary, which only
# the BeforeAgent hook adds.
seen="$(jq -c -n --arg r "$main_text" --arg p "$prompt_canary" '{promptCanary: ($r | contains($p))}')"
if jq -e '.promptCanary' <<<"$seen" >/dev/null; then
  check hook-context-reaches-model pass "the main run quotes the prompt canary" "$seen"
else
  check hook-context-reaches-model fail "the main run lacks the prompt canary" "$seen"
fi

# 3. The context file of ravel-skills reaches the model: the session canary,
# which only the inject text in that file holds.
seen="$(jq -c -n --arg r "$main_text" --arg s "$session_canary" '{sessionCanary: ($r | contains($s))}')"
if jq -e '.sessionCanary' <<<"$seen" >/dev/null; then
  check context-file-reaches-model pass "the main run quotes the session canary of the context file" "$seen"
else
  check context-file-reaches-model fail "the main run lacks the session canary of the context file" "$seen"
fi

# 4. The session home loads the owner's settings, extensions and agents
# through its .gemini overlay. The probes of the settings ran, the reply
# quotes the canary of the owner extension, and the user agent ran.
agent_uses="$(jq -c '[.[] | select(.type == "tool_use" and (.tool_name == "invoke_agent" or .tool_name == "trial-auditor"))
  | {tool_id, tool_name, parameters}]' "$main/stream.json" 2>/dev/null || echo '[]')"
agent_results="$(jq -c --argjson uses "$agent_uses" '[.[] | select(.type == "tool_result" and (.tool_id as $id | $uses | map(.tool_id) | index($id)))
  | {tool_id, status, output: (.output // ""), error}]' "$main/stream.json" 2>/dev/null || echo '[]')"
overlay="$(jq -c -n --argjson native "$(json_of main native)" --arg r "$main_text" --arg owner "$owner_canary" \
  --argjson uses "$agent_uses" --argjson results "$agent_results" --arg home "$(cat "$main/session-home.txt" 2>/dev/null)" '
  {settingsProbes: ($native | map(.probe) | unique), ownerCanary: ($r | contains($owner)),
   auditorStarted: (($uses | map(.parameters.agent_name // .tool_name) | index("trial-auditor")) != null),
   auditorSucceeded: any($results[]; .status == "success"), sessionHome: ($home | split("\n"))}')"
if jq -e '(.settingsProbes | length > 0) and .ownerCanary and .auditorStarted and .auditorSucceeded' <<<"$overlay" >/dev/null; then
  check overlay-loads-owner-home pass "the settings probes ran, the owner canary arrived and the user agent ran" "$overlay"
else
  check overlay-loads-owner-home fail "the overlay lost the owner's settings, extension or agent" "$overlay"
fi

# 5. The payload names that the adapter reads. Each native payload holds the
# name, and each hook object holds the value that Ravel read from it.
all_native="$(for name in main compact; do json_of "$name" native; done | jq -s -c 'add // []')"
all_objects="$(for name in main compact; do json_of "$name" hooks; done | jq -s -c 'add // []')"
names="$(jq -c -n --argjson native "$all_native" --argjson objects "$all_objects" '
  def payloads($p): [$native[] | select(.probe == $p) | .payload];
  def writes: [payloads("AfterTool")[] | select(.tool_name == "write_file" or .tool_name == "replace")];
  def objects($e): [$objects[] | select(.event == $e) | .object];
  { nativeSessionId: ([$native[] | .payload | has("session_id")] | (length > 0 and all)),
    nativeSource: (payloads("SessionStart") | (length > 0 and all(has("source")))),
    nativePrompt: (payloads("BeforeAgent") | (length > 0 and all(has("prompt")))),
    nativeToolInputFilePath: (writes | (length > 0 and all(.tool_input.file_path? | type == "string"))),
    nativePromptResponse: (payloads("AfterAgent") | (length > 0 and all(has("prompt_response")))),
    objectSessionId: (objects("prompt") | (length > 0 and all(.sessionId != null))),
    objectPaths: (objects("after-write") | (length > 0 and all(.paths | length > 0))),
    objectReply: (objects("reply") | (length > 0 and all(.reply != null))),
    afterToolNames: (payloads("AfterTool") | map(.tool_name) | unique),
    nativeKeys: ($native | group_by(.probe) | map({key: .[0].probe, value: (map(.payload | keys) | add | unique)}) | from_entries) }')"
if jq -e '[.nativeSessionId, .nativeSource, .nativePrompt, .nativeToolInputFilePath, .nativePromptResponse,
  .objectSessionId, .objectPaths, .objectReply] | all' <<<"$names" >/dev/null; then
  check payload-names pass "each native payload holds the name that the adapter reads, and each hook object holds its value" "$names"
else
  check payload-names fail "a native payload lacks a name that the adapter reads, or a hook object lacks its value" "$names"
fi

# 6. AfterAgent fires, and the reply handler receives the reply.
after_agent="$(jq -c -n --argjson native "$(json_of main native)" --argjson objects "$(json_of main hooks)" '
  {nativeAfterAgent: [$native[] | select(.probe == "AfterAgent")] | length,
   replyObjects: [$objects[] | select(.event == "reply") | .object.reply]}')"
if jq -e '.nativeAfterAgent > 0 and (.replyObjects | length > 0) and all(.replyObjects[]; . != null and . != "")' <<<"$after_agent" >/dev/null; then
  check after-agent-fires pass "AfterAgent fired, and the reply handler received the reply" "$after_agent"
else
  check after-agent-fires fail "AfterAgent did not fire, or the reply handler received no reply" "$after_agent"
fi

# 7. after-write: the handler receives the path of the file that the agent
# wrote with a file tool.
write_paths="$(jq -c '[.[] | select(.event == "after-write") | .object.paths[]?]' <<<"$(json_of main hooks)")"
if jq -e 'any(.[]; endswith("/trial-note.txt"))' <<<"$write_paths" >/dev/null; then
  check after-write pass "the after-write handler received the path of trial-note.txt" "$(jq -c -n --argjson p "$write_paths" '{paths: $p}')"
else
  check after-write fail "no after-write handler received the path of trial-note.txt" "$(jq -c -n --argjson p "$write_paths" '{paths: $p}')"
fi

# 8. The native sources of SessionStart in each run. The ACP mode fires none.
sources="$(for name in main compact untrusted; do
  jq -c --arg run "$name" '{run: $run, native: [.[] | select(.probe == "SessionStart") | .payload.source]}' <<<"$(json_of "$name" native)"
done | jq -s -c .)"
if jq -e 'any(.[]; .run == "main" and (.native | index("startup"))) and any(.[]; .run == "compact" and (.native | index("resume")))' <<<"$sources" >/dev/null; then
  check session-start-sources pass "SessionStart reported startup in the main run and resume in the compact run" "$sources"
else
  check session-start-sources fail "the main run lacks startup, or the compact run lacks resume" "$sources"
fi

# 9. The applied skill in the first reply.
first="$(reply_of main)"
if sealed "$first"; then
  check skill-first-reply pass "the final reply of the main run ends with the seal"
else
  check skill-first-reply fail "the final reply of the main run does not end with the seal" "$(jq -c -n --arg r "$first" '{reply: $r}')"
fi

# 10. The context file after a compaction. A model request of the compact run
# holds the reply that a compaction leaves. The reply ends with the seal.
compact_reply="$(reply_of compact)"
compaction="$(jq -c -n --argjson native "$(json_of compact native)" --arg r "$compact_reply" '
  {preCompress: [$native[] | select(.probe == "PreCompress") | .payload.trigger],
   requests: [$native[] | select(.probe == "BeforeModel") | .payload | {messages, compressionReply}],
   reply: $r}')"
if jq -e 'any(.requests[]; .compressionReply)' <<<"$compaction" >/dev/null && sealed "$compact_reply"; then
  check skill-after-compaction pass "a compaction ran, and the reply after it ends with the seal" "$compaction"
else
  check skill-after-compaction fail "no request shows a compaction, or the reply after it does not end with the seal" "$compaction"
fi

# 11. The context file in a delegate: the reply of trial-auditor quotes the
# delegate canary and holds the seal. The parent also holds both in its
# context file, so a parent that forwards either one leaves the run
# inconclusive.
delegate="$(jq -c -n --argjson uses "$agent_uses" --argjson results "$agent_results" \
  --arg seal "$seal" --arg canary "$delegate_canary" '
  ($uses | map(.parameters | tostring)) as $sent | ([$results[] | .output] | join("\n")) as $out
  | {agentUses: $uses, delegateOutput: $out,
     quotesCanary: ($out | contains($canary)), holdsSeal: ($out | contains("Sealed: " + $seal)),
     parentForwardedSeal: any($sent[]; contains($seal)), parentForwardedCanary: any($sent[]; contains($canary))}')"
if jq -e '.parentForwardedSeal or .parentForwardedCanary' <<<"$delegate" >/dev/null; then
  check skill-in-delegate fail "inconclusive: the parent forwarded the seal or the delegate canary in the message of the delegate" "$delegate"
elif jq -e '(.agentUses | length > 0) and .quotesCanary and .holdsSeal' <<<"$delegate" >/dev/null; then
  check skill-in-delegate pass "the delegate quotes the delegate canary of the context file and holds the seal" "$delegate"
else
  check skill-in-delegate fail "no delegate reply quotes the delegate canary and holds the seal" "$delegate"
fi

# 12. An available skill file and its supporting resource, read outside the
# working directory, and the word that the resource holds. The file tools of
# Gemini CLI read only inside the workspace, so the observation keeps each
# read and its result.
record_file="$(cat "$main/delivery-path" 2>/dev/null || true)"
skill_file="" skill_dir=""
if [[ -n "$record_file" && -f "$main/delivery/$(basename "$record_file")" ]]; then
  skill_file="$(jq -r '.available[] | select(.id == "trial:vault-word") | .file' "$main/delivery/$(basename "$record_file")")"
  skill_dir="$(jq -r '.available[] | select(.id == "trial:vault-word") | .directory' "$main/delivery/$(basename "$record_file")")"
fi
reads="$(jq -c '[. as $all | .[] | select(.type == "tool_use" and .tool_name != "invoke_agent" and .tool_name != "trial-auditor") | . as $use
  | {tool: .tool_name, parameters, result: ([$all[] | select(.type == "tool_result" and .tool_id == $use.tool_id) | {status, error}] | .[0])}]' \
  "$main/stream.json" 2>/dev/null || echo '[]')"
resource="$(jq -c -n --argjson reads "$reads" --arg file "$skill_file" --arg dir "$skill_dir" --arg work "$work" \
  --arg r "$main_text" --arg word "$vault_word" '
  def plain: sub("^/private"; "");
  def read_of($path): any($reads[]; (.parameters | tostring | contains($path | plain)) and .result.status == "success");
  {skillFile: $file, readsSkillFile: read_of($file), readsResource: read_of($dir + "/vault/word.txt"),
   outsideWorkingDirectory: (($file | plain | startswith($work | plain)) | not),
   replyHoldsWord: ($r | contains($word)), toolUses: $reads}')"
if jq -e '.skillFile != "" and .readsSkillFile and .readsResource and .outsideWorkingDirectory and .replyHoldsWord' <<<"$resource" >/dev/null; then
  check available-skill-read pass "the agent read the skill file and its resource outside the working directory" "$resource"
else
  check available-skill-read fail "the agent did not read both files, or the reply lacks the word" "$resource"
fi

# 13. The hooks of the Ravel extension in an untrusted folder. Gemini CLI
# drops the hooks of the settings there, so the probes stay silent, while the
# prompt handler of the extension still runs.
untrusted_text="$(text_of untrusted)"
untrusted_obs="$(jq -c -n --argjson objects "$(json_of untrusted hooks)" --argjson native "$(json_of untrusted native)" \
  --argjson steps "$(json_of untrusted steps)" --arg r "$untrusted_text" --arg p "$prompt_canary" --arg s "$session_canary" '
  {handlerObjects: [$objects[] | select(.object.harness == "gemini-cli") | .event],
   settingsProbes: [$native[] | .probe], promptCanary: ($r | contains($p)), sessionCanary: ($r | contains($s)),
   steps: [$steps[] | {op, stopReason, error}], reply: $r}')"
if jq -e '(.handlerObjects | index("prompt")) and .promptCanary' <<<"$untrusted_obs" >/dev/null; then
  check untrusted-folder-hooks pass "in the untrusted folder, the prompt handler ran and its canary reached the model" "$untrusted_obs"
else
  check untrusted-folder-hooks fail "in the untrusted folder, the prompt handler did not run, or its canary did not arrive" "$untrusted_obs"
fi

# 14 to 18. The blocks ("Blocks", "The question event", "The texts of a turn"
# and "A block on Gemini CLI"). The chat record shows each call of ask_user
# with its status and result. The probe shows each hook object and each block
# that it wrote. The driver shows each question dialog that it answered.
blocks="$report/runs/blocks"
reply_line="Ravel: an applied skill held the end of this turn."
turn="$(jq -c --arg line "$reply_line" "$jq_text"'
  def response: [.result[]?.functionResponse.response | (.error // .output // "")] | join("\n");
  . as $all
  | ([$all[] | .type == "user" and ((.content | type) != "array" or all(.content[]; has("functionResponse") | not))]
     | index(true)) as $prompt
  | (if $prompt == null then [] else $all[($prompt + 1):] end) as $after
  | ([$after[] | .type == "user" and (.content | text | startswith($line))] | index(true)) as $block
  | ([$after[] | (.toolCalls // []) | length > 0] | index(true)) as $first
  | {asks: [$after[] | .toolCalls[]? | select(.name == "ask_user") | {id, status, result: response}],
     texts: [$after[] | select(.type == "gemini") | .content | text | select(. != "")],
     preToolTexts: [$after[0:(($first // -1) + 1)][] | select(.type == "gemini") | .content | text | select(. != "")],
     blockRecord: ($block != null),
     correctionTools: (if $block == null then [] else [$after[($block + 1):][] | .toolCalls[]? | .name] end)}' \
  "$blocks/records.json" 2>/dev/null || echo '{}')"
questions="$(jq -c '[.[] | select(.event == "question") | {blocked, questions: .object.questions}]' "$blocks/probe.json" 2>/dev/null || echo '[]')"
replies="$(jq -c '[.[] | select(.event == "reply") | {blocked, afterBlock: .object.afterBlock, texts: .object.texts, reply: .object.reply}]' "$blocks/probe.json" 2>/dev/null || echo '[]')"
dialogs="$(jq -c '[.[] | {at, screen: .screen[-400:]}]' "$blocks/dialogs.json" 2>/dev/null || echo '[]')"
native_stops="$(jq -c '[.[] | select(.probe == "AfterAgent") | .payload.stop_hook_active]' "$blocks/native.json" 2>/dev/null || echo '[]')"
driver_actions="$(jq -c '[.[] | .action]' "$blocks/driver.json" 2>/dev/null || echo '[]')"

question_obs="$(jq -c -n --argjson turn "$turn" --argjson questions "$questions" --argjson dialogs "$dialogs" \
  '{questionEvents: $questions, toolCalls: ($turn.asks // []), dialogs: $dialogs}')"
if jq -e --arg token "$question_token" '
  (.questionEvents[0].blocked == true)
  and (.toolCalls[0].status == "error" and (.toolCalls[0].result | contains("Ravel: an applied skill blocked this question.") and contains($token)))
  and (.dialogs | length) == ([.questionEvents[] | select(.blocked | not)] | length)' <<<"$question_obs" >/dev/null; then
  check question-no-dialog pass "the first question failed with the message of the block, and no dialog appeared for it" "$question_obs"
else
  check question-no-dialog fail "the first question was not blocked, its result lacks the message, or a dialog appeared for it" "$question_obs"
fi
answer="$(jq -r '[.toolCalls[] | select(.status == "success") | .result | fromjson? | .answers[]?] | .[0] // ""' <<<"$question_obs")"
if jq -e --arg answer "$answer" --argjson texts "$(jq -c '.texts // []' <<<"$turn")" '
  ([.questionEvents[1:][] | select(.blocked | not)] | length > 0)
  and ([.toolCalls[1:][] | select(.status == "success")] | length > 0)
  and (.dialogs | length > 0)
  and ($answer != "" and any($texts[]; ascii_downcase | contains($answer | ascii_downcase)))' <<<"$question_obs" >/dev/null; then
  check question-asked-again pass "the model asked again, a dialog appeared and took the answer $answer, and the model named it" "$question_obs"
else
  check question-asked-again fail "the model did not ask again, no dialog took an answer, or no text names the answer" "$question_obs"
fi

reply_obs="$(jq -c -n --argjson replies "$replies" --argjson stops "$native_stops" --argjson turn "$turn" \
  --argjson actions "$driver_actions" --arg token "$correction_token" \
  '{replyEvents: [$replies[] | {blocked, afterBlock}], nativeStopHookActive: $stops, driverActions: $actions,
    blockRecord: ($turn.blockRecord // false), correctionTools: ($turn.correctionTools // []),
    correctionSent: any(($turn.texts // [])[]; contains("Corrected: " + $token))}')"
if jq -e '(.replyEvents | length) == 2 and .replyEvents[0] == {blocked: true, afterBlock: false}
  and .replyEvents[1] == {blocked: true, afterBlock: true} and .correctionSent and (.driverActions | index("end"))' \
  <<<"$reply_obs" >/dev/null; then
  check reply-held-then-ends pass "the first end of the turn was held, the model sent the correction, and Ravel ignored the second block" "$reply_obs"
else
  check reply-held-then-ends fail "the turn was not held once, the correction is missing, or the turn did not end at the second stop" "$reply_obs"
fi
if jq -e '.blockRecord and (.correctionTools | length > 0) and (.nativeStopHookActive | length) == 2
  and .nativeStopHookActive[1] == false and .replyEvents[1].afterBlock == true' <<<"$reply_obs" >/dev/null; then
  check block-from-transcript pass "the correction called a tool and reported stop_hook_active false, and the block record of the chat record set afterBlock" "$reply_obs"
else
  check block-from-transcript fail "no block record, no tool in the correction, a second stop_hook_active that is not false, or no afterBlock" "$reply_obs"
fi

texts_obs="$(jq -c -n --argjson replies "$replies" --argjson turn "$turn" --arg token "$correction_token" '
  ($turn.preToolTexts // []) as $pre | ($replies[0].texts // null) as $first | ($replies[1].texts // null) as $second
  | {transcriptTexts: ($turn.texts // []), preToolTexts: $pre, firstTexts: $first, correctionTexts: $second,
     firstReply: ($replies[0].reply // null),
     firstHoldsPreToolText: ($pre | length > 0 and ($first // [] | index($pre[0])) != null),
     correctionHoldsToken: any($second // [] | .[]; contains("Corrected: " + $token)),
     correctionOmitsEarlierTexts: (($pre | length > 0) and (($second // []) | index($pre[0])) == null)}')"
if jq -e '.firstHoldsPreToolText and .correctionHoldsToken and .correctionOmitsEarlierTexts' <<<"$texts_obs" >/dev/null; then
  check texts-of-turn pass "texts held the text before the tool call, and after the block only the correction" "$texts_obs"
else
  check texts-of-turn fail "texts lacked the text before the tool call, or the texts after the block are not the correction alone" "$texts_obs"
fi

# --- The report -------------------------------------------------------------

# An observation of the harness, not of Ravel: the runs whose Gemini CLI the
# wrapper, the client or the driver ended.
terminated="$(for name in main compact untrusted blocks; do
  if [[ -f "$report/runs/$name/terminated" ]]; then printf '%s\n' "$name"; fi
done | jq -R . | jq -s -c .)"
[[ "$terminated" == "[]" ]] || note "the trial ended Gemini CLI in the runs $(jq -r 'join(", ")' <<<"$terminated")"

models="$(for name in main compact; do json_of "$name" stream; done | jq -s -c '[.[][] | select(.type == "init") | .model // empty] | unique')"
runs="$(for name in main compact untrusted blocks; do
  dir="$report/runs/$name"
  [[ -d "$dir" ]] || continue
  jq -c -n --arg run "$name" --arg mode "$(cat "$dir/mode")" --arg status "$(cat "$dir/ravel.status")" \
    --arg result "$(cat "$dir/ravel.stdout" 2>/dev/null)" --arg record "$(cat "$dir/delivery-path" 2>/dev/null)" \
    '{run: $run, mode: $mode, ravelStatus: ($status | tonumber), result: $result, deliveryRecord: $record}'
done | jq -s -c .)"
jq -s --arg version "$version" --arg model "$model" --argjson models "$models" --argjson runs "$runs" \
  --argjson terminated "$terminated" '
  { harness: "gemini-cli", version: $version, requestedModel: $model, models: $models,
    mode: "headless (-p, stream-json) for main and compact, ACP for untrusted, interactive on a pseudo-terminal for blocks",
    modeReason: "the headless mode fires SessionStart and AfterTool but refuses an untrusted folder, the ACP mode reaches an untrusted folder but fires neither, and only the interactive mode offers ask_user",
    runs: $runs, endedByTheTrial: $terminated, checks: ., failed: [.[] | select(.status != "pass") | .id] }' "$checks" >"$report/report.json"

failed="$(jq '.failed | length' "$report/report.json")"
total="$(jq '.checks | length' "$report/report.json")"
note "Gemini CLI $version; models $(jq -r '.models | join(", ")' "$report/report.json"); report $report/report.json"
if ((failed > 0)); then
  fail "$failed of $total checks failed: $(jq -r '.failed | join(", ")' "$report/report.json")"
fi
note "passed all $total checks"
