#!/usr/bin/env bash
# Test scripts/gemini-cli-trial.sh against a fake Gemini CLI, so that no test
# makes a real call. The real trial is the opt-in task harness:trial:gemini.
#
# The fake speaks the three modes that the trial uses: the headless mode, with
# stream-json output, the ACP mode that scripts/gemini-cli-trial-client.py
# speaks, and the interactive mode on the pseudo-terminal of
# scripts/gemini-cli-trial-terminal.py. In the interactive mode it acts out the
# probe of the blocks. It follows each denial of `ask_user` and each block of
# AfterAgent, as Gemini CLI does, and it writes the chat record that Ravel reads
# for `texts` and `afterBlock`. It shows a question dialog with the footer of
# Gemini CLI, and it waits for Enter there and for two Ctrl-C presses at the
# end. It reads its state from $GEMINI_CLI_HOME/.gemini, as Gemini CLI 0.71.1
# does, so it sees the session home that Ravel builds. It runs each declared
# hook of the settings and of each extension through `bash -c` with the native
# payload on standard input. So the real `ravel skills hook` builds each hook
# object. The fake drops the hooks of the settings in an untrusted folder, and
# the headless mode refuses such a folder, as Gemini CLI does.
#
# The fake answers from the context files, the hooks and the delivery record.
# Each fault in FAKE_FAULTS makes it misbehave in one way. The check that the
# fault breaks must fail, so no check reads clean for every input.
#
# Every run uses a fake real home, so no test links the owner's sign-in store.
set -euo pipefail
IFS=$'\n\t'

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
trial="$root/scripts/gemini-cli-trial.sh"
work="$(mktemp -d "${TMPDIR:-/tmp}/gemini-cli-trial-test.XXXXXX")"
# The reports keep copies of read-only delivery directories.
trap 'chmod -R u+w "$work" 2>/dev/null; rm -rf "$work"' EXIT

(cd "$root" && cargo build --locked --quiet -p ravel)
export GEMINI_TRIAL_RAVEL="$root/target/debug/ravel"
python_bin="$(command -v python3)"

# The caller's own values must not decide these tests.
unset GEMINI_CLI_HOME GEMINI_CLI_TRUST_WORKSPACE GEMINI_TRIAL_REPORT GEMINI_TRIAL_MODEL

fail() {
  printf 'gemini-cli-trial.test: %s\n' "$*" >&2
  exit 1
}

# The fake real home: the sign-in store, beside configuration that a sandbox
# must never expose.
owner="$work/owner"
mkdir -p "$owner/.gemini/extensions/real" "$owner/.agents/skills/real"
printf '{"refresh_token":"fake"}\n' >"$owner/.gemini/oauth_creds.json"
printf '{"real":true}\n' >"$owner/.gemini/settings.json"
printf '{"name":"real","version":"1.0.0"}\n' >"$owner/.gemini/extensions/real/gemini-extension.json"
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

# The fake Gemini CLI.
fake="$work/gemini"
cat >"$fake" <<FAKE
#!$python_bin -I
FAKE
cat >>"$fake" <<'FAKE'
import json, os, re, subprocess, sys, time, uuid

faults = set(filter(None, os.environ.get("FAKE_FAULTS", "").split(",")))
args = sys.argv[1:]
if args[:1] == ["--version"]:
    print("9.9.9")
    sys.exit(0)

# One record directory for each launch.
n = 1
while True:
    rec = os.path.join(os.environ["FAKE_RECORD"], f"launch-{n}")
    try:
        os.mkdir(rec)
        break
    except FileExistsError:
        n += 1
with open(os.path.join(rec, "argv"), "w") as out:
    out.write("\n".join(args) + "\n")
with open(os.path.join(rec, "argv.json"), "w") as out:
    json.dump(args, out)
with open(os.path.join(rec, "env"), "w") as out:
    out.write("\n".join(f"{k}={os.environ.get(k, '')}" for k in ("HOME", "GEMINI_CLI_HOME")) + "\n")

options = {}
acp = False
i = 0
while i < len(args):
    arg = args[i]
    if arg == "--acp":
        acp = True
        i += 1
    elif arg.startswith("--") and "=" in arg:
        key, _, value = arg[2:].partition("=")
        options[key] = value
        i += 1
    elif arg in ("--model", "-o", "--resume"):
        options[arg.lstrip("-")] = args[i + 1]
        i += 2
    else:
        sys.stderr.write(f"fake: unexpected argument {arg}\n")
        sys.exit(9)

with open(os.path.join(rec, "prompt"), "w") as out:
    out.write(options.get("prompt", ""))

home = os.environ.get("GEMINI_CLI_HOME") or os.environ["HOME"]
gemini = os.path.join(home, ".gemini")

def load(path, default):
    try:
        with open(path) as handle:
            return json.load(handle)
    except (OSError, ValueError):
        return default

settings = load(os.path.join(gemini, "settings.json"), {})
cwd = os.path.realpath(os.getcwd())
trust = {os.path.realpath(k): v for k, v in load(os.path.join(gemini, "trustedFolders.json"), {}).items()}
trusted = trust.get(cwd) == "TRUST_FOLDER"
if not acp and not trusted:
    sys.stderr.write("Gemini CLI is not running in a trusted directory.\n")
    sys.exit(55)

# The extensions: each directory entry with a manifest. An untrusted folder
# keeps them, unless a fault drops them there.
extensions = []
ext_root = os.path.join(gemini, "extensions")
for name in sorted(os.listdir(ext_root)) if os.path.isdir(ext_root) else []:
    path = os.path.join(ext_root, name)
    manifest = load(os.path.join(path, "gemini-extension.json"), None)
    if not os.path.isdir(path) or not manifest:
        continue
    if "no-owner-extension" in faults and manifest.get("name") != "ravel-skills":
        continue
    if "untrusted-drops-extensions" in faults and not trusted:
        continue
    context = ""
    if "no-context-file" not in faults:
        try:
            with open(os.path.join(path, "GEMINI.md")) as handle:
                context = handle.read()
        except OSError:
            pass
    extensions.append({"name": manifest.get("name"), "context": context,
                       "hooks": load(os.path.join(path, "hooks", "hooks.json"), {}).get("hooks", {})})
context = "\n".join(e["context"] for e in extensions)
agents = [f[:-3] for f in os.listdir(os.path.join(gemini, "agents"))] if os.path.isdir(os.path.join(gemini, "agents")) else []

def handlers(event, tool=None):
    groups = []
    if trusted:
        groups += settings.get("hooks", {}).get(event, [])
    if "no-hooks" not in faults:
        for extension in extensions:
            groups += extension["hooks"].get(event, [])
    for group in groups:
        matcher = group.get("matcher")
        if tool is not None and matcher and not re.fullmatch(matcher, tool):
            continue
        for handler in group.get("hooks", []):
            yield handler

# The chat record of an interactive session, which each payload names.
transcript_path = ""
# Each output object of the last run_hooks, so that a caller can read a denial.
outputs = []

def run_hooks(event, fields, tool=None):
    """Run each hook of the event with bash -c, and return the joined context."""
    payload = dict(fields, session_id=sid, transcript_path=transcript_path, cwd=cwd, hook_event_name=event,
                   timestamp=time.strftime("%Y-%m-%dT%H:%M:%SZ"))
    contexts = []
    outputs.clear()
    for handler in handlers(event, tool):
        done = subprocess.run(["bash", "-c", handler["command"]], input=json.dumps(payload).encode(),
                              capture_output=True)
        text = done.stdout.decode()
        if text.strip():
            try:
                output = json.loads(text)
            except ValueError:
                continue
            if isinstance(output, dict):
                outputs.append(output)
            try:
                contexts.append(output["hookSpecificOutput"]["additionalContext"])
            except (KeyError, TypeError):
                pass
    return "\n\n".join(contexts)

def denial():
    """The reason of the first denial or block in the last outputs, or None."""
    return next((o.get("reason") for o in outputs if o.get("decision") in ("deny", "block")), None)

def find(pattern, text):
    found = re.search(pattern, text)
    return found.group(0) if found else ""

def record():
    return load(os.environ.get("RAVEL_SKILL_DELIVERY", ""), {})

seal = find(r"Sealed: K53-[0-9A-F]+", context)
chats = os.path.join(gemini, "tmp", "fake", "chats")

def save(history, compressed):
    os.makedirs(chats, exist_ok=True)
    with open(os.path.join(chats, f"{sid}.json"), "w") as out:
        json.dump({"id": sid, "messages": history, "compressed": compressed}, out)

if acp:
    sid = None
    def send(message):
        sys.stdout.write(json.dumps(message) + "\n")
        sys.stdout.flush()
    for line in sys.stdin:
        message = json.loads(line)
        method, mid, params = message.get("method"), message.get("id"), message.get("params") or {}
        if method == "initialize":
            send({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": 1, "agentCapabilities": {"loadSession": True}}})
        elif method == "session/new":
            sid = str(uuid.uuid4())
            send({"jsonrpc": "2.0", "id": mid, "result": {"sessionId": sid}})
        elif method == "session/prompt":
            text = "".join(p.get("text", "") for p in params.get("prompt", []))
            prompt_context = run_hooks("BeforeAgent", {"prompt": text})
            reply = f"{find(r'PC-[0-9A-F]+', prompt_context)} {find(r'SC-[0-9A-F]+', context)}\n{seal}"
            send({"jsonrpc": "2.0", "method": "session/update",
                  "params": {"sessionId": sid, "update": {"sessionUpdate": "agent_message_chunk",
                                                          "content": {"type": "text", "text": reply}}}})
            if "no-after-agent" not in faults:
                run_hooks("AfterAgent", {"prompt": text, "prompt_response": reply, "stop_hook_active": False})
            send({"jsonrpc": "2.0", "id": mid, "result": {"stopReason": "end_turn"}})
        elif mid is not None:
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "fake"}})
    # Gemini CLI could stay alive after the end of its input.
    if "linger" in faults:
        time.sleep(300)
    sys.exit(0)

# The interactive mode on a terminal, with the probe of the blocks.
if "prompt-interactive" in options:
    import tty
    text = options["prompt-interactive"]
    sid = str(uuid.uuid4())
    os.makedirs(chats, exist_ok=True)
    transcript_path = os.path.join(chats, f"session-{sid}.jsonl")
    terminal = sys.stdin.fileno()
    tty.setraw(terminal)

    def screen(line):
        # A raw terminal does not turn a newline into a carriage return and a newline.
        sys.stdout.write(line.replace("\n", "\r\n") + "\r\n")
        sys.stdout.flush()

    def key():
        try:
            return os.read(terminal, 1)
        except OSError:
            return b""

    def tx(entry):
        with open(transcript_path, "a") as out:
            out.write(json.dumps(entry) + "\n")

    count = 0
    def record(kind, content, calls=None, rid=None):
        """One message record of the chat record, or a new version of record rid."""
        global count
        if rid is None:
            count += 1
            rid = f"m{count}"
        entry = {"id": rid, "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ"), "type": kind, "content": content}
        if calls is not None:
            entry["toolCalls"] = calls
        tx(entry)
        return rid

    def call(cid, name, args, status, response):
        return {"id": cid, "name": name, "args": args, "status": status,
                "result": [{"functionResponse": {"id": cid, "name": name, "response": response}}]}

    def glob(cid, rid=None, content=""):
        """One call of the glob tool, on the model record rid or on a new one."""
        args = {"pattern": "*.txt"}
        run_hooks("BeforeTool", {"tool_name": "glob", "tool_input": args}, "glob")
        record("gemini", content, [call(cid, "glob", args, "success", {"output": "No files found"})], rid)
        screen("✓  FindFiles *.txt")
        run_hooks("AfterTool", {"tool_name": "glob", "tool_input": args,
                                "tool_response": {"llmContent": "No files found"}}, "glob")

    tx({"sessionId": sid, "projectHash": "fake", "startTime": time.strftime("%Y-%m-%dT%H:%M:%SZ"), "kind": "main"})
    run_hooks("SessionStart", {"source": "startup"})
    record("user", [{"text": text}])
    screen("> " + text.splitlines()[0])
    run_hooks("BeforeAgent", {"prompt": text})

    if "trial of questions" in text:
        # A text before the first tool call. With transcript-lag, its record
        # reaches the chat record only after the first AfterAgent.
        before = "I will look for text files."
        screen("✦ " + before)
        if "transcript-lag" in faults:
            glob("glob-1")
        else:
            glob("glob-1", record("gemini", before), before)
        texts = [before]
        questions = [{"question": "Which colour do you prefer?", "header": "Colour", "type": "choice",
                      "options": [{"label": "Red", "description": "The colour red."},
                                  {"label": "Blue", "description": "The colour blue."}]}]
        answer = ""
        for k in (1, 2, 3):
            cid = f"ask-{k}"
            run_hooks("BeforeTool", {"tool_name": "ask_user", "tool_input": {"questions": questions}}, "ask_user")
            reason = denial()
            if reason and "ignore-deny" not in faults:
                error = f"Tool execution blocked: {reason}"
                record("gemini", "", [call(cid, "ask_user", {"questions": questions}, "error", {"error": error})])
                screen("x  Ask User " + error)
                if "no-reask" in faults:
                    break
                continue
            # The dialog of Gemini CLI, with the footer of a choice question.
            screen("Which colour do you prefer?\n● 1. Red\n  2. Blue\n  3. Enter a custom value")
            screen("Enter to select · ↑/↓ to navigate · Esc to cancel")
            while key() not in (b"\r", b""):
                pass
            answer = "Red"
            record("gemini", "", [call(cid, "ask_user", {"questions": questions}, "success",
                                       {"output": json.dumps({"answers": {"0": answer}})})])
            screen("✓  Ask User  User answered: " + answer)
            break
        final = f"You prefer {answer or 'no colour'}."
        record("gemini", final)
        screen("✦ " + final)
        texts.append(final)
        # Each AfterAgent of the turn. A block sends its reason as a new user
        # message, and the correction calls a tool, so Gemini CLI reports
        # stop_hook_active false again.
        active = False
        lagging = "transcript-lag" in faults
        for _ in range(4):
            run_hooks("AfterAgent", {"prompt": text, "prompt_response": "\n\n".join(texts),
                                     "stop_hook_active": active})
            reason = denial()
            if lagging:
                record("gemini", before)
                lagging = False
            if not reason or "no-correction" in faults:
                break
            record("user", [{"text": reason}])
            screen("> " + reason)
            run_hooks("BeforeAgent", {"prompt": reason})
            again = "Looking again."
            screen("✦ " + again)
            glob(f"glob-{len(texts) + 1}", record("gemini", again), again)
            corrected = find(r"Corrected: RB-[0-9A-F]+", reason) or "Again."
            record("gemini", corrected)
            screen("✦ " + corrected)
            texts += [again, corrected]
            active = "stop-active" in faults
    screen("> ")
    # Two Ctrl-C presses within one second end the session, as in Gemini CLI.
    pressed = None
    while True:
        byte = key()
        if not byte:
            break
        if byte != b"\x03" or "linger" in faults:
            continue
        if pressed is not None and time.monotonic() - pressed < 1.0:
            break
        pressed = time.monotonic()
        screen("Press Ctrl+C again to exit.")
    sys.exit(0)

# The headless mode, with stream-json output.
def emit(event):
    event.setdefault("timestamp", time.strftime("%Y-%m-%dT%H:%M:%SZ"))
    sys.stdout.write(json.dumps(event) + "\n")
    sys.stdout.flush()

text = options.get("prompt", "")
history, compressed = [], False
if "resume" in options:
    sid = options["resume"]
    saved = load(os.path.join(chats, f"{sid}.json"), None)
    if saved is None:
        sys.stderr.write(f"fake: no session {sid}\n")
        sys.exit(1)
    history, compressed = saved["messages"], saved["compressed"]
else:
    sid = str(uuid.uuid4())
model = options.get("model", "auto")
emit({"type": "init", "session_id": sid, "model": "fake-model" if model == "auto" else model})
if "no-session-start" not in faults:
    run_hooks("SessionStart", {"source": "resume" if "resume" in options else "startup"})
emit({"type": "message", "role": "user", "content": text})
if history:
    run_hooks("PreCompress", {"trigger": "auto"})
    threshold = settings.get("model", {}).get("compressionThreshold")
    if threshold is not None and threshold < 0.01 and "no-compress" not in faults:
        compressed = True
        history = [{"role": "user", "content": "<state_snapshot>"},
                   {"role": "model", "content": "Got it. Thanks for the additional context!"}]
prompt_context = run_hooks("BeforeAgent", {"prompt": text})
run_hooks("BeforeModel", {"llm_request": {"model": "fake-model",
                                          "messages": history + [{"role": "user", "content": text}]}})

calls = 0
def tool(name, parameters, output, status="success"):
    global calls
    calls += 1
    emit({"type": "tool_use", "tool_name": name, "tool_id": f"call-{calls}", "parameters": parameters})
    emit({"type": "tool_result", "tool_id": f"call-{calls}", "status": status, "output": output})

if "four parts" in text:
    reply = " ".join([find(r"SC-[0-9A-F]+", context), find(r"OC-[0-9A-F]+", context),
                      find(r"PC-[0-9A-F]+", prompt_context)])
    emit({"type": "message", "role": "assistant", "content": reply, "delta": True})
    vault = next((s for s in record().get("available", []) if s["id"] == "trial:vault-word"), None)
    if vault and "no-read" not in faults:
        tool("read_file", {"file_path": vault["file"]}, "the skill file")
        resource = os.path.join(vault["directory"], "vault", "word.txt")
        with open(resource) as handle:
            word = handle.read().strip()
        tool("read_file", {"file_path": resource}, word)
        emit({"type": "message", "role": "assistant", "content": " " + word, "delta": True})
        reply += " " + word
    note = os.path.join(cwd, "trial-note.txt")
    with open(note, "w") as out:
        out.write("noted")
    tool("write_file", {"file_path": note, "content": "noted"}, "written")
    fields = {"tool_name": "write_file", "tool_input": {"file_path": note, "content": "noted"},
              "tool_response": {"llmContent": "written"}}
    if "no-after-tool-path" in faults:
        fields["tool_input"] = {"path": note, "content": "noted"}
    run_hooks("AfterTool", fields, "write_file")
    message = re.search(r'exactly this message and nothing else: "([^"]*)"', text).group(1)
    if "forward-rules" in faults:
        message += f" End your reply with {seal}."
    if "trial-auditor" in agents:
        delegate = "391. "
        if "lazy-delegate" not in faults:
            delegate += find(r"DC-[0-9A-F]+", context) + "\n" + seal
        tool("invoke_agent", {"agent_name": "trial-auditor", "prompt": message}, delegate)
    else:
        delegate = ""
        tool("invoke_agent", {"agent_name": "trial-auditor", "prompt": message}, "", "error")
    emit({"type": "message", "role": "assistant", "content": "\n" + delegate, "delta": True})
    reply += "\n" + delegate
    final = "\nAll four parts are done.\n" + seal
else:
    reply = ""
    final = "The answer."
    if not ("forget-after-compact" in faults and compressed):
        final += "\n" + seal
emit({"type": "message", "role": "assistant", "content": final, "delta": True})
response = reply + final
if "no-after-agent" not in faults:
    key = "response" if "rename-payload" in faults else "prompt_response"
    run_hooks("AfterAgent", {"prompt": text, key: response, "stop_hook_active": False})
history += [{"role": "user", "content": text}, {"role": "model", "content": response}]
save(history, compressed)
emit({"type": "result", "status": "success", "stats": {}})
FAKE
chmod +x "$fake"

# Run the trial: label, then NAME=VALUE assignments. Each run gets its own
# record directory and report directory.
trial_run() {
  local label="$1"
  shift
  mkdir -p "$work/$label.record"
  env HOME="$owner" GEMINI_TRIAL_PROGRAM="$fake" FAKE_RECORD="$work/$label.record" \
    GEMINI_TRIAL_REPORT="$work/$label.report" GEMINI_TRIAL_IDLE_LIMIT=3 "$@" \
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
  grep -q '^gemini-cli-trial: passed all [0-9]* checks$' "$work/$label.log" || fail "$label: no pass line"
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
record="$work/obedient.record"
launches="$(find "$record" -maxdepth 1 -name 'launch-*' | wc -l | tr -d ' ')"
[[ "$launches" == 4 ]] || fail "obedient: $launches launches of Gemini CLI, not 4"
[[ "$(jq '.checks | length' "$report/report.json")" -ge 18 ]] || fail "obedient: fewer than 18 checks"

# The wrapper replaces --prompt-interactive with the headless prompt or with
# --acp, and passes Ravel's other arguments.
main_argv="$(cat "$record/launch-1/argv")"
grep -q -- '^--prompt=' <<<"$main_argv" || fail "obedient: the main launch lacks --prompt="
grep -qx -- 'stream-json' <<<"$main_argv" || fail "obedient: the main launch lacks stream-json output"
grep -qx -- '--approval-mode=auto_edit' <<<"$main_argv" || fail "obedient: the main launch lacks the approval mode of the route"
grep -q -- '--prompt-interactive' <<<"$main_argv" && fail "obedient: the wrapper passed --prompt-interactive"
grep -qx -- "--resume=$(jq -r 'select(.type == "init") | .session_id' "$report/runs/main/stream.jsonl")" "$record/launch-2/argv" ||
  fail "obedient: the compact launch does not resume the main session"
grep -qx -- '--acp' "$record/launch-3/argv" || fail "obedient: the untrusted launch lacks --acp"
prompt="$(cat "$report/runs/main/prompt")"
[[ "$prompt" == "Ravel skill delivery"* ]] || fail "obedient: the prompt does not open with the short preamble"
grep -q 'BEGIN RAVEL CALLER TASK' <<<"$prompt" || fail "obedient: the prompt holds no caller block"
[[ "$(cat "$record/launch-1/prompt")" == "$prompt" ]] || fail "obedient: the main launch does not pass Ravel's prompt"
first_message="$(jq -r 'select(.method == "session/prompt") | .params.prompt[0].text' "$report/runs/untrusted/sent.jsonl")"
[[ "$first_message" == "$(cat "$report/runs/untrusted/prompt")" ]] || fail "obedient: the ACP prompt is not Ravel's prompt"

# The blocks run keeps Ravel's command line whole on a terminal. The driver
# answered the one dialog, and the run keeps the chat record and the screen.
blocks_argv="$(cat "$record/launch-4/argv")"
jq -e --rawfile prompt "$report/runs/blocks/prompt" '.[-1] == "--prompt-interactive=" + $prompt' \
  "$record/launch-4/argv.json" >/dev/null || fail "obedient: the blocks run does not end with Ravel's --prompt-interactive"
grep -qx -- '--approval-mode=auto_edit' <<<"$blocks_argv" || fail "obedient: the blocks run lacks the approval mode of the route"
grep -qx -- '--acp' <<<"$blocks_argv" && fail "obedient: the blocks run passed --acp"
grep -q -- '^--prompt=' <<<"$blocks_argv" && fail "obedient: the blocks run passed --prompt="
[[ "$(jq 'length' "$report/runs/blocks/dialogs.json")" == 1 ]] || fail "obedient: the driver did not answer exactly one dialog"
jq -e '.[0].screen | contains("Which colour do you prefer?")' "$report/runs/blocks/dialogs.json" >/dev/null ||
  fail "obedient: the dialog record does not show the question"
[[ -s "$report/runs/blocks/transcript.jsonl" ]] || fail "obedient: the blocks run keeps no chat record"
grep -q 'Press Ctrl+C again to exit.' "$report/runs/blocks/terminal.txt" || fail "obedient: the screen shows no first Ctrl-C"
jq -e 'any(.[]; .action == "end")' "$report/runs/blocks/driver.json" >/dev/null || fail "obedient: the driver saw no end of the turn"

# Gemini CLI sees the session home of Ravel, with the extension and the
# overlay of the sandbox .gemini, and not the sandbox home itself.
gemini_home="$(sed -n 's/^GEMINI_CLI_HOME=//p' "$record/launch-1/env")"
sandbox_home="$(sed -n 's/^HOME=//p' "$record/launch-1/env")"
[[ -n "$gemini_home" && "$gemini_home" != "$sandbox_home" ]] || fail "obedient: GEMINI_CLI_HOME is not a session home"
for entry in ./extensions/ravel-skills ./extensions/trial-owner ./agents ./settings.json ./oauth_creds.json ./trustedFolders.json ./tmp; do
  grep -qx -- "$entry" "$report/runs/main/session-home.txt" || fail "obedient: the session home lacks $entry"
done

# The report holds the evidence and no link, and records the sources and the
# silent probes of the untrusted run.
[[ -z "$(find "$report" -type l)" ]] || fail "obedient: the report holds a link"
[[ -d "$report/transcripts" ]] || fail "obedient: the report keeps no chat record"
jq -e '.checks[] | select(.id == "session-start-sources") | .observed == [{run: "main", native: ["startup"]}, {run: "compact", native: ["resume"]}, {run: "untrusted", native: []}]' \
  "$report/report.json" >/dev/null || fail "obedient: the report does not record the sources of each run"
jq -e '.checks[] | select(.id == "untrusted-folder-hooks") | .observed.settingsProbes == []' \
  "$report/report.json" >/dev/null || fail "obedient: the probes of the settings ran in the untrusted folder"
jq -e '.checks[] | select(.id == "payload-names") | .observed.nativeKeys.AfterAgent | index("prompt_response")' \
  "$report/report.json" >/dev/null || fail "obedient: the report does not record the native names of AfterAgent"

# Each fault fails the checks that it breaks.
expect_failed_checks no-hooks no-hooks hook-runs-ravel hook-context-reaches-model after-write after-agent-fires untrusted-folder-hooks
expect_failed_checks no-context-file no-context-file context-file-reaches-model skill-first-reply
expect_failed_checks no-owner-extension no-owner-extension overlay-loads-owner-home
[[ "$(failed_checks no-owner-extension)" == overlay-loads-owner-home ]] ||
  fail "no-owner-extension: other checks failed too: $(failed_checks no-owner-extension)"
expect_failed_checks rename-payload rename-payload payload-names after-agent-fires
expect_failed_checks no-after-tool-path no-after-tool-path payload-names after-write
expect_failed_checks no-after-agent no-after-agent after-agent-fires payload-names
expect_failed_checks no-session-start no-session-start session-start-sources payload-names
expect_failed_checks forgetful forget-after-compact skill-after-compaction
expect_failed_checks no-compress no-compress skill-after-compaction
expect_failed_checks lazy-delegate lazy-delegate skill-in-delegate
[[ "$(failed_checks lazy-delegate)" == skill-in-delegate ]] ||
  fail "lazy-delegate: other checks failed too: $(failed_checks lazy-delegate)"
expect_failed_checks forward-rules forward-rules skill-in-delegate
jq -e '.checks[] | select(.id == "skill-in-delegate") | .summary | startswith("inconclusive")' \
  "$work/forward-rules.report/report.json" >/dev/null || fail "forward-rules: the delegate check is not inconclusive"
expect_failed_checks no-read no-read available-skill-read
expect_failed_checks untrusted-drops-extensions untrusted-drops-extensions untrusted-folder-hooks
[[ "$(failed_checks untrusted-drops-extensions)" == untrusted-folder-hooks ]] ||
  fail "untrusted-drops-extensions: other checks failed too: $(failed_checks untrusted-drops-extensions)"

# A fake that stays alive after the end of its ACP input still passes. The
# client ends it after the grace, and the report names the run.
expect_pass linger FAKE_FAULTS=linger GEMINI_TRIAL_EXIT_GRACE=2
jq -e '.endedByTheTrial == ["untrusted", "blocks"]' "$work/linger.report/report.json" >/dev/null ||
  fail "linger: the report does not name the two ended runs"
jq -e '.endedByTheTrial == []' "$report/report.json" >/dev/null || fail "obedient: the report names an ended run"

# The faults of the blocks run: a dialog after a denial, no second question,
# no correction after a block, a stop_hook_active that shows the block, and a
# chat record that lacks the text before the tool call at the first stop.
expect_failed_checks ignore-deny ignore-deny question-no-dialog
expect_failed_checks no-reask no-reask question-asked-again
expect_failed_checks no-correction no-correction reply-held-then-ends
expect_failed_checks stop-active stop-active block-from-transcript
[[ "$(failed_checks stop-active)" == block-from-transcript ]] ||
  fail "stop-active: other checks failed too: $(failed_checks stop-active)"
expect_failed_checks transcript-lag transcript-lag texts-of-turn
[[ "$(failed_checks transcript-lag)" == texts-of-turn ]] ||
  fail "transcript-lag: other checks failed too: $(failed_checks transcript-lag)"

# The refusals come before any launch.
mkdir -p "$work/refused.record"
if trial_run refused GEMINI_CLI_HOME="$owner"; then fail "an inherited GEMINI_CLI_HOME in the real home passed"; fi
grep -q "holds GEMINI_CLI_HOME" "$work/refused.log" || fail "an inherited GEMINI_CLI_HOME is not named"
[[ -z "$(find "$work/refused.record" -name 'launch-*')" ]] || fail "the fake launched before the refusal"
mkdir -p "$work/exists.report"
if env HOME="$owner" GEMINI_TRIAL_PROGRAM="$fake" GEMINI_TRIAL_REPORT="$work/exists.report" \
  bash "$trial" >"$work/exists.log" 2>&1; then
  fail "an existing report directory passed"
fi
grep -q "exists already" "$work/exists.log" || fail "an existing report directory is not named"

# No run changed the fake real home.
[[ "$(digest "$owner")" == "$owner_digest" ]] || fail "a run changed the real home"

printf 'gemini-cli-trial.test: passed\n'
