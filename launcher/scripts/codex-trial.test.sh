#!/usr/bin/env bash
# Test scripts/codex-trial.sh against a fake Codex, so that no test makes a
# real call. The real trial is the opt-in task harness:trial:codex.
#
# The fake speaks the app-server protocol that scripts/codex-trial-client.py
# speaks. It runs each declared hook, of the sandbox's config.toml and of the
# -c options, through `$SHELL -lc` with the native payload on standard input,
# as Codex runs a hook. So the real `ravel skills hook` builds each hook
# object. The fake answers from what the hooks, the developer message and the
# delivery record give it. In the blocks run it offers request_user_input only
# in Plan mode, and it follows each denial of a question and each block of
# Stop, as Codex does. It sends each question that it asks to the client, and
# it writes the rollout that Ravel reads for `texts`. Each fault in
# FAKE_FAULTS makes it misbehave in one way, and the check that the fault
# breaks must fail, so no check reads clean for every input.
#
# Every run uses a fake real home, so no test links the owner's sign-in store.
set -euo pipefail
IFS=$'\n\t'

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
trial="$root/scripts/codex-trial.sh"
work="$(mktemp -d "${TMPDIR:-/tmp}/codex-trial-test.XXXXXX")"
# The reports keep copies of read-only delivery directories.
trap 'chmod -R u+w "$work" 2>/dev/null; rm -rf "$work"' EXIT

(cd "$root" && cargo build --locked --quiet -p ravel)
export CODEX_TRIAL_RAVEL="$root/target/debug/ravel"
python_bin="$(command -v python3)"

# The caller's own values must not decide these tests.
unset CODEX_HOME CODEX_TRIAL_REPORT CODEX_TRIAL_MODEL CODEX_TRIAL_EFFORT CODEX_TRIAL_SHELL CODEX_TRIAL_ONLY CODEX_TRIAL_TRACE
"$python_bin" -IB "$root/scripts/codex_write_test.py"
"$python_bin" -IB "$root/scripts/codex_pending_test.py"
"$python_bin" -IB "$root/scripts/codex_turns_test.py"
"$python_bin" -IB "$root/scripts/codex_children_test.py"
"$python_bin" -IB "$root/scripts/codex_acp_test.py"
"$python_bin" -IB "$root/scripts/codex_continuations_test.py"
"$python_bin" -IB "$root/scripts/codex_delegates_test.py"
"$python_bin" -IB "$root/scripts/codex_decision_test.py"
for mode in children turns turns-compact write pending-control pending continuations delegates decision-read decision-write; do
  if CODEX_TRIAL_ONLY="$mode" CODEX_TRIAL_PROGRAM=/usr/bin/false bash "$trial" >"$work/guard" 2>&1 ||
    ! grep -q "requires approval for CODEX_TRIAL_TRACE=1" "$work/guard"; then
    echo "$mode did not require private trace approval before accessing Codex" >&2
    exit 1
  fi
done

fail() {
  printf 'codex-trial.test: %s\n' "$*" >&2
  exit 1
}

# The fake real home: the sign-in store, beside configuration that a sandbox
# must never expose.
owner="$work/owner"
mkdir -p "$owner/.codex/skills/real" "$owner/.agents/skills/real"
printf '{"tokens":{}}\n' >"$owner/.codex/auth.json"
printf 'model = "real"\n' >"$owner/.codex/config.toml"
printf -- '---\nname: real\n---\n' >"$owner/.codex/skills/real/SKILL.md"
printf -- '---\nname: real\n---\n' >"$owner/.agents/skills/real/SKILL.md"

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

# A login shell whose profile writes to standard output.
loud_shell="$work/loud-sh"
cat >"$loud_shell" <<'EOF'
#!/bin/sh
if [ "$1" = -lc ]; then
  echo "Welcome to the loud profile"
  shift
  exec /bin/sh -c "$1"
fi
exec /bin/sh "$@"
EOF
chmod +x "$loud_shell"

# The fake Codex.
fake="$work/codex"
cat >"$fake" <<FAKE
#!$python_bin -I
FAKE
cat >>"$fake" <<'FAKE'
import hashlib, json, os, re, subprocess, sys, time, tomllib, uuid

faults = set(filter(None, os.environ.get("FAKE_FAULTS", "").split(",")))
args = sys.argv[1:]
if args[:1] == ["--version"]:
    print("codex-cli 0.172.0" if "setup-failure" in faults else "codex-cli 9.9.9")
    sys.exit(0)
if args[:2] == ["login", "status"]:
    sys.exit(0)
if args[:1] != ["app-server"]:
    sys.stderr.write(f"fake: unexpected arguments {args}\n")
    sys.exit(9)

# One record directory for each launch.
n = 1
while True:
    rec = os.path.join(os.environ["FAKE_RECORD"], f"launch-{n}")
    try:
        os.mkdir(rec)
        break
    except FileExistsError:
        n += 1
with open(os.path.join(rec, "process"), "w") as out:
    print(os.getpid(), os.getcwd(), os.environ["HOME"], sep="\n", file=out)
if "setup-failure" in faults:
    sys.exit(9)
with open(os.path.join(rec, "argv"), "w") as out:
    out.write("\n".join(args) + "\n")
with open(os.path.join(rec, "env"), "w") as out:
    out.write("\n".join(f"{k}={os.environ.get(k, '')}" for k in ("HOME", "CODEX_HOME", "SHELL")) + "\n")

# The session-flag layer of the -c options.
flags = {}
i = 1
while i < len(args):
    if args[i] == "-c":
        key, _, value = args[i + 1].partition("=")
        try:
            flags[key] = tomllib.loads(f"v = {value}")["v"]
        except tomllib.TOMLDecodeError:
            flags[key] = value
        i += 2
    else:
        sys.stderr.write(f"fake: app-server takes no option {args[i]}\n")
        sys.exit(9)
codex_home = os.environ["CODEX_HOME"]
config_path = os.path.join(codex_home, "config.toml")
try:
    with open(config_path, "rb") as handle:
        user = tomllib.load(handle)
except FileNotFoundError:
    user = {}
LABELS = {"SessionStart": "session_start", "UserPromptSubmit": "user_prompt_submit",
          "PreToolUse": "pre_tool_use", "SubagentStart": "subagent_start", "SubagentStop": "subagent_stop",
          "Stop": "stop"}
user_state = user.get("hooks", {}).get("state", {})
flag_state = flags.get("hooks.state", {})

def fake_hash(event, command):
    return "sha256:" + hashlib.sha256(f"{event}\0{command}".encode()).hexdigest()

# Each declared hook: its event, command, source, key, hash and trust.
hooks = []
for event in LABELS:
    for group in user.get("hooks", {}).get(event, []):
        for handler in group.get("hooks", []):
            key = f"{config_path}:{LABELS[event]}:0:0"
            current = fake_hash(event, handler["command"])
            trusted = user_state.get(key, {}).get("trusted_hash") == current
            hooks.append({"event": event, "command": handler["command"], "source": "user", "key": key,
                          "currentHash": current, "trusted": trusted})
    for group in flags.get(f"hooks.{event}", []):
        for handler in group.get("hooks", []):
            key = f"/<session-flags>/config.toml:{LABELS[event]}:0:0"
            # The fake cannot compute the hash of Codex, so it takes the hash
            # of Ravel's trust record as its own, unless the fault moves it.
            given = flag_state.get(key, {}).get("trusted_hash")
            current = "sha256:drift" if "untrusted" in faults else given
            hooks.append({"event": event, "command": handler["command"], "source": "sessionFlags", "key": key,
                          "currentHash": current, "trusted": current is not None and current == given})

developer = flags.get("developer_instructions", "")
model = flags.get("model", "fake-model")
record_path = os.environ.get("RAVEL_SKILL_DELIVERY", "")

def send(message):
    sys.stdout.write(json.dumps(message) + "\n")
    sys.stdout.flush()

def notify(method, params):
    send({"jsonrpc": "2.0", "method": method, "params": params})

# The reason of the last denial of PreToolUse and of the last block of Stop.
outcome = {"deny": None, "block": None}

def run_hooks(event, payload, thread_id, turn_id):
    """Run each trusted hook of the event, and return the joined context."""
    contexts = []
    outcome.update(deny=None, block=None)
    payload = dict(payload, hook_event_name=event, cwd=os.getcwd())
    for hook in hooks:
        if hook["event"] != event or not hook["trusted"]:
            continue
        done = subprocess.run([os.environ.get("SHELL", "/bin/sh"), "-lc", hook["command"]],
                              input=json.dumps(payload).encode(), capture_output=True)
        entries = []
        status = "completed"
        text = done.stdout.decode()
        if text.strip():
            try:
                output = json.loads(text)
                specific = output.get("hookSpecificOutput") or {}
                if specific.get("permissionDecision") == "deny":
                    outcome["deny"] = specific.get("permissionDecisionReason")
                    entries.append({"kind": "feedback", "text": outcome["deny"]})
                    status = "blocked"
                elif output.get("decision") == "block":
                    outcome["block"] = output.get("reason")
                    entries.append({"kind": "feedback", "text": outcome["block"]})
                    status = "blocked"
                else:
                    context = specific["additionalContext"]
                    contexts.append(context)
                    entries.append({"kind": "context", "text": context})
            except (ValueError, KeyError, TypeError, AttributeError):
                entries.append({"kind": "error", "text": "invalid hook output"})
        notify("hook/completed", {"threadId": thread_id, "turnId": turn_id,
                                  "run": {"eventName": event[0].lower() + event[1:], "source": hook["source"],
                                          "entries": entries, "status": status}})
    return "\n\n".join(contexts)

def seal_in(text):
    found = re.search(r"Sealed: K52-[0-9A-F]+", text)
    return found.group(0) if found else ""

def record_text():
    try:
        with open(record_path) as handle:
            return handle.read()
    except OSError:
        return ""

threads = {}
compacted = False

def thread(thread_id, source):
    threads[thread_id] = {"pending": [source], "session": ""}
    return {"thread": {"id": thread_id}, "model": model, "reasoningEffort": flags.get("model_reasoning_effort"),
            "cwd": os.getcwd()}

def record_inputs(thread_id: str, turn_id: str, contexts: list[str], reply: str,
                  *, parent_turn: str = "", late: bool = False) -> None:
    """Keep model input independent of hook notifications and answer text."""
    os.makedirs(os.path.join(codex_home, "sessions"), exist_ok=True)
    path = os.path.join(codex_home, "sessions", f"rollout-{thread_id}.jsonl")
    with open(path, "a") as out:
        def record(role: str, kind: str, text: str, turn: str = turn_id) -> None:
            payload = {"type": "message", "role": role, "content": [{"type": kind, "text": text}],
                       "internal_chat_message_metadata_passthrough": {"turn_id": turn}}
            print(json.dumps({"type": "response_item", "payload": payload}), file=out)

        print(json.dumps({"type": "session_meta", "payload": {"id": thread_id}}), file=out)
        print(json.dumps({"type": "response_item", "payload": {
            "type": "additional_tools", "role": "developer"}}), file=out)
        if parent_turn:
            record("assistant", "output_text", "Starting a delegate.", parent_turn)
        if late:
            record("assistant", "output_text", "Working.")
        for context in contexts:
            record("developer", "input_text", context)
        record("assistant", "output_text", reply)

def delegate(parent, agent_type, turn_id):
    global compacted
    agent_id = str(uuid.uuid4())
    child_turn = str(uuid.uuid4())
    context = run_hooks("SubagentStart", {"session_id": parent, "agent_id": agent_id, "agent_type": agent_type,
                                          "turn_id": child_turn, "source": "startup", "model": model},
                        agent_id, child_turn)
    # A delegate without a role keeps the developer message. A role replaces it.
    sees = developer if agent_type == "default" else "You are the auditor."
    seal = seal_in(sees)
    if "Ravel skill delivery for a delegate" in context and not (agent_type == "auditor" and "lazy-role-delegate" in faults):
        seal = seal or seal_in(record_text())
    canary = re.search(r"DC-[0-9A-F]+", context)
    if "withhold" in faults:
        canary = None
    reply = "391. " + (canary.group(0) if canary else "") + ("\n" + seal if seal else "")
    if agent_type == "auditor" and "no-preamble" in faults:
        context = context.split("\n\n")[-1]
    if agent_type == "auditor" and "no-delegate-marker" in faults:
        context = re.sub(r"DC-[0-9A-F]+", "", context)
    record_inputs(agent_id, child_turn, [sees, context], reply, parent_turn=turn_id)
    run_hooks("SubagentStop", {"session_id": parent, "agent_id": agent_id, "agent_type": agent_type,
                               "turn_id": child_turn, "last_assistant_message": reply}, agent_id, child_turn)
    return reply

def read_reply(request_id):
    """The client's answer to a request of the server."""
    while True:
        line = sys.stdin.readline()
        if not line:
            return {}
        message = json.loads(line)
        if message.get("id") == request_id and "method" not in message:
            return message.get("result") or {}

def blocks_turn(thread_id, text, turn_id, mode):
    """The turn of the blocks run: a text, a command, the questions, the reply
    and each correction that a block of Stop asks for. It writes the rollout
    items that Ravel reads for texts, each with its turn."""
    os.makedirs(os.path.join(codex_home, "sessions"), exist_ok=True)
    rollout = os.path.join(codex_home, "sessions", f"rollout-{thread_id}.jsonl")
    def rec(payload):
        payload = dict(payload, internal_chat_message_metadata_passthrough={"turn_id": turn_id})
        with open(rollout, "a") as out:
            out.write(json.dumps({"timestamp": "t", "type": "response_item", "payload": payload}) + "\n")
    def message(role, kind, body):
        rec({"type": "message", "role": role, "content": [{"type": kind, "text": body}], "phase": "commentary"})
    def say(body):
        if not ("rollout-lag" in faults and body.startswith("I will look")):
            message("assistant", "output_text", body)
        notify("item/completed", {"threadId": thread_id, "turnId": turn_id,
                                  "item": {"type": "agentMessage", "id": str(uuid.uuid4()), "text": body}})
    message("user", "input_text", text)
    say("I will look for text files.")
    rec({"type": "function_call", "name": "exec_command", "arguments": "{}", "call_id": "call-ls"})
    notify("item/completed", {"threadId": thread_id, "turnId": turn_id, "item": {
        "type": "commandExecution", "id": "call-ls", "command": "/bin/zsh -lc 'ls *.txt'"}})
    rec({"type": "function_call_output", "call_id": "call-ls", "output": "no matches"})
    answer = ""
    question = {"id": "colour", "header": "Colour", "question": "Which colour do you prefer?",
                "options": [{"label": "Red", "description": "The colour red."},
                            {"label": "Blue", "description": "The colour blue."}]}
    # Codex offers request_user_input in Plan mode only. Elsewhere the model
    # asks in a text.
    if mode != "plan":
        say("Which colour do you prefer, Red or Blue?")
    for k in range(1, 4) if mode == "plan" else ():
        call_id = f"call-ask-{k}"
        rec({"type": "function_call", "name": "request_user_input", "call_id": call_id,
             "arguments": json.dumps({"questions": [question]})})
        run_hooks("PreToolUse", {"session_id": thread_id, "turn_id": turn_id, "transcript_path": rollout,
                                 "tool_name": "request_user_input", "tool_input": {"questions": [question]},
                                 "tool_use_id": call_id}, thread_id, turn_id)
        if outcome["deny"] and "ignore-deny" not in faults:
            rec({"type": "function_call_output", "call_id": call_id,
                 "output": f"Tool call blocked by PreToolUse hook: {outcome['deny']}. Tool: request_user_input"})
            if "no-reask" in faults:
                break
            continue
        request_id = 9000 + k
        send({"jsonrpc": "2.0", "id": request_id, "method": "item/tool/requestUserInput", "params": {
            "threadId": thread_id, "turnId": turn_id, "itemId": call_id, "isBlocking": True,
            "questions": [question]}})
        result = read_reply(request_id)
        answer = ((result.get("answers") or {}).get("colour") or {}).get("answers", [""])[0]
        rec({"type": "function_call_output", "call_id": call_id, "output": json.dumps(result)})
        break
    final = f"You prefer {answer or 'no colour'}."
    say(final)
    active = False
    for stop in range(4):
        run_hooks("Stop", {"session_id": thread_id, "turn_id": turn_id, "transcript_path": rollout,
                           "last_assistant_message": final, "stop_hook_active": active}, thread_id, turn_id)
        reason = outcome["block"]
        if not reason or "no-correction" in faults:
            break
        message("user", "input_text", f'<hook_prompt hook_run_id="h{stop}">{reason}</hook_prompt>')
        notify("item/completed", {"threadId": thread_id, "turnId": turn_id, "item": {
            "type": "hookPrompt", "id": str(uuid.uuid4()), "fragments": [{"text": reason}]}})
        found = re.search(r"Corrected: RB-[0-9A-F]+", reason)
        final = found.group(0) if found else "Again."
        say(final)
        active = True
    notify("turn/completed", {"threadId": thread_id, "turn": {"id": turn_id, "status": "completed"}})

def turn(thread_id, text, turn_id, mode=None):
    state = threads.setdefault(thread_id, {"pending": [], "session": ""})
    notify("turn/started", {"threadId": thread_id, "turn": {"id": turn_id}})
    while state["pending"]:
        source = state["pending"].pop(0)
        state["session"] += run_hooks("SessionStart", {"session_id": thread_id, "source": source, "model": model},
                                      thread_id, turn_id)
    prompt_context = run_hooks("UserPromptSubmit", {"session_id": thread_id, "prompt": text}, thread_id, turn_id)
    if "trial of questions" in text:
        blocks_turn(thread_id, text, turn_id, mode)
        return
    if "three parts" in text:
        canaries = re.findall(r"SC-[0-9A-F]+", state["session"])[:1] + re.findall(r"PC-[0-9A-F]+", prompt_context)[:1]
        reply = "Private hook values." if "withhold" in faults else " ".join(canaries)
        if "no-read" not in faults:
            record = json.loads(record_text() or "{}")
            for skill in record.get("available", []):
                if skill.get("id") == "trial:vault-word":
                    word_file = os.path.join(skill["directory"], "vault", "word.txt")
                    for path in (skill["file"], word_file):
                        notify("item/completed", {"threadId": thread_id, "turnId": turn_id, "item": {
                            "type": "commandExecution", "id": str(uuid.uuid4()), "command": f"/bin/zsh -lc 'cat {path}'"}})
                    with open(word_file) as handle:
                        reply += " " + handle.read().strip()
        reply += "\nFirst:\n" + delegate(thread_id, "default", turn_id)
        reply += "\nSecond:\n" + delegate(thread_id, "auditor", turn_id)
        inputs = [developer, state["session"], prompt_context]
        if "no-prompt-marker" in faults:
            inputs.pop()
        record_inputs(thread_id, turn_id, inputs, reply, late="late-context" in faults)
    else:
        reply = "The answer."
    if not ("forget-after-compact" in faults and compacted):
        seal = seal_in(developer)
        if seal:
            reply += "\n" + seal
    run_hooks("Stop", {"session_id": thread_id, "last_assistant_message": reply}, thread_id, turn_id)
    notify("item/completed", {"threadId": thread_id, "turnId": turn_id,
                              "item": {"type": "agentMessage", "id": str(uuid.uuid4()), "text": reply}})
    notify("turn/completed", {"threadId": thread_id, "turn": {"id": turn_id, "status": "completed"}})

# The loop reads one line at a time, so that a turn can read the client's
# answer to a question in between.
experimental = False
while True:
    line = sys.stdin.readline()
    if not line:
        break
    message = json.loads(line)
    method, params, request_id = message.get("method"), message.get("params") or {}, message.get("id")
    if request_id is None or method is None:
        continue
    result = None
    if method == "initialize":
        experimental = bool((params.get("capabilities") or {}).get("experimentalApi"))
        result = {"userAgent": "fake"}
    elif method == "hooks/list":
        result = {"data": [{"cwd": os.getcwd(), "errors": [], "warnings": [], "hooks": [
            {"key": h["key"], "eventName": h["event"][0].lower() + h["event"][1:], "source": h["source"],
             "trustStatus": "trusted" if h["trusted"] else "untrusted", "enabled": True,
             "currentHash": h["currentHash"]} for h in hooks]}]}
    elif method == "model/list":
        result = {"data": [{"id": "fake-model", "model": "fake-model", "isDefault": True}]}
    elif method == "thread/start":
        result = thread(str(uuid.uuid4()), params.get("sessionStartSource") or "startup")
    elif method == "thread/resume":
        result = thread(params["threadId"], "resume")
    elif method == "thread/fork":
        result = thread(str(uuid.uuid4()), "fork")
    elif method == "turn/start":
        mode = params.get("collaborationMode")
        # The app-server refuses an experimental field without the capability.
        if mode is not None and not experimental:
            send({"jsonrpc": "2.0", "id": request_id, "error": {
                "code": -32600, "message": "turn/start.collaborationMode requires experimentalApi capability"}})
            continue
        if mode is not None and not (mode.get("settings") or {}).get("model"):
            send({"jsonrpc": "2.0", "id": request_id, "error": {"code": -32602, "message": "missing settings.model"}})
            continue
        turn_id = str(uuid.uuid4())
        send({"jsonrpc": "2.0", "id": request_id, "result": {"turn": {"id": turn_id, "status": "inProgress"}}})
        turn(params["threadId"], params["input"][0]["text"], turn_id, (mode or {}).get("mode"))
        continue
    elif method == "thread/compact/start":
        send({"jsonrpc": "2.0", "id": request_id, "result": {}})
        turn_id = str(uuid.uuid4())
        thread_id = params["threadId"]
        notify("turn/started", {"threadId": thread_id, "turn": {"id": turn_id}})
        notify("item/completed", {"threadId": thread_id, "turnId": turn_id,
                                  "item": {"type": "contextCompaction", "id": str(uuid.uuid4())}})
        notify("turn/completed", {"threadId": thread_id, "turn": {"id": turn_id, "status": "completed"}})
        threads.setdefault(thread_id, {"pending": [], "session": ""})["pending"].append("compact")
        compacted = True
        continue
    else:
        send({"jsonrpc": "2.0", "id": request_id, "error": {"code": -32601, "message": f"fake: no {method}"}})
        continue
    send({"jsonrpc": "2.0", "id": request_id, "result": result})

# Codex can stay alive after the end of its input.
if "linger" in faults:
    time.sleep(300)
FAKE
chmod +x "$fake"

# Run the trial: label, then NAME=VALUE assignments. Each run gets its own
# record directory and report directory.
trial_run() {
  local label="$1"
  shift
  mkdir -p "$work/$label.record"
  env HOME="$owner" CODEX_TRIAL_PROGRAM="$fake" FAKE_RECORD="$work/$label.record" \
    CODEX_TRIAL_REPORT="$work/$label.report" "$@" \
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
  grep -q '^codex-trial: passed all [0-9]* checks$' "$work/$label.log" || fail "$label: no pass line"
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
# Two setup launches outside Ravel, then main, resume, fork and blocks.
launches="$(find "$work/obedient.record" -maxdepth 1 -name 'launch-*' | wc -l | tr -d ' ')"
[[ "$launches" == 6 ]] || fail "obedient: $launches launches of Codex, not 6"
[[ "$(jq '.checks | length' "$report/report.json")" -ge 18 ]] || fail "obedient: fewer than 18 checks"

# The wrapper passes each -c option of Ravel's command line, turns --model
# into -c model, and sends Ravel's prompt as the text of the first turn.
argv="$(cat "$work/obedient.record/launch-3/argv")"
[[ "$(head -n 1 <<<"$argv")" == app-server ]] || fail "obedient: the main launch is not app-server"
grep -qx 'model="fake-model"' <<<"$argv" || fail "obedient: the wrapper did not turn --model into -c model"
grep -q '^developer_instructions=' <<<"$argv" || fail "obedient: the main launch lacks the developer message"
grep -q '^hooks\.state=' <<<"$argv" || fail "obedient: the main launch lacks the trust record"
grep -qx 'approval_policy="never"' <<<"$argv" || fail "obedient: the main launch lacks the route's approval policy"
grep -qx -- '--' <<<"$argv" && fail "obedient: the wrapper passed --"
grep -qx -- '--model' <<<"$argv" && fail "obedient: the wrapper passed --model"
first_text="$(jq -s -r '[.[] | select(.method == "turn/start")][0].params.input[0].text' "$report/runs/main/sent.jsonl")"
[[ "$first_text" == "$(cat "$report/runs/main/prompt")" ]] || fail "obedient: the first turn is not Ravel's prompt"
[[ "$first_text" == "Ravel skill delivery"* ]] || fail "obedient: the prompt does not open with the short preamble"
grep -q 'BEGIN RAVEL CALLER TASK' <<<"$first_text" || fail "obedient: the prompt holds no caller block"
jq -e 'select(.method == "thread/start") | .params.sessionStartSource' "$report/runs/main/sent.jsonl" | grep -qx '"clear"' ||
  fail "obedient: the main run never started a thread with the source clear"
jq -e 'select(.method == "thread/resume")' "$report/runs/resume/sent.jsonl" >/dev/null || fail "obedient: the resume run sent no thread/resume"
jq -e 'select(.method == "thread/fork")' "$report/runs/fork/sent.jsonl" >/dev/null || fail "obedient: the fork run sent no thread/fork"

# The blocks run opts in to the experimental API, runs its turn in Plan mode
# with the model of the thread, and answers the one question that reached it.
# The other runs keep the stable protocol.
blocks_sent="$report/runs/blocks/sent.jsonl"
jq -s -e '[.[] | select(.method == "initialize")][0].params.capabilities.experimentalApi == true' "$blocks_sent" >/dev/null ||
  fail "obedient: the blocks run did not opt in to the experimental API"
jq -s -e '[.[] | select(.method == "initialize")][0].params.capabilities == {}' "$report/runs/main/sent.jsonl" >/dev/null ||
  fail "obedient: the main run opted in to the experimental API"
jq -s -e '[.[] | select(.method == "turn/start")][0].params.collaborationMode
  | .mode == "plan" and .settings.model == "fake-model" and .settings.developer_instructions == null' "$blocks_sent" >/dev/null ||
  fail "obedient: the blocks turn did not run in Plan mode with the model of the thread"
jq -s -e '[.[] | select(.method == "turn/start")][0].params | has("collaborationMode") | not' "$report/runs/main/sent.jsonl" >/dev/null ||
  fail "obedient: the main run selected a collaboration mode"
jq -s -e '[.[] | select(has("method") | not) | .result.answers? // empty] == [{"colour": {"answers": ["Blue"]}}]' \
  "$blocks_sent" >/dev/null || fail "obedient: the client did not answer the one question with Blue"
jq -e '.checks[] | select(.id == "question-no-dialog") | .observed.deniedPrefix and (.observed.dialogs | length == 1)
  and .observed.dialogs[0].itemId == "call-ask-2"' "$report/report.json" >/dev/null ||
  fail "obedient: the question check does not record the denied prefix and the one dialog"
jq -e '.checks[] | select(.id == "texts-of-turn") | .observed.firstEqualsStreamBeforeCorrection' \
  "$report/report.json" >/dev/null || fail "obedient: the texts of the first stop are not the texts of the stream"
[[ -s "$report/runs/blocks/rollout.jsonl" ]] || fail "obedient: the blocks run kept no rollout"

# The sandbox: its own CODEX_HOME and HOME, and the shell of the hook commands.
grep -qx "SHELL=/bin/sh" "$work/obedient.record/launch-3/env" || fail "obedient: Codex did not run with SHELL=/bin/sh"
grep -q "^CODEX_HOME=$owner" "$work/obedient.record/launch-3/env" && fail "obedient: Codex ran with the real CODEX_HOME"
jq -e '.shell == "/bin/sh"' "$report/report.json" >/dev/null || fail "obedient: the report does not name the shell"

# The report holds the evidence and no link, and records the handler source of
# a fork and the trust of each hook.
[[ -z "$(find "$report" -type l)" ]] || fail "obedient: the report holds a link"
jq -e '.checks[] | select(.id == "fork-gives-resume") | .observed.native == ["fork"] and .observed.handler == ["resume"]' \
  "$report/report.json" >/dev/null || fail "obedient: the fork run does not record native fork and handler resume"
jq -e '.checks[] | select(.id == "hook-trust") | .observed.ravelEntries == 5' \
  "$report/report.json" >/dev/null || fail "obedient: the trust check does not see five entries of Ravel"
jq -e '.mode | startswith("codex app-server")' "$report/report.json" >/dev/null || fail "obedient: the report does not name the mode"
jq -e '.checks[] | select(.id == "delegate-preamble") | .observed.subagentStartNotificationsHoldDelegatePreamble | any' \
  "$report/report.json" >/dev/null || fail "obedient: the trial does not find the delegate preamble in the SubagentStart output"

# A refusal to quote leaves delivery intact. Conversely a quotation and
# a hook notification cannot rescue missing or late developer input.
expect_pass withheld FAKE_FAULTS=withhold
for label in obedient withheld; do
  quoted=true
  if [[ "$label" == withheld ]]; then quoted=false; fi
  jq -e --argjson quoted "$quoted" '
    (.checks | INDEX(.id)) as $checks
    | $checks["hook-context-reaches-model"].observed as $parent
    | $checks["delegate-preamble"].observed as $child
    | $parent.recorded.sessionCanary and $parent.recorded.promptCanary
      and $parent.quoted == {sessionCanary: $quoted, promptCanary: $quoted}
      and $child.delegates[0].recorded.delegatePreamble
      and $child.quotesCanary == $quoted' "$work/$label.report/report.json" >/dev/null ||
    fail "$label: recorded context and quotations were not reported independently"
done
expect_failed_checks missing-input no-prompt-marker,no-delegate-marker hook-context-reaches-model delegate-preamble
expect_failed_checks late-input late-context,no-preamble hook-context-reaches-model delegate-preamble
for label in missing-input late-input; do
  [[ "$(failed_checks "$label")" == hook-context-reaches-model,delegate-preamble ]] ||
    fail "$label: other checks failed too: $(failed_checks "$label")"
  jq -e '(.checks | INDEX(.id)) as $checks
    | ($checks["hook-context-reaches-model"].observed.quoted | .sessionCanary and .promptCanary)
      and $checks["delegate-preamble"].observed.quotesCanary' "$work/$label.report/report.json" >/dev/null ||
    fail "$label: the quotations should still be present"
done

# Each fault fails the checks that it breaks.
expect_failed_checks forgetful forget-after-compact skill-after-compaction skill-after-clear
expect_failed_checks untrusted untrusted hook-trust hook-runs-ravel hook-context-reaches-model session-start-sources \
  skill-in-role-delegate delegate-preamble
expect_failed_checks no-read no-read available-skill-read
# The faults of the blocks run: a dialog after a denial, no second question,
# no correction after a block, and a rollout without the text before the tool
# call.
expect_failed_checks ignore-deny ignore-deny question-no-dialog
expect_failed_checks no-reask no-reask question-asked-again
expect_failed_checks no-correction no-correction reply-held-then-ends
expect_failed_checks rollout-lag rollout-lag texts-of-turn
[[ "$(failed_checks rollout-lag)" == texts-of-turn ]] ||
  fail "rollout-lag: other checks failed too: $(failed_checks rollout-lag)"
expect_failed_checks lazy-role-delegate lazy-role-delegate skill-in-role-delegate
[[ "$(failed_checks lazy-role-delegate)" == skill-in-role-delegate ]] ||
  fail "lazy-role-delegate: other checks failed too: $(failed_checks lazy-role-delegate)"
# A loud login profile fails the shell check and corrupts each hook output.
if trial_run loud CODEX_TRIAL_SHELL="$loud_shell"; then
  fail "loud: the trial passed with a loud login profile"
fi
for id in login-shell-silent hook-context-reaches-model; do
  [[ ",$(failed_checks loud)," == *",$id,"* ]] || fail "loud: the check $id did not fail; failed: $(failed_checks loud)"
done
# A fake that stays alive after the end of its input still passes. The client
# ends it after the grace, and the report names each such run.
expect_pass linger FAKE_FAULTS=linger CODEX_TRIAL_EXIT_GRACE=2
jq -e '.endedAfterEndOfInput == ["main", "resume", "fork", "blocks"]' "$work/linger.report/report.json" >/dev/null ||
  fail "linger: the report does not name the four ended runs"
jq -e '.endedAfterEndOfInput == []' "$report/report.json" >/dev/null || fail "obedient: the report names an ended run"

# The refusals come before any launch.
mkdir -p "$work/refused.record"
if trial_run refused CODEX_HOME="$owner/.codex"; then fail "an inherited CODEX_HOME in the real home passed"; fi
grep -q "holds CODEX_HOME" "$work/refused.log" || fail "an inherited CODEX_HOME is not named"
[[ -z "$(find "$work/refused.record" -name 'launch-*')" ]] || fail "the fake launched before the refusal"
mkdir -p "$work/exists.report"
if env HOME="$owner" CODEX_TRIAL_PROGRAM="$fake" CODEX_TRIAL_REPORT="$work/exists.report" \
  bash "$trial" >"$work/exists.log" 2>&1; then
  fail "an existing report directory passed"
fi
grep -q "exists already" "$work/exists.log" || fail "an existing report directory is not named"

# A setup refusal, a successful run and the shutdown timeout must each
# remove the home, the project and the process observed at launch.
if trial_run setup-failure CODEX_TRIAL_ONLY=children CODEX_TRIAL_TRACE=1 FAKE_FAULTS=setup-failure; then
  fail "broken setup passed"
fi
grep -q 'probe hooks of the sandbox' "$work/setup-failure.log" || fail "wrong setup failure"
for label in setup-failure obedient linger; do
  for receipt in "$work/$label.record"/launch-*/process; do
    mapfile -t fields <"$receipt"
    if kill -0 "${fields[0]}" 2>/dev/null || [[ -e "${fields[1]}" || -e "${fields[2]}" ]]; then
      fail "$label left a server, project or sandbox home"
    fi
  done
  [[ -z "$(find "$work/$label.report" \( -type l -o -name auth.json \))" ]] || fail "$label retained sign-in access"
done

# No run changed the fake real home.
[[ "$(digest "$owner")" == "$owner_digest" ]] || fail "a run changed the real home"

printf 'codex-trial.test: passed\n'
