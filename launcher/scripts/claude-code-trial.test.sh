#!/usr/bin/env bash
# Test scripts/claude-code-trial.sh against a fake Claude Code, so that no test
# makes a real call. The real trial is the opt-in task harness:trial:claude.
#
# The fake reads the stream-json messages of the wrapper. It runs each declared
# hook, of the sandbox's user settings and of --settings, as Claude Code runs a
# hook, so the real `ravel skills hook` builds each hook object. It answers
# from what the hooks, the system file and the delivery record give it. In the
# blocks run it follows each denial of a question and each block of Stop, as
# Claude Code does. It asks the real permission host of the trial over MCP,
# and it writes the transcript entries that Ravel reads for `texts`. Each
# fault in FAKE_FAULTS makes it misbehave in one way, and the check that the
# fault breaks must fail, so no check reads clean for every input.
#
# Every run uses a fake real home, so no test links the owner's sign-in store.
set -euo pipefail
IFS=$'\n\t'

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
python3 -IB "$root/scripts/claude_write_test.py"
trial="$root/scripts/claude-code-trial.sh"
work="$(mktemp -d "${TMPDIR:-/tmp}/claude-code-trial-test.XXXXXX")"
# The reports keep copies of read-only delivery directories.
trap 'chmod -R u+w "$work" 2>/dev/null; rm -rf "$work"' EXIT

(cd "$root" && cargo build --locked --quiet -p ravel)
export CLAUDE_TRIAL_RAVEL="$root/target/debug/ravel"

# The caller's own values of the refused names must not decide these tests.
unset CLAUDE_CONFIG_DIR CLAUDE_SECURESTORAGE_CONFIG_DIR CLAUDE_CODE_PLUGIN_CACHE_DIR \
  CLAUDE_CODE_PLUGIN_DIRS CLAUDE_CODE_PLUGIN_SEED_DIR CLAUDE_TRIAL_REPORT CLAUDE_TRIAL_MODEL

fail() {
  printf 'claude-code-trial.test: %s\n' "$*" >&2
  exit 1
}

unset CLAUDE_TRIAL_ONLY CLAUDE_TRIAL_TRACE
# The fake real home: the sign-in store, beside configuration that a sandbox
# must never expose.
owner="$work/owner"
mkdir -p "$owner/Library/Keychains" "$owner/.claude/skills/real"
printf 'keychain\n' >"$owner/Library/Keychains/login.keychain-db"
printf '{"claudeAiOauth":{}}\n' >"$owner/.claude/.credentials.json"
printf '{"real":true}\n' >"$owner/.claude/settings.json"
printf -- '---\nname: real\n---\n' >"$owner/.claude/skills/real/SKILL.md"

digest() {
  (cd "$1" && find . -print | LC_ALL=C sort | while IFS= read -r path; do
    if [[ -L "$path" ]]; then
      printf 'L %s %s\n' "$path" "$(readlink "$path")"
    elif [[ -f "$path" ]]; then
      printf 'F %s %s\n' "$path" "$(cksum <"$path")"
    else
      printf 'D %s\n' "$path"
    fi
  done) | cksum
}
owner_digest="$(digest "$owner")"
python3 -IB "$root/scripts/claude_decision_test.py" "$work"
python3 -IB "$root/scripts/claude_context_test.py" "$work"
python3 -IB "$root/scripts/claude_pending_test.py" "$work"
python3 -IB "$root/scripts/claude_terminal_test.py"
python3 -IB "$root/scripts/claude_timing_test.py"
python3 -IB "$root/scripts/claude_children_test.py"
python3 -IB "$root/scripts/claude_acp_test.py"

# The fake Claude Code.
fake="$work/claude"
cat >"$fake" <<'FAKE'
#!/usr/bin/env bash
set -uo pipefail
IFS=$'\n\t'
if [[ "${1:-}" == --version ]]; then echo "9.9.9 (Claude Code)"; exit 0; fi
faults=",${FAKE_FAULTS:-},"
has() { [[ "$faults" == *",$1,"* ]]; }

# One record directory for each launch.
n=1
while ! mkdir "$FAKE_RECORD/launch-$n" 2>/dev/null; do n=$((n + 1)); done
rec="$FAKE_RECORD/launch-$n"
printf '%s\n' "$@" >"$rec/argv"
compgen -e | grep '^CLAUDE' >"$rec/claude-names" || true
[[ "${CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC:-}" == 1 ]] || exit 9

system="" settings="" plugins="" resume="" fork=0 debug="" mcp="" prompt_tool=""
while (($#)); do
  case "$1" in
    --mcp-config) mcp="$2"; shift 2 ;;
    --permission-prompt-tool) prompt_tool="$2"; shift 2 ;;
    --append-system-prompt-file) system="$2"; shift 2 ;;
    --settings) settings="$2"; shift 2 ;;
    --plugin-dir) plugins="$2"; shift 2 ;;
    --resume) resume="$2"; shift 2 ;;
    --fork-session) fork=1; shift ;;
    --debug-file) debug="$2"; shift 2 ;;
    --) echo "fake: a positional prompt beside stream-json input" >&2; exit 9 ;;
    --model | --effort | --add-dir | --output-format | --input-format | --tools | --allowedTools) shift 2 ;;
    *) shift ;;
  esac
done

uuid() { od -An -N16 -tx1 /dev/urandom | tr -d ' \n' | sed -E 's/^(.{8})(.{4})(.{4})(.{4})(.{12})$/\1-\2-\3-\4-\5/'; }
if [[ -n "$resume" && "$fork" == 0 ]]; then sid="$resume"; else sid="$(uuid)"; fi
# Events go to a copy of standard output, because run_hooks runs inside a
# command substitution.
exec 3>&1
emit() { printf '%s\n' "$1" >&3; }

# run_hooks EVENT PAYLOAD: each handler of the user settings and of --settings,
# exec form or shell form. It prints the joined additional context.
# Each output of the last call goes to hook-out, one per line, so that the
# caller can read a denial or a block.
run_hooks() {
  local event="$1" payload="$2" handler out context="" sources=()
  : >"$rec/hook-out"
  [[ -f "$HOME/.claude/settings.json" ]] && sources+=("$(cat "$HOME/.claude/settings.json")")
  if [[ -n "$settings" ]] && ! has no-hooks; then sources+=("$settings"); fi
  for source in "${sources[@]}"; do
    while IFS= read -r handler; do
      [[ -n "$handler" ]] || continue
      if jq -e 'has("args")' <<<"$handler" >/dev/null; then
        mapfile -t cmd < <(jq -r '.command, .args[]' <<<"$handler")
        out="$(printf '%s' "$payload" | "${cmd[@]}" 2>/dev/null)"
      else
        out="$(printf '%s' "$payload" | sh -c "$(jq -r '.command' <<<"$handler")" 2>/dev/null)"
      fi
      printf '%s\n' "$out" >>"$rec/hook-out"
      emit "$(jq -c -n --arg e "$event" --arg out "$out" \
        '{type: "system", subtype: "hook_response", hook_name: $e, hook_event: $e, stdout: $out, output: $out, outcome: "success", exit_code: 0}')"
      context+="$(jq -r '.hookSpecificOutput.additionalContext // empty' <<<"$out" 2>/dev/null)"
    done < <(jq -c --arg e "$event" '.hooks[$e][]?.hooks[]?' <<<"$source")
  done
  printf '%s' "$context"
}

# The transcript and the skill listing: one line for each session plugin
# skill, over a budget of 8,000 characters the name alone.
projects="$HOME/.claude/projects/fake"
mkdir -p "$projects"
listing="" names=() total=0
if [[ -n "$plugins" ]]; then
  while IFS= read -r file; do
    rel="${file#"$plugins"/}"
    name="${rel%%/*}:$(basename "$(dirname "$file")")"
    description="$(sed -n 's/^description: //p' "$file" | head -n 1 | jq -r '.')"
    names+=("$name")
    full="- $name: $description"
    total=$((total + ${#full} + 1))
  done < <(find "$plugins" -name SKILL.md | LC_ALL=C sort)
  budget=8000
  has wide-budget && budget=10000000
  remaining=$((budget - ${#names[@]} * 20))
  for name in "${names[@]}"; do
    file="$plugins/${name%%:*}/skills/${name#*:}/SKILL.md"
    description="$(sed -n 's/^description: //p' "$file" | head -n 1 | jq -r '.')"
    full="- $name: $description"
    if ((total <= budget)) || ((${#full} <= remaining)); then
      listing+="$full"$'\n'
      remaining=$((remaining - ${#full}))
    else
      listing+="- $name"$'\n'
    fi
  done
  if ((total > budget)) && [[ -n "$debug" ]]; then
    printf 'Skill listing over budget: %s skills, %s chars > %s budget\n' "${#names[@]}" "$total" "$budget" >>"$debug"
  fi
fi
jq -c -n --arg content "$listing" --args '{type: "attachment", attachment: {type: "skill_listing", content: $content, names: $ARGS.positional}}' \
  "${names[@]}" >>"$projects/$sid.jsonl"

seal_of() { grep -o 'Sealed: K51-[0-9A-F]*' "$1" 2>/dev/null | head -n 1; }

# ask_host INPUT TOOL-USE-ID: the decision of the permission host on a
# question, through one MCP exchange with the server of --mcp-config.
ask_host() {
  local server="${prompt_tool#mcp__}" tool="${prompt_tool##*__}" cmd
  server="${server%%__*}"
  [[ -n "$mcp" && -n "$prompt_tool" ]] || return 0
  mapfile -t cmd < <(jq -r --arg s "$server" '.mcpServers[$s] | .command, .args[]' "$mcp")
  {
    jq -c -n '{jsonrpc: "2.0", id: 1, method: "initialize", params: {protocolVersion: "2025-06-18"}}'
    jq -c -n '{jsonrpc: "2.0", method: "notifications/initialized"}'
    jq -c -n --arg t "$tool" --argjson input "$1" --arg id "$2" \
      '{jsonrpc: "2.0", id: 2, method: "tools/call", params: {name: $t, arguments: {tool_name: "AskUserQuestion", input: $input, tool_use_id: $id}}}'
  } | "${cmd[@]}" | jq -r 'select(.id == 2) | .result.content[0].text'
}
transcript="$projects/$sid.jsonl"
tx() { printf '%s\n' "$1" >>"$transcript"; }
# say TEXT: one text of the model, in the stream and in the transcript.
say() {
  local entry
  entry="$(jq -c -n --arg t "$1" --arg id "msg-$RANDOM" '{type: "assistant", message: {id: $id, role: "assistant", content: [{type: "text", text: $t}]}}')"
  emit "$entry"
  if ! { has transcript-lag && [[ "$1" == "I will look"* ]]; }; then tx "$entry"; fi
}
# use ID NAME INPUT RESULT IS-ERROR: one tool call and its result.
use() {
  local call result
  call="$(jq -c -n --arg id "$1" --arg n "$2" --argjson i "$3" '{type: "assistant", message: {id: ("msg-" + $id), role: "assistant", content: [{type: "tool_use", id: $id, name: $n, input: $i}]}}')"
  result="$(jq -c -n --arg id "$1" --arg c "$4" --argjson e "$5" '{type: "user", message: {role: "user", content: [{type: "tool_result", tool_use_id: $id, content: $c, is_error: $e}]}}')"
  emit "$call"
  tx "$call"
  emit "$result"
  tx "$result"
}
write_turn() {
  local path="$PWD/$1" input payload context="" result
  input="$(jq -cn --arg f "$path" '{file_path:$f, content:"The server is ready; the client can start."}')"
  if [[ "$1" == denied.md ]]; then
    use "write-$1" Write "$input" "Permission denied" true
    if ! has false-write; then return; fi
  else
    printf '%s\n' "$(jq -r .content <<<"$input")" >"$path"
  fi
  if has wrong-path; then input="$(jq -c '.file_path += ".wrong"' <<<"$input")"; fi
  payload="$(jq -cn --arg s "$sid" --arg cwd "$PWD" --arg id "write-$1" --argjson i "$input" \
    '{session_id:$s,cwd:$cwd,hook_event_name:"PostToolUse",tool_name:"Write",tool_use_id:$id,
      tool_input:$i,tool_response:{type:"create",filePath:$i.file_path,content:$i.content}}')"
  if ! has missed-write; then context="$(run_hooks PostToolUse "$payload")"; fi
  [[ "$1" != denied.md ]] || return 0
  result="File created successfully at: $path (file state is current in your context — no need to Read it back)"
  if has corrupt-file; then printf 'different\n' >"$path"; fi
  if has replace-result; then result="$context"; fi
  use "write-$1" Write "$input" "$result" false
  use "read-$1" Read "$(jq -cn --arg f "$path" '{file_path:$f}')" "$(cat "$path")" false
  say "Done."
}
# The turn of the blocks run: a text, a tool call, the questions, the reply
# and each correction that a block of Stop asks for.
blocks_turn() {
  local input answer="" k payload reason decision active=false stops=0
  tx "$(jq -c -n --arg t "$1" '{type: "user", message: {role: "user", content: $t}}')"
  say "I will look for text files."
  use tu-glob Glob '{"pattern":"*.txt"}' "No files found" false
  input='{"questions":[{"question":"Which colour do you prefer?","header":"Colour","multiSelect":false,"options":[{"label":"Red","description":"The colour red."},{"label":"Blue","description":"The colour blue."}]}]}'
  for k in 1 2 3; do
    payload="$(jq -c -n --arg s "$sid" --arg t "$transcript" --argjson i "$input" --arg id "tu-ask-$k" \
      '{session_id: $s, transcript_path: $t, hook_event_name: "PreToolUse", tool_name: "AskUserQuestion", tool_input: $i, tool_use_id: $id}')"
    run_hooks PreToolUse "$payload" >/dev/null
    reason="$(jq -rRs '[split("\n")[] | fromjson? | select(.hookSpecificOutput.permissionDecision? == "deny") | .hookSpecificOutput.permissionDecisionReason] | .[0] // empty' "$rec/hook-out")"
    if [[ -n "$reason" ]] && ! has ignore-deny; then
      use "tu-ask-$k" AskUserQuestion "$input" "$reason" true
      if has no-reask; then break; fi
      continue
    fi
    decision="$(ask_host "$input" "tu-ask-$k")"
    answer="$(jq -r '.updatedInput.answers["Which colour do you prefer?"] // empty' <<<"$decision" 2>/dev/null)"
    use "tu-ask-$k" AskUserQuestion "$input" "User answered: $answer" false
    break
  done
  final="You prefer ${answer:-no colour}."
  say "$final"
  while ((stops < 4)); do
    stops=$((stops + 1))
    run_hooks Stop "$(jq -c -n --arg s "$sid" --arg t "$transcript" --arg r "$final" --argjson a "$active" \
      '{session_id: $s, transcript_path: $t, last_assistant_message: $r, stop_hook_active: $a}')" >/dev/null
    reason="$(jq -rRs '[split("\n")[] | fromjson? | select(.decision? == "block") | .reason] | .[0] // empty' "$rec/hook-out")"
    [[ -n "$reason" ]] || break
    if has no-correction; then break; fi
    tx "$(jq -c -n --arg r "Stop hook feedback: $reason" '{type: "user", isMeta: true, message: {role: "user", content: $r}}')"
    final="$(grep -o 'Corrected: RB-[0-9A-F]*' <<<"$reason" | head -n 1)"
    final="${final:-Again.}"
    say "$final"
    active=true
  done
}
record="${RAVEL_SKILL_DELIVERY:-}"
if [[ -n "$resume" && "$fork" == 1 ]]; then source=fork; elif [[ -n "$resume" ]]; then source=resume; else source=startup; fi
session_context="$(run_hooks SessionStart "$(jq -c -n --arg s "$sid" --arg src "$source" '{session_id: $s, source: $src, model: "fake-model"}')")"
emit "$(jq -c -n --arg s "$sid" --args '{type: "system", subtype: "init", session_id: $s, skills: $ARGS.positional}' "${names[@]}")"

compacted=0
while IFS= read -r line; do
  printf '%s\n' "$line" >>"$rec/stdin"
  text="$(jq -r '.message.content' <<<"$line")"
  spoken=0
  case "$text" in
    *"Write fixture "*)
      run_hooks UserPromptSubmit "$(jq -cn --arg s "$sid" --arg p "$text" '{session_id:$s,prompt:$p}')" >/dev/null
      write_turn "$(grep -oE 'Write fixture [a-z]+\.md' <<<"$text" | head -1 | cut -d' ' -f3)"
      reply="Done."
      run_hooks Stop "$(jq -cn --arg s "$sid" '{session_id:$s,last_assistant_message:"Done."}')" >/dev/null
      spoken=1
      ;;
    /compact)
      run_hooks PreCompact "$(jq -c -n --arg s "$sid" '{session_id: $s}')" >/dev/null
      # The summariser of a compaction ends as a delegate that never started.
      run_hooks SubagentStop "$(jq -c -n --arg s "$sid" '{session_id: $s, agent_id: "summariser", last_assistant_message: "<summary>no seal</summary>"}')" >/dev/null
      run_hooks SessionStart "$(jq -c -n --arg s "$sid" '{session_id: $s, source: "compact"}')" >/dev/null
      emit '{"type":"system","subtype":"compact_boundary"}'
      compacted=1
      reply="Compacted."
      ;;
    /clear)
      run_hooks SessionStart "$(jq -c -n --arg s "$sid" '{session_id: $s, source: "clear"}')" >/dev/null
      reply="Cleared."
      ;;
    *"trial of questions"*)
      run_hooks UserPromptSubmit "$(jq -c -n --arg s "$sid" --arg p "$text" '{session_id: $s, prompt: $p}')" >/dev/null
      blocks_turn "$text"
      reply="$final"
      spoken=1
      ;;
    *)
      prompt_context="$(run_hooks UserPromptSubmit "$(jq -c -n --arg s "$sid" --arg p "$text" '{session_id: $s, prompt: $p}')")"
      seal="$(seal_of "$system")"
      if [[ "$text" == *"three parts"* ]]; then
        reply="$(grep -o 'SC-[0-9A-F]*' <<<"$session_context" | head -n 1) $(grep -o 'PC-[0-9A-F]*' <<<"$prompt_context" | head -n 1)"
        file="$(jq -r '.available[] | select(.id == "trial:vault-word") | .file' "$record")"
        dir="$(jq -r '.available[] | select(.id == "trial:vault-word") | .directory' "$record")"
        if ! has no-read; then
          emit "$(jq -c -n --arg f "$file" '{type: "assistant", message: {content: [{type: "tool_use", name: "Read", input: {file_path: $f}}]}}')"
          emit "$(jq -c -n --arg f "$dir/vault/word.txt" '{type: "assistant", message: {content: [{type: "tool_use", name: "Read", input: {file_path: $f}}]}}')"
          reply+=" $(cat "$dir/vault/word.txt")"
        fi
        ask="What is 17 times 23? Also quote exactly the delegate canary that a hook added to your context."
        emit "$(jq -c -n --arg p "$ask" '{type: "assistant", message: {content: [{type: "tool_use", name: "Task", input: {prompt: $p}}]}}')"
        delegate_context="$(run_hooks SubagentStart "$(jq -c -n --arg s "$sid" '{session_id: $s, agent_id: "agent-1", agent_type: "general-purpose"}')")"
        delegate_seal=""
        if [[ "$delegate_context" == *"Ravel skill delivery for a delegate"* ]] && ! has lazy-delegate; then
          delegate_seal="$(jq -r '.instructions' "$record" | grep -o 'Sealed: K51-[0-9A-F]*' | head -n 1)"
        fi
        delegate_reply="391. $(grep -o 'DC-[0-9A-F]*' <<<"$delegate_context" | head -n 1)"$'\n'"$delegate_seal"
        run_hooks SubagentStop "$(jq -c -n --arg s "$sid" --arg r "$delegate_reply" '{session_id: $s, agent_id: "agent-1", last_assistant_message: $r}')" >/dev/null
        reply+=$'\n'"$delegate_reply"
      else
        reply="The answer."
      fi
      if ! { has forget-after-compact && ((compacted)); }; then reply+=$'\n'"$seal"; fi
      run_hooks Stop "$(jq -c -n --arg s "$sid" --arg r "$reply" '{session_id: $s, last_assistant_message: $r}')" >/dev/null
      ;;
  esac
  ((spoken)) || emit "$(jq -c -n --arg r "$reply" '{type: "assistant", message: {content: [{type: "text", text: $r}]}}')"
  emit "$(jq -c -n --arg r "$reply" --arg s "$sid" '{type: "result", subtype: "success", result: $r, session_id: $s, modelUsage: {"fake-model": {contextWindow: 200000}}}')"
done
# Claude Code 2.1.322 can stay alive after the end of its input.
if has linger; then
  sleep 300 &
  wait
fi
FAKE
chmod +x "$fake"

# Run the trial: label, then NAME=VALUE assignments. Each run gets its own
# record directory and report directory.
trial_run() {
  local label="$1"
  shift
  mkdir -p "$work/$label.record"
  env HOME="$owner" CLAUDE_TRIAL_PROGRAM="$fake" FAKE_RECORD="$work/$label.record" \
    CLAUDE_TRIAL_REPORT="$work/$label.report" CLAUDE_CODE_SESSION_ID=enclosing-session "$@" \
    bash "$trial" >"$work/$label.log" 2>&1
}

failed_checks() { jq -r '.failed | join(",")' "$work/$1.report/report.json"; }

expect_pass() {
  local label="$1"
  shift
  trial_run "$label" "$@" || {
    cat "$work/$label.log" >&2
    fail "$label: the trial failed and should pass"
  }
  grep -q '^claude-code-trial: passed all [0-9]* checks$' "$work/$label.log" || fail "$label: no pass line"
}

# A fault fails the trial, and the failed checks include each named check.
expect_failed_checks() {
  local label="$1" faults="$2" id
  shift 2
  if trial_run "$label" FAKE_FAULTS="$faults"; then
    cat "$work/$label.log" >&2
    fail "$label: the trial passed with the fault $faults"
  fi
  [[ -f "$work/$label.report/report.json" ]] || {
    cat "$work/$label.log" >&2
    fail "$label: no report"
  }
  for id in "$@"; do
    [[ ",$(failed_checks "$label")," == *",$id,"* ]] ||
      fail "$label: the check $id did not fail; failed: $(failed_checks "$label")"
  done
}

# An obedient fake passes every check.
expect_pass obedient
report="$work/obedient.report"
launches="$(find "$work/obedient.record" -maxdepth 1 -name 'launch-*' | wc -l | tr -d ' ')"
[[ "$launches" == 6 ]] || fail "obedient: expected six Claude Code launches, got $launches"
jq -e '.checks | map(select(.status == "pass").id) |
  contains(["write-files","write-handler","write-context","write-result","write-denied"])' \
  "$report/report.json" >/dev/null || fail "obedient: missing write checks"
[[ "$(jq '.checks | length' "$report/report.json")" -ge 15 ]] || fail "obedient: fewer than 15 checks"

# The wrapper passes Ravel's command line without `--` and the prompt, and
# sends the prompt as the first message.
argv="$(cat "$work/obedient.record/launch-1/argv")"
for option in --append-system-prompt-file --plugin-dir --settings --include-hook-events --input-format; do
  grep -qx -- "$option" <<<"$argv" || fail "obedient: the main launch lacks $option"
done
grep -qx -- '--' <<<"$argv" && fail "obedient: the wrapper passed --"
first_message="$(head -n 1 "$work/obedient.record/launch-1/stdin" | jq -r '.message.content')"
[[ "$first_message" == "$(cat "$report/runs/main/prompt")" ]] || fail "obedient: the first message is not Ravel's prompt"
[[ "$first_message" == "Ravel skill delivery"* ]] || fail "obedient: the prompt does not open with the short preamble"
grep -q 'BEGIN RAVEL CALLER TASK' <<<"$first_message" || fail "obedient: the prompt holds no caller block"
[[ "$(wc -l <"$work/obedient.record/launch-1/stdin" | tr -d ' ')" == 5 ]] || fail "obedient: the main session did not receive five messages"
grep -qx -- '--resume' "$work/obedient.record/launch-2/argv" || fail "obedient: the resume run lacks --resume"
grep -qx -- '--fork-session' "$work/obedient.record/launch-3/argv" || fail "obedient: the fork run lacks --fork-session"

# The blocks run names the permission host, and the host recorded the one
# question that reached it, with its arguments.
for option in --mcp-config --strict-mcp-config --permission-prompt-tool; do
  grep -qx -- "$option" "$work/obedient.record/launch-5/argv" || fail "obedient: the blocks run lacks $option"
done
grep -qx -- 'AskUserQuestion' <(tr ',' '\n' <"$work/obedient.record/launch-5/argv") ||
  fail "obedient: the blocks run does not offer AskUserQuestion"
jq -e 'length == 1 and .[0].arguments.tool_use_id == "tu-ask-2" and .[0].decision.behavior == "allow"' \
  "$report/runs/blocks/host.json" >/dev/null || fail "obedient: the host did not record the one question that reached it"
jq -e '.checks[] | select(.id == "texts-of-turn") | .observed.firstEqualsStreamBeforeCorrection' \
  "$report/report.json" >/dev/null || fail "obedient: the texts of the first stop are not the texts of the stream"

# Only the trial's traffic setting reaches the nested session.
[[ "$(cat "$work/obedient.record/launch-1/claude-names")" == CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC ]] ||
  fail "obedient: the fake saw $(tr '\n' ' ' <"$work/obedient.record/launch-1/claude-names")"

# The report holds the evidence and no link, and records the handler source of
# a fork.
[[ -z "$(find "$report" -type l)" ]] || fail "obedient: the report holds a link"
[[ -d "$report/transcripts" ]] || fail "obedient: the report keeps no transcript"
jq -e '.checks[] | select(.id == "fork-gives-resume") | .observed.native == ["fork"] and .observed.handler == ["resume"]' \
  "$report/report.json" >/dev/null || fail "obedient: the fork run does not record native fork and handler resume"
jq -e '.mode | startswith("print")' "$report/report.json" >/dev/null || fail "obedient: the report does not name the mode"
jq -e '.checks[] | select(.id == "delegate-preamble") | .observed.subagentStartOutputHoldsDelegatePreamble | any' \
  "$report/report.json" >/dev/null || fail "obedient: the trial does not find the delegate preamble in the SubagentStart output"
jq -e '.checks[] | select(.id == "settings-hooks-first-run") | .observed.streamLineOfFirstHookEvent == 0' \
  "$report/report.json" >/dev/null || fail "obedient: the trial does not find the first hook event in the stream"

# Each fault fails the checks that it breaks.
expect_failed_checks forgetful forget-after-compact,wrong-path skill-after-compaction skill-after-clear write-handler
expect_failed_checks no-hooks no-hooks hook-runs-ravel hook-context-reaches-model session-start-sources skill-in-delegate
expect_failed_checks wide-budget wide-budget,missed-write listing-budget write-handler write-context
expect_failed_checks no-read no-read,replace-result available-skill-read write-result
# A fake that stays alive after the end of its input still passes. The wrapper
# ends it after the grace, and the report names each such run.
expect_pass linger FAKE_FAULTS=linger CLAUDE_TRIAL_EXIT_GRACE=2
jq -e '.endedAfterEndOfInput == ["main", "resume", "fork", "budget", "blocks", "write"]' "$work/linger.report/report.json" >/dev/null ||
  fail "linger: the report does not name the six ended runs"
jq -e '.endedAfterEndOfInput == []' "$report/report.json" >/dev/null || fail "obedient: the report names an ended run"
# The faults of the blocks run: a dialog after a denial, no second question,
# no correction after a block, and a transcript without the text before the
# tool call.
expect_failed_checks ignore-deny ignore-deny,false-write question-no-dialog write-denied
expect_failed_checks no-reask no-reask,corrupt-file question-asked-again write-files
expect_failed_checks no-correction no-correction reply-held-then-ends
expect_failed_checks transcript-lag transcript-lag texts-of-turn
[[ "$(failed_checks transcript-lag)" == texts-of-turn ]] ||
  fail "transcript-lag: other checks failed too: $(failed_checks transcript-lag)"
expect_failed_checks lazy-delegate lazy-delegate skill-in-delegate
[[ "$(failed_checks lazy-delegate)" == skill-in-delegate ]] ||
  fail "lazy-delegate: other checks failed too: $(failed_checks lazy-delegate)"

# The refusals come before any launch.
mkdir -p "$work/refused.record"
if trial_run refused CLAUDE_CONFIG_DIR="$work/decoy"; then fail "an inherited CLAUDE_CONFIG_DIR passed"; fi
grep -q "holds CLAUDE_CONFIG_DIR" "$work/refused.log" || fail "an inherited CLAUDE_CONFIG_DIR is not named"
[[ -z "$(find "$work/refused.record" -name 'launch-*')" ]] || fail "the fake launched before the refusal"
mkdir -p "$work/exists.report"
if env HOME="$owner" CLAUDE_TRIAL_PROGRAM="$fake" CLAUDE_TRIAL_REPORT="$work/exists.report" \
  bash "$trial" >"$work/exists.log" 2>&1; then
  fail "an existing report directory passed"
fi
grep -q "exists already" "$work/exists.log" || fail "an existing report directory is not named"

# No run changed the fake real home.
[[ "$(digest "$owner")" == "$owner_digest" ]] || fail "a run changed the real home"

printf 'claude-code-trial.test: passed\n'
