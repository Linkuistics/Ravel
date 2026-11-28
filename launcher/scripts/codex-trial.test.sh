#!/usr/bin/env bash
# Test scripts/codex-trial.sh against a fake Codex, so that no test makes a
# real call. The real trial is the opt-in task harness:trial:codex.
#
# The fake speaks the app-server protocol that scripts/codex-trial-client.py
# speaks. It runs each declared hook, of the sandbox's config.toml and of the
# -c options, through `$SHELL -lc` with the native payload on standard input,
# as Codex runs a hook. So the real `ravel skills hook` builds each hook
# object. The fake answers from what the hooks, the developer message and the
# delivery record give it. Each fault in FAKE_FAULTS makes it misbehave in one
# way, and the check that the fault breaks must fail, so no check reads clean
# for every input.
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
unset CODEX_HOME CODEX_TRIAL_REPORT CODEX_TRIAL_MODEL CODEX_TRIAL_EFFORT CODEX_TRIAL_SHELL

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
    print("codex-cli 9.9.9")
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
          "SubagentStart": "subagent_start", "SubagentStop": "subagent_stop", "Stop": "stop"}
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

def run_hooks(event, payload, thread_id, turn_id):
    """Run each trusted hook of the event, and return the joined context."""
    contexts = []
    payload = dict(payload, hook_event_name=event, cwd=os.getcwd())
    for hook in hooks:
        if hook["event"] != event or not hook["trusted"]:
            continue
        done = subprocess.run([os.environ.get("SHELL", "/bin/sh"), "-lc", hook["command"]],
                              input=json.dumps(payload).encode(), capture_output=True)
        entries = []
        text = done.stdout.decode()
        if text.strip():
            try:
                context = json.loads(text)["hookSpecificOutput"]["additionalContext"]
                contexts.append(context)
                entries.append({"kind": "context", "text": context})
            except (ValueError, KeyError, TypeError):
                entries.append({"kind": "error", "text": "invalid hook output"})
        notify("hook/completed", {"threadId": thread_id, "turnId": turn_id,
                                  "run": {"eventName": event[0].lower() + event[1:], "source": hook["source"],
                                          "entries": entries, "status": "completed"}})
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
    return {"thread": {"id": thread_id}, "model": model, "cwd": os.getcwd()}

def delegate(parent, agent_type, turn_id):
    global compacted
    agent_id = str(uuid.uuid4())
    context = run_hooks("SubagentStart", {"session_id": parent, "agent_id": agent_id, "agent_type": agent_type,
                                          "source": "startup", "model": model}, parent, turn_id)
    # A delegate without a role keeps the developer message. A role replaces it.
    sees = developer if agent_type == "default" else "You are the auditor."
    seal = seal_in(sees)
    if "Ravel skill delivery for a delegate" in context and not (agent_type == "auditor" and "lazy-role-delegate" in faults):
        seal = seal or seal_in(record_text())
    canary = re.search(r"DC-[0-9A-F]+", context)
    reply = "391. " + (canary.group(0) if canary else "") + ("\n" + seal if seal else "")
    run_hooks("SubagentStop", {"session_id": parent, "agent_id": agent_id, "agent_type": agent_type,
                               "last_assistant_message": reply}, parent, turn_id)
    return reply

def turn(thread_id, text, turn_id):
    state = threads.setdefault(thread_id, {"pending": [], "session": ""})
    notify("turn/started", {"threadId": thread_id, "turn": {"id": turn_id}})
    while state["pending"]:
        source = state["pending"].pop(0)
        state["session"] += run_hooks("SessionStart", {"session_id": thread_id, "source": source, "model": model},
                                      thread_id, turn_id)
    prompt_context = run_hooks("UserPromptSubmit", {"session_id": thread_id, "prompt": text}, thread_id, turn_id)
    if "three parts" in text:
        canaries = re.findall(r"SC-[0-9A-F]+", state["session"])[:1] + re.findall(r"PC-[0-9A-F]+", prompt_context)[:1]
        reply = " ".join(canaries)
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

for line in sys.stdin:
    message = json.loads(line)
    method, params, request_id = message.get("method"), message.get("params") or {}, message.get("id")
    if request_id is None or method is None:
        continue
    result = None
    if method == "initialize":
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
        turn_id = str(uuid.uuid4())
        send({"jsonrpc": "2.0", "id": request_id, "result": {"turn": {"id": turn_id, "status": "inProgress"}}})
        turn(params["threadId"], params["input"][0]["text"], turn_id)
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
# Two setup launches outside Ravel, then main, resume and fork.
launches="$(find "$work/obedient.record" -maxdepth 1 -name 'launch-*' | wc -l | tr -d ' ')"
[[ "$launches" == 5 ]] || fail "obedient: $launches launches of Codex, not 5"
[[ "$(jq '.checks | length' "$report/report.json")" -ge 14 ]] || fail "obedient: fewer than 14 checks"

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

# Each fault fails the checks that it breaks.
expect_failed_checks forgetful forget-after-compact skill-after-compaction skill-after-clear
expect_failed_checks untrusted untrusted hook-trust hook-runs-ravel hook-context-reaches-model session-start-sources \
  skill-in-role-delegate delegate-preamble
expect_failed_checks no-read no-read available-skill-read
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
jq -e '.endedAfterEndOfInput == ["main", "resume", "fork"]' "$work/linger.report/report.json" >/dev/null ||
  fail "linger: the report does not name the three ended runs"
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

# No run changed the fake real home.
[[ "$(digest "$owner")" == "$owner_digest" ]] || fail "a run changed the real home"

printf 'codex-trial.test: passed\n'
