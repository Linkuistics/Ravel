# Follow a session through the code

Do you want to change what Ravel does, or find the code that made a session
fail? Then you need to know which function does each step of a session, and
in which order. This chapter follows one session, one run of
`ravel start-session`, through the code, from
`main` to the last byte on standard output. Then it follows the same session
when the configuration script refuses and when a signal cancels it. At the
end, you can find where a change belongs.

The session is the `ravel-parts` example from
[chapter 7](07-the-parts-of-ravel.md#watch-the-parts-in-one-session). Its
configuration script asks a fake harness, `fake-advisor`, for advice. A
harness is an agent program, such as OpenCode, in which an LLM works. The
adviser prints `short` and sends the result `advice`. Then the script selects
`fake-agent` with `short` and the prompt of the caller, the program or person
that ran Ravel. The agent sends `finished`, and the caller receives `finished`
with status 0.

These are the words of chapter 7, with the value that each word has in this
chapter's example:

<!-- tc: depart synonym-rotation because launch names the runner's launch of a job, while start names other process creation -->

| Word | What it names | In the example |
|---|---|---|
| [Ravel CLI](02-actors-and-words.md#evaluation-and-supervision) | The `ravel` command-line program. It checks the request, runs the programs and decides the outcome. | The process `ravel start-session --kind demo …` |
| [Configuration script](02-actors-and-words.md#caller-and-owner) | The Lua file of the owner, the person who controls the configuration. It selects a program or refuses. | `config.lua` |
| [Lua worker](02-actors-and-words.md#evaluation-and-supervision) | A second copy of the `ravel` executable that evaluates the configuration script | It calls `demo` in `config.lua` |
| [Host bridge](07-the-parts-of-ravel.md#the-host-bridge-carries-each-request-to-the-ravel-cli) | The code on both sides of the worker's private socket. It carries each request of the script to the Ravel CLI and returns the answer. | It carries the call `ravel.run_harness` |
| [Reader thread](07-the-parts-of-ravel.md#the-host-bridge-carries-each-request-to-the-ravel-cli) | The thread of the Ravel CLI that does every file read and every harness run during evaluation | It reads `config.lua` and runs `fake-advisor` |
| [Harness run](02-actors-and-words.md#evaluation-and-supervision) | One run of a program from the `harnesses` settings, during evaluation. Its output returns to the script. | `fake-advisor` |
| [Managed process](02-actors-and-words.md#the-managed-process-and-its-result) | The program that the script selects. It does the caller's work. | `fake-agent` |
| [Result channel](02-actors-and-words.md#the-managed-process-and-its-result) | A private temporary directory with one path for a result file. The path goes to a program in `RAVEL_EXIT_FILE`. | One for `fake-advisor`, one for `fake-agent` |
| [Runner](02-actors-and-words.md#evaluation-and-supervision) | The Rust library code in the Ravel CLI that launches and supervises a job | It runs both fakes |

This chapter follows one path. It does not cover the complete
source. It omits the `load_context` exchange of the
[selection context](02-actors-and-words.md#three-different-types-of-information),
the other host calls, platform system calls and test instruments. A host
call is a request from the worker that the Ravel CLI answers, such as a file
read or a harness run. [Chapter 7](07-the-parts-of-ravel.md) explains the parts and why each
one is separate. [Chapter 9](09-jobs-signals-and-the-terminal.md) explains
the job-control details.

This chapter writes INT, TERM, HUP and KILL without the SIG prefix. Other
signal names keep that prefix. Code and diagnostic text keep their literal
names.

Paths are relative to `launcher/` in the Ravel checkout.

## Trace the example

In [chapter 3](03-a-complete-session.md#run-the-first-session), the caller
asked for the kind `demo`, its name for the sort of session. The script gave
the worker a command table.
The marker `ravel.prompt` put the caller's prompt in the first argument.
The fake printed that argument and sent `finished`.

What changes when the script needs advice? Keep the kind, the marker
and the result. Let a Lua function build the command table. It puts
the advice before the prompt.

Use fresh directories for the examples in this chapter. Check that no
`.ravel` directory exists in them or above them. Ravel checks project
trust even when you give it an explicit `--config` path.

You saved four files in `~/ravel-parts` in chapter 7. The configuration script
is the file that chooses the route: the program and arguments for the kind. It
is the same file as in chapter 7.

Fragment of the example. This is `config.lua` of the `ravel-parts` example. This block omits
`settings.json`, the two fakes and the command. Chapter 7 gives them.

```lua
local function demo(request, context)
    local run = ravel.run_harness { harness = "advisor", args = ravel.array() }
    if run.status ~= "exited" or run.exitCode ~= 0 or run.result ~= "advice" then
        return ravel.refuse {
            code = "no_advice", message = "The advisor failed.",
            remedy = "Check bin/fake-advisor.",
        }
    end
    print("The advisor run ended: " .. run.status .. ", result " .. run.result .. ".")
    return {
        program = "fake-agent", args = { run.stdout, ravel.prompt },
        provider = "local", model = "fake", effort = "none",
        reason = "Show each part of Ravel.",
    }
end

return { contract = 1, version = "parts", kinds = { demo = demo } }
```

The command of chapter 7 gave the kind `demo`, the script `config.lua` and
the prompt `Show the parts of Ravel.`. It ran with a cleared environment and a
private home. Standard error showed two lines in this order. The check of
chapter 7 claims them as one block, so it also checks their order.

```text
config stdout: The advisor run ended: exited, result advice.
ravel: starting provider local, model fake, effort none for kind "demo"
```

The first line is the script's `print` output. The Ravel CLI wrote it after
the worker ended. The second line is the routing notice. The Ravel CLI wrote
it just before it launched `fake-agent`. The file `result` then held
`finished`, without a newline.

The table gives the whole path before the sections explain each step. Each
step needs the step before it. The last column says what the next step
receives.

<!-- tc: depart synonym-rotation because launch names the runner's launch of a job, while start names other process creation -->

| Step | What happens | Code location | What the next step receives |
|---|---|---|---|
| 1 | Parse the command | `crates/ravel/src/main.rs`, `main` | `RunArgs` for `run::run` |
| 2 | Refuse inside a harness run, check the entry signal state, install the cancellation handlers | `crates/ravel/src/run.rs`, `run` | Handlers that keep a signal for later |
| 3 | Find the script, check project trust, settings and inputs | `crates/ravel/src/choice.rs`, `prepare` | `Prepared` |
| 4 | Spawn the Lua worker and check its identity | `choice::evaluate_and_resolve_lua`, `config_worker::front::evaluate`, `worker::supervise` | A worker that is the same build |
| 5 | Send the script to the worker and answer its host calls | `crates/ravel/src/config_worker/serve.rs`, `serve`, with `host.rs` and `harness.rs` | The run of `fake-advisor`, as a map for the script |
| 6 | Check the reply, reap the worker, resolve skills and find the program | `selection::judge`, `worker::supervise`, `skills::delivery::deliver`, `program::resolve` | A `Choice` with the checked command and the executable path |
| 7 | Reserve standard output, make the result channel, write the routing notice | `run` | A `Launch` |
| 8 | Launch and supervise the managed process | `crates/keyed-launch/src/run.rs` | `Ended`, after reap and terminal recovery |
| 9 | Read the result | `crates/ravel/src/completion.rs`, `result_after` | `Some("finished")` |
| 10 | Complete cleanup and decide the outcome | `run`, `Handlers::finalise`, `settle` | `finished`, or a failure |
| 11 | Write the result | `run`, then `main` | Unchanged output, then status 0 |

The sequence shows the same order. It shows why the sent result reaches the
caller only after worker cleanup, managed-job cleanup and the final outcome
decision.

![The Ravel CLI checks and reaps the Lua worker before it launches the managed process. A second ravel process, ravel end-session, sends finished through the result channel. The runner stops the group before reap and checks the channel again after cleanup. Only successful cleanup and the final decision permit unchanged output.](figures/session-code-path.svg)

*Figure: `end-session` sends the result without a wait for job cleanup. The Ravel CLI reads it only after the reap and the group check.*

[Open the full session sequence at full size](figures/session-code-path.svg).
The optional region applies when `watch` sees the result before the child
exits. The later appearance check also finds the result when the child exits
first. Terminal actions are conditional. The checked example has no terminal.

<!-- tc: depart synonym-rotation because launch names the runner's managed launch, while start names other process creation -->
The session starts other short `ravel` processes. One is the Lua worker.
Each fake also starts `ravel end-session` to send its result. None of these
processes returns a result to the caller. Only the original Ravel CLI does that.

## Prepare the request

`main` in `crates/ravel/src/main.rs` first decides which role this process
has. The Ravel CLI starts the worker with `argv[0]` set to
`ravel-lua-config-worker` for this script. The table in
`crates/ravel/src/languages.rs` pairs each worker name with its function.
A match on the whole name sends the process directly to that function.

Excerpt from `crates/ravel/src/main.rs`: the role check comes first in `main`,
after a test-only branch.

```rust
    if let Some(engine) = std::env::args_os()
        .next()
        .and_then(|arg0| languages::role(&arg0))
    {
        return (engine.role)();
    }
```

In the example, the name is `ravel`, so `main` reads the command line. It
uses the clap definitions in `crates/ravel/src/cli.rs`. For `end-session`,
`main` calls `end_session` directly, without a configuration script. For
`start-session`, it first refuses the withdrawn confinement flags with
`cli::withdrawn`. Then it calls `run::run`.

`run` in `crates/ravel/src/run.rs` refuses first when `RAVEL_CONFIG_RUN` is in
its environment. A harness run has that variable, and a `start-session` inside
it cannot select. The example's caller has no such variable.

Next, `signal_state::recorded` checks that Ravel saved its entry signal state:
which signals the process ignored and blocked when it started.
An initialiser function saves that state before `main` runs. Then
`handlers.begin()` installs the cancellation handlers. From here, a signal
does not stop the process at once. A handler keeps it, and the code checks it
at fixed points.

The script language determines which version of the skill settings to read.
So `choice::prepare` first asks `authority::discover` to find the entry.
It holds the outcome of that search while it checks the settings and inputs.
If both the inputs and the entry fail, the caller sees the input error first.

Excerpt from `crates/ravel/src/choice.rs`: after the settings check,
`prepare` checks the inputs before it uses the search result. If the first
attempt to get the working directory failed, it uses the one in `inputs`.

```rust
    let inputs = Inputs::read(args, &settings)?;
    let entry = match found {
        Some(found) => found?,
        None => authority::resolve(args.config.as_deref(), &inputs.cwd, home.as_deref())?,
    };
```

In this example `authority::resolve` checks `config.lua` relative to
the caller's working directory. It requires a regular file and records
its canonical path. The reader thread reads the source later.

`Settings::read_lua` reads `home/.config/ravel/settings.json`. It finds
`advisor`, one permitted run and `defaults` set to `false`.

`authority::with_projects` checks the working directory and each parent
for `.ravel`. An untrusted directory stops the request with `project_untrusted`.
Even an explicit script can inherit project skills. Here the search
finds none.

The Lua script can choose skills, so `prepare` leaves that choice open.
Rhai still uses the rest of `prepare` for directory delivery before
evaluation.

Excerpt from `crates/ravel/src/choice.rs`. The Lua entry returns here.
`skills` in `Prepared` holds only the older directory descriptor and
its related data.

```rust
    if entry.engine.reads_skill_form {
        return Ok(Prepared {
            inputs,
            entry,
            skills: None,
        });
    }
```

Back in `run`, `RunSetup` holds the entry signal state, the optional
`--exit-dir` directory and the optional descriptor path. This session
has neither option. A harness run uses this setup before the final
choice exists.

## Start the Lua worker

After `prepare`, the Ravel CLI evaluates the script.
`choice::choose_prepared` calls the function in `entry.engine.choose`.
For `config.lua`, the registry selects `choice::evaluate_and_resolve_lua`.
Its request gives the worker `kind` (`demo`), `cwd` and the caller's
text in `originalPrompt`. The Lua function sees the limits too.
The prepared prompt does not yet exist.

Excerpt from `crates/ravel/src/choice.rs`. The shared request builder
keeps `originalPrompt`. The Lua path removes the two fields that would
describe an earlier delivery.

```rust
fn lua_request(inputs: &Inputs) -> Value {
    let mut request = caller_request(inputs, None);
    if let Some(fields) = request.as_object_mut() {
        fields.remove("prompt");
        fields.remove("skills");
    }
    request
}
```

The Ravel CLI supplies two checks to `config_worker::front::evaluate`.
The `judge` closure checks the selection context if the script loads
one. The `reply_judge` closure checks the worker's final reply.
For a route it calls `selection::judge` with the original prompt.

`config_worker::front::evaluate` uses `worker::supervise` in `crates/ravel/src/worker.rs`.
That function owns the worker process from its start to its reap. It
prepares the worker in this way:

- It makes a private empty directory with mode 0700. The worker starts there.
- It makes a socket pair. In the child, between fork and exec, the worker's
  end moves to file descriptor 3.
- It clears the environment, so the worker inherits no variable.
- It sets standard input to `/dev/null` and pipes standard output and standard
  error back to the Ravel CLI.
- In the child, between fork and exec, it marks every descriptor above 3
  close-on-exec. Thus, the worker holds only descriptors 0 to 3.

If any of these steps or the spawn fails, Ravel refuses with `worker_missing`
or `worker_failed`, status 5.

The worker therefore has no `RAVEL_EXIT_FILE`. It cannot send a result for
any session.

The selection deadline starts at the spawn, so a slow start uses
the same time as a slow script.

Two threads then read the worker's standard
output and standard error within one size limit.

The worker side is `lua_worker::role::run` in
`crates/ravel/src/lua_worker/role.rs`. It sets its heap limit of 1 GiB before
the first byte of script arrives. Then it sends `hello` with its protocol,
package version, build identity, language and versions of Lua and `mlua`.
The Rust library `mlua` connects the worker to Lua.

On the side of the Ravel CLI, `converse` in `config_worker/front.rs` receives that frame.
`verify_hello` compares each value with the values of the Ravel CLI itself.

Excerpt from `crates/ravel/src/config_worker/front.rs`: `verify_hello` refuses a
worker if any value differs. For this worker, `language.runtime` names
`language`, `luaVersion` and `mluaVersion`. A Rhai worker reports
`rhaiVersion` instead.

```rust
    let runtime_matches = language
        .runtime
        .iter()
        .all(|(field, _, value)| text(field) == *value);
    if protocol != Some(PROTOCOL)
        || text("packageVersion") != PACKAGE_VERSION
        || text("buildId") != BUILD_ID
        || !runtime_matches
```

A difference gives `worker_identity_mismatch`, status 5. In the example, the
worker is the same file as the Ravel CLI, so each value is equal.

Next, `converse` starts the reader thread with `Reader::start`. The thread
inherits a signal mask that blocks INT, TERM and HUP for its whole life. A
signal mask is the set of signals whose delivery a thread blocks.
Then `converse` builds a Tokio runtime on the current thread and runs
`serve` on it. Tokio is the Rust library for asynchronous input and output.
The runtime thread itself makes no file call.

## Answer the script's requests

After the handshake, `serve` in `crates/ravel/src/config_worker/serve.rs` first gives the entry to
the reader thread. The worker reads no file, not even its own script. The
reader thread reads `config.lua`, measures it and returns its source.

Excerpt from `crates/ravel/src/config_worker/serve.rs`: the deadline covers
the read of the entry, because the read waits inside `watch.until`.

```rust
    // The deadline began when the worker started, so it covers this read.
    let source = match watch.until(host.read_entry(entry)).await? {
        Ok(source) => source,
        Err(what) => return Err(Conversation::Refused(unreadable(&what))),
```

`watch.until` is the pattern of the conversation after the handshake. It
waits for one piece of work, and it also watches three conditions: the
deadline, the cancellation latch and the output limit. A **latch** is the
saved signal number that a handler stores. The first condition that occurs
stops the wait. While a host call is in progress, `during_call` also watches
the socket. A worker that sends a frame or closes its end then breaks the
protocol.

Then `serve` sends the `evaluate` frame. It holds the entry path, the source
exactly as the reader thread read it, the request and the limits.

Excerpt from `crates/ravel/src/config_worker/serve.rs`: the `evaluate` frame.
A `selectContext` member follows only when the caller supplied a context.

```rust
    let mut evaluate = json!({
        "type": "evaluate",
        "protocol": super::PROTOCOL,
        // Exactly the admitted file.
        "entry": entry,
        "source": source,
        "request": request,
        "bounds": bounds.to_json(),
    });
```

In `lua_worker/role.rs`, `serve` starts the script thread. The thread
calls `engine::evaluate`. The engine compiles the source as text and
runs the file once. Then `routes::config` checks the table it returned.
Static inspection stops at the load phase. A session continues to
`kinds.demo`.

| Value of `kinds.demo` | What `lua_worker/engine.rs` does |
|---|---|
| The table in chapter 3 | Checks the route and returns it in a `selection` reply. No adviser runs. |
| The function in `ravel-parts` | Calls `demo` with the request and the selection context. Examines the value it returns. |
| No entry | Tries `otherwise`. If that too is absent, the worker reports `kind_not_routed`. |

The caller gave no context document and the script has no `load_context`.
The second argument of `demo` is therefore `nil`. The refusal example
below prints its type.

Excerpt from `crates/ravel/src/lua_worker/engine.rs`. The worker builds
the two arguments before it calls the route function.

```rust
                let arguments = MultiValue::from_iter([
                    request_record.clone(),
                    context.clone().unwrap_or(Lua_::Nil),
                ]);
```

## Follow the harness run through the host bridge

The worker now calls `demo`, and the first statement of `demo` calls `ravel.run_harness`.
[Chapter 7's host bridge sequence](07-the-parts-of-ravel.md#the-host-bridge-carries-each-request-to-the-ravel-cli) shows how the runtime thread and the reader thread divide this call.

The table follows
that call. Each row names the thread or process that acts. Row 5 uses two
job-control words. A **process group** is a set of processes that one signal
can reach together. A **POSIX session** is a set of process groups that can
share one controlling terminal. A new POSIX session has no terminal.

| Order | Who acts | Code location | What happens in the example |
|---|---|---|---|
| 1 | The worker | `lua_worker/ravel.rs` and `lua_worker/link.rs` | Sends a `host` frame with the call `run_harness` and the harness `advisor`, then waits for the answer |
| 2 | The runtime thread | `serve` | Receives the frame and passes it to `Host::call` in `config_worker/host.rs` |
| 3 | The runtime thread | `Host::run_harness` | Finds the entry `advisor` in the settings. The reader thread finds `fake-advisor` on the caller's `PATH`. `Host::run_harness` checks that the budget allows one more run. |
| 4 | The reader thread | `harness::execute` in `config_worker/harness.rs` | Makes a result channel for the run. Adds `RAVEL_CONFIG_RUN=1` to the run's environment. Calls the runner. |
| 5 | The reader thread, in the runner | `keyed_launch::run_captured` | Runs `fake-advisor` in a new POSIX session. Captures `short` from its standard output. Stops its process group after it exits. |
| 6 | The reader thread | `harness::execute` | Reads `advice` from the run's channel, then removes the channel |
| 7 | The runtime thread | `Host::run_harness`, then `serve` | Sends a `reply` frame with the run's map |
| 8 | The worker | `lua_worker/ravel.rs` | Gives the map to the script. `run.stdout` is `short`, and `run.result` is `advice`. |

Excerpt from `crates/ravel/src/config_worker/harness.rs`: the marker that each
harness run receives. No Lua skill record exists at this point.

```rust
    let mut granted = vec![(OsString::from(CONFIG_RUN), OsString::from("1"))];
```

That marker is why chapter 7's adviser printed `RAVEL_CONFIG_RUN is 1`. The
managed process does not receive it, so it can start a nested session.

While the reader thread runs the harness, the runtime thread still watches
the deadline and the cancellation latch. `Host::run_harness` also limits the
run to the time that remains, or to the script's `timeoutMs` when that is
shorter. At that limit, it sets a `StopRequest`, and the runner stops the run.

After the reply, `demo` checks the run and returns its command table.
The worker sends a `selection` frame with `version` set to `parts`
and the route in `result`. `serve` returns. `converse` then stops
the runtime with `retire` and calls `reply_judge`.

Excerpt from `crates/ravel/src/config_worker/front.rs`: the end of `converse`.
No runtime task remains when `reply_judge` checks the reply.

```rust
    // Every task is finished here, and the copy of the channel is closed.
    retire(runtime);
    let served = served?;
    reply_judge(&served.reply).map_err(Conversation::Refused)?;
    Ok((identity, served, started.elapsed()))
```

Why does `reply_judge` check the reply here, before the reap? A
refusal is part of the conversation. If the later worker teardown fails, the
script's refusal stays the primary failure, and the teardown reports join it.

## Check the route and find the program

`converse` returns to `worker::supervise`. The worker sent its last frame, so
it exits by itself. `supervise` waits up to 1 second for the exit, then kills
the worker if it still runs. This wait also reaps the worker: the Ravel CLI
collects its exit status, so that the system can release the process. Then
`supervise` collects the script's output and removes the private directory.

Excerpt from `crates/ravel/src/worker.rs`: `supervise` accepts a teardown only
when the reap, the removal and the stop each succeeded.

```rust
    let admitted = teardown.status.is_ok() && teardown.removed.is_ok() && !teardown.stop_failed;
```

<!-- tc: depart synonym-rotation because confirmation establishes a completed reap, while checks also cover input validation -->
`supervise` returns success only after confirmed worker reap and successful
removal of the directory. A valid command alone does not permit a launch. The
runner cannot enforce this order, because it has no worker to inspect. The
Ravel CLI enforces it before the runner call.

### Place the prompt

Back in `evaluate_and_resolve_lua`, `selection::judge` checks the route
again. The earlier check could refuse the conversation. This call gives
the Ravel CLI the command, the route form and any skill references.
At this point the prompt marker still stands for the original prompt.

Excerpt from `crates/ravel/src/choice.rs`. After the worker cleanup,
the Ravel CLI passes the references, route and original prompt to
the code that prepares skills.

```rust
    let delivered = delivery::deliver(
        home.as_deref().map(Path::new),
        &inputs.lua_skills,
        &entry,
        &judged.skills,
        route,
        &original,
    )
    .map_err(refuse)?;
```

What does the caller's prompt become? In both `demo` scripts it stays
unchanged. Neither script asks for skills. Neither example inherits any.

Excerpt from `crates/ravel/src/skills/delivery.rs`. This return in
`deliver` avoids even a list of skills for those two calls.

```rust
    if requested.names_no_skill() && entry.project_skills.is_empty() {
        return Ok(None);
    }
```

### Follow a route with skills

Consider the [review in chapter 4](04-write-a-configuration-script.md#test-the-decision-and-the-review).
A fake OpenCode answers a question about database rows. Its answer
selects the route `data`. The Lua worker returns references to a rule
to apply and to a guide to offer. The first OpenCode run gets neither.
Only now can the Ravel CLI build the second command.

| Function | Effect for the review |
|---|---|
| `catalog::list_watched` in `skills/catalog.rs` | Lists the owner's `team` namespace. The rule and guide belong to this source. |
| `inherit` and `check` in `skills/delivery.rs` | Add the nearest project skill for each bare name if present. Check the references and the hook of `team:recovery`. |
| `watched` in the same file | Copies the source once, checks the copies and builds the delivery record. It includes the rule and a path to `team:database`. |
| `native::hooks` in `skills/native.rs` | Maps the applied rule's prompt event to the harness. The available guide activates no hook. |
| `selection::judge` in `selection.rs` | Rebuilds the command with the prepared prompt and the adapter options. `adapters::interactive` gives OpenCode Mini the session agent. |

On a command route, `selection::judge` places the prepared prompt at each marker.
It builds a separate list for the JSON routing notice. For example,
the notice shows `<prompt>` where the program gets the prepared prompt.
For `demo` there was no delivery, so the Ravel CLI keeps the command
it already built.

### Find the executable

The Ravel CLI checks for cancellation before the executable search.
Then `program::resolve` searches the caller's `PATH` for `fake-agent`. The
example's `bin` directory supplies that executable. The `Choice` keeps both
the selected command and the executable path. The labels `local`, `fake` and
`none` supply text for the routing notice. Ravel does not use them to talk to
a model.

`choose_prepared` checks the latch one more time. Then it returns the
`Choice` to `run`, and `run` writes the worker's operation reports, if any,
on standard error.

## Prepare the managed launch

After `choose_prepared` returns, `run` first calls `ResultOutput::reserve`. This function checks that standard
output is writable, saves its descriptor, then points standard output at
standard error. The saved descriptor does not pass through exec to the managed
process. Thus, a program that prints cannot write the result of the session.

Next, `SessionChannel::allocate` makes a fresh temporary directory and channel
path under `--exit-dir`, or under `TMPDIR` when that option is absent.
It keeps an open directory descriptor for the later read.
Allocation makes no result file. The channel belongs to this launch alone.

Only now does `run` write the script's output and the routing notice.

Excerpt from `crates/ravel/src/run.rs`: the routing notice. A `--json`
session keeps a notice document instead and writes it after supervision.

```rust
            eprintln!(
                "ravel: starting provider {}, model {}, effort {} for kind {:?}",
                choice.command.provider, choice.command.model, effort, choice.inputs.kind
            );
```

Then `handlers.try_block_and_check()` looks for a signal one last time before
the launch. A signal here prevents the runner call.

`run` builds the argument vector from the checked command. The excerpt shows
the difference between the executable path and the original program name,
which becomes argument zero.

Excerpt from `crates/ravel/src/run.rs`: the argument vector uses the
resolved path and each argument that the configuration script supplied.

```rust
        let argv = Argv::new(
            OsString::from(&choice.executable.path),
            choice.command.args.iter().map(OsString::from).collect(),
        )
        .with_arg0(OsString::from(&choice.executable.program));
```

The vector starts with `fake-agent`, then `short` and `Show the parts of Ravel.`. Ravel does no shell
expansion or word splitting. The fake's shebang selects its shell interpreter,
as chapter 3 explains.

Excerpt from `crates/ravel/src/run.rs`: the environment of the managed
process. The first path names the Rhai skill directories. The second names
the record of the skills that a Lua script chose.

```rust
        let directories = setup.skill_directories.as_ref();
        let delivery = choice
            .delivery
            .as_ref()
            .map(|delivered| OsString::from(&delivered.record_path));
        let mut environment = skill_environment(directories, delivery.as_ref());
```

With Rhai, `skill_environment` can set `RAVEL_SKILL_DIRECTORIES`.
With Lua, it can set `RAVEL_SKILL_DELIVERY`. In this example both paths
are absent. The list from `scrubbed` removes both names from the inherited
environment, so the agent cannot mistake an outer session's skills for its own.

The review takes one more step. `Directories::install` in
`adapters/opencode.rs` writes the plugin to a private job directory.
It adds the settings for that job to the environment. On direct Claude
Code and Codex routes, `skills/turn_state.rs` can prepare a directory
for hooks that need to share state. A setup error here gives
`session_setup_failed`, status 5, before the runner call. A preview
does not install these files.

The `Launch` holds the argument vector, the channel, these environment
changes, the entry signal state and the escalation times. `run` calls
`keyed_launch::run_observed_with_start_check`. The runner removes the
inherited variables that name a result destination. It applies the
environment grants, then sets the new `RAVEL_EXIT_FILE` last. Thus, a nested
session gives its own child a fresh destination. The child otherwise inherits
the caller's environment and working directory.

In `crates/keyed-launch/src/run.rs`, `run_with_output` makes the process
group and spawns the command. The foreground group of a terminal is the one
process group that can read its input and receive its Ctrl-C. If Ravel's group
is in the foreground, the child takes the terminal during spawn, before exec.

After spawn, `run_with_output` calls `supervise_started`. The `Started` event records that
the spawn succeeded. It does not prove that exec succeeded. The start check of
the Ravel CLI restores its entry signal mask before supervision continues.

## Send the result

While the runner supervises it, `fake-agent` calls `ravel end-session -- "finished"`. In this second Ravel
process, `main` calls `end_session` in `crates/ravel/src/completion.rs`. That
function reads `RAVEL_EXIT_FILE` and passes the path and the result to
`publish_result`. The function name keeps the source's own word. Its action
is to send one value to the enclosing session.

`publish_result` checks the byte limit and the parent directory. Then it
writes the value into a temporary file in that directory. It adds the
completion name only after the write and flush succeed.

Excerpt from `crates/ravel/src/completion.rs`: the temporary file receives
the complete value before the completion name exists.

```rust
    let mut temporary = NamedTempFile::new_in(parent)?;
    temporary.write_all(result.as_bytes())?;
    temporary.flush()?;
```

The next operation, `fs::hard_link`, adds a name for that file. It does not
replace a name that already exists. This behaviour is the first-result rule.
Thus, the runner can observe only a complete file, never a partly written
value.

| Channel state | Effect of `end-session` |
|---|---|
| No completion name | Adds the name for the complete temporary file |
| A valid result already exists | Checks the earlier result and leaves it unchanged |
| Missing or empty inherited path, stale directory, or invalid earlier result | Reports failure |

The same code ran earlier in the session, when `fake-advisor` sent `advice`
to its own channel. Only the destination differed.

An empty string is still a sent result. Newlines and Unicode stay in the
value. A second call cannot replace the first value, but it races with the
shutdown and removal of the channel. It can therefore fail or never run.

The file operation asks for completion. It does not signal the managed group
or do the cleanup of the enclosing session. The original Ravel CLI owns those
actions.

## Finish the managed job

Meanwhile, in the original Ravel CLI, `supervise_started` calls `supervise_reported`, which calls `watch`. These
functions are in `crates/keyed-launch/src/run.rs`.

The runner calls its observer synchronously at successful spawn and at
confirmed reap. The observer must return promptly and without a panic. The
start-check callback has the same requirement, but it can return an error.

`watch` checks cancellation, the child's state and channel appearance. If the
child continues after the result appears, `watch` applies the grace, TERM and
KILL stages from [chapter 3](03-a-complete-session.md#send-the-result-and-finish-the-job).

`fake-agent` can exit before `watch` observes the file. That path needs no
escalation. `supervise_reported` checks channel appearance again when it
makes `Ended`, after the job cleanup steps. Thus, Ravel does not lose the
result when the child exits quickly.

The final group stop comes before the reap on the normal path through `watch`.

Excerpt from `crates/keyed-launch/src/run.rs`: after it observes the child's
exit, `watch` stops the group before it collects the child's exit status.

```rust
    child.bound(Instant::now() + ERROR_SETTLEMENT);
    child.kill_group();
    let reaped = child.reap();
```

The direct child's PID keeps the group's identity until the reap. The runner
uses that interval to stop descendants that stay in the group. After `watch`
returns, `supervise_reported` recovers a lent terminal and confirms whether
the group is gone. It returns an `Ended` with separate fields for the child
status, cancellation, channel appearance and group state.

The Ravel CLI needs those separate facts. A later nonzero child status does
not invalidate a sent result. A group that stays, or a failed terminal
recovery, prevents success. Descendants that leave the group stay outside
this cleanup guarantee.

On macOS, standard error can show `ravel: stop attempt` lines here. The group
stop can find only zombie members, and the system then refuses the signal. A
zombie is a process that exited but that its parent has not yet reaped.
[Chapter 3](03-a-complete-session.md#run-the-first-session) explains why these
operation reports alone do not decide success.

## Read the result

Back in `run`, `allocated.result_after(ending)` receives the `Ended` from
this channel's runner call. The association belongs to `run`: the Rust type
alone does not prove that an arbitrary `Ended` belongs to this channel.

`result_after` first checks the group and cancellation, then channel
appearance. It reads the contents only after those checks.

| Observation | What `result_after` returns |
|---|---|
| The group is still present | Error |
| The runner reports cancellation | Error |
| The runner observed no completion file | `None` |
| A valid empty completion file | `Some(String::new())` |
| A valid completion file that is not empty | `Some(result)` |

`read_result` opens the file relative to the held directory descriptor with
`openat`. A replacement of the directory pathname cannot redirect this read.
The open refuses a final symlink and cannot block on a FIFO. `read_regular`
requires a regular file, enforces the byte limit and checks UTF-8. These checks
matter because the managed process can change files.

In the example, the value is `Some("finished")`. `run` changes `None` to
`session_result_missing`, even if the child's exit status is zero.
`result_after` returns candidate text to `run`, not to the caller. Resource
cleanup and the final cancellation decision still follow.

## Complete cleanup and write the result

After the runner returns, `run` writes the runner's operation reports.
Without `--json`, each report has the form `ravel: <report>` on standard
error. With `--json`, `operationReports` belongs to the JSON routing notice,
which `run` writes now.

`run` then attempts these operations in order:

| Order | Operation | Purpose |
|---|---|---|
| 1 | `handlers.restore_entry_mask()` | Restores the entry mask while the handlers still protect the transition |
| 2 | `channel.close()` | Removes the result channel's temporary files |
| 3 | `output.restore()` | Restores the caller's standard output |
| 4 | `handlers.finalise(runner_signal)` | Joins the cancellation observations and completes the signal transitions |
| 5 | `PrivateDirectory::finish_job` | Removes or preserves temporary files for the job |
| 6 | `settle(...)` | Reports failures and decides whether the result can go to the caller |

Channel cleanup checks the directory's recorded identity before removal. It
does not remove a replacement directory. This pathname check is not an atomic
defence against concurrent changes by code of the same user. An unknown
directory identity also prevents removal. An explicit cleanup attempt disables
the destructor's later retry, even on failure. A moved directory can need
manual cleanup.

The two `demo` routes need no plugin or hook files. For the review,
`finish_job` in `job_directory.rs` removes the plugin if the job never
started or the runner confirmed that the group is gone. Otherwise it
keeps the directory and reports its path. A process could still use it.
The skill record and source copies stay in the cache for later use.

`settle` decides the end of supervision from the collected result, the
cleanup outcomes, the group state and cancellation. It reports failures,
gives cancellation priority and rejects unsuccessful cleanup. It does not do
those cleanup operations itself. On this successful path it returns
`finished` to `run`.

Excerpt from `crates/ravel/src/run.rs`: only a successful `settle` reaches
this final write and flush.

```rust
    io::stdout()
        .write_all(result.as_bytes())
        .and_then(|()| io::stdout().flush())
        .map_err(|error| failed("result_write_failed", error))?;
    Ok(())
```

`main` changes this success to status 0. Ravel writes the result unchanged
and adds no newline. A failed final write can leave only the start of the
value on standard output. The invocation then fails, so output bytes alone do
not prove success. A signal that arrives after the final cancellation decision
can still stop the Ravel CLI during output. The write is not atomic with that
decision.

To summarise the successful path: the Ravel CLI starts the worker, answers
its one harness call, checks its reply and reaps it. Then it checks the skill choice and finds the program. It makes
the result channel, writes the routing notice and launches `fake-agent`. After
the reap of `fake-agent` and the cleanup, `settle` permits the write of
`finished`.

## Follow a refusal or launch failure

You have now followed the successful path. What changes when the
configuration script refuses? Run the same example
with one changed file, and see where the path stops. The example directory
is `~/ravel-parts-refusal`. Make it and copy the three files that stay the
same:

Fragment: make the example directory and copy three files of chapter 7. This
block omits the new `config.lua`. The book checker makes its own directory
and does not run this block.

```sh
mkdir -p ~/ravel-parts-refusal/bin
cd ~/ravel-parts-refusal
cp ~/ravel-parts/settings.json .
cp ~/ravel-parts/bin/fake-advisor ~/ravel-parts/bin/fake-agent bin/
```

Then save the new `config.lua`. It prints the type of the second
argument of `demo`. It runs the adviser as before. Then it refuses with the adviser's
answer in its message. Type the commands of the complete example without
their first `$ `.

Complete example: the configuration script asks the fake harness for advice,
then refuses. The managed process does not start.

**`settings.json`**

```json
{"harnesses":{"advisor":{"program":"fake-advisor"}},"budgets":{"harnessRuns":1},"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local function demo(request, context)
    print("The selection context is " .. type(context) .. ".")
    local run = ravel.run_harness { harness = "advisor", args = ravel.array() }
    if run.status ~= "exited" or run.exitCode ~= 0 or run.result ~= "advice" then
        return ravel.refuse {
            code = "no_advice", message = "The advisor failed.",
            remedy = "Check bin/fake-advisor.",
        }
    end
    print("The advisor run ended: " .. run.status .. ", result " .. run.result .. ".")
    return ravel.refuse {
        code = "advice_too_short",
        message = 'The advisor said only "' .. run.stdout .. '".',
        remedy = "Ask the advisor for a longer answer.",
    }
end

return { contract = 1, version = "parts-refusal", kinds = { demo = demo } }
```

**`bin/fake-advisor`**

```sh
#!/bin/sh
{
  echo "advisor: parent is $(ps -o args= -p "$PPID" | cut -d ' ' -f 1-2)"
  echo "advisor: RAVEL_CONFIG_RUN is ${RAVEL_CONFIG_RUN-absent}"
} > advisor.txt
printf '%s\n' "$RAVEL_EXIT_FILE" > advisor.path
printf 'short'
ravel end-session -- "advice"
```

**`bin/fake-agent`**

```sh
#!/bin/sh
{
  echo "agent: parent is $(ps -o args= -p "$PPID" | cut -d ' ' -f 1-2)"
  echo "agent: RAVEL_CONFIG_RUN is ${RAVEL_CONFIG_RUN-absent}"
  echo "agent: argument is $1"
  echo "agent: prompt is $2"
} > agent.txt
printf '%s\n' "$RAVEL_EXIT_FILE" > agent.path
ravel end-session -- "finished"
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/* && cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind demo --config config.lua --prompt 'Show the parts of Ravel.' > result
```

**Standard output**

```text
```

**Standard error includes**

```text
config stdout: The selection context is nil.
config stdout: The advisor run ended: exited, result advice.
ravel: refused (config_refused, stage selection): the configuration script <scratch>/work/config.lua refused the selection: The advisor said only "short".
  input: --kind demo
  source: <scratch>/work/config.lua
  config code: advice_too_short
  remedy: Ask the advisor for a longer answer.
```

**Exit status**

```text
3
```

**Command**

```console
$ cat advisor.txt && test ! -e agent.txt && echo "fake-agent did not run."
$ test ! -s result && echo "The file result is empty."
$ rmdir tmp && echo "The directory tmp is empty again."
```

**Standard output**

```text
advisor: parent is ravel start-session
advisor: RAVEL_CONFIG_RUN is 1
fake-agent did not run.
The file result is empty.
The directory tmp is empty again.
```

**Exit status**

```text
0
```

Here `<scratch>/work` stands for the example's directory. In your shell, the
line shows the absolute path of your `ravel-parts-refusal` directory. The
first line confirms that `demo` received `nil` for the selection context.

Follow the refusal through the code. The steps up to the reply are the steps
of the successful path. The harness run happened, and the Ravel CLI removed its channel.
Then the path changes:

1. The worker sends the refusal map in its `selection` frame.
2. `reply_judge` calls `selection::judge`. That function finds
   `status: "refused"`, checks the three fields and returns `config_refused`
   with the script's own code `advice_too_short`.
3. `converse` returns that refusal as `Conversation::Refused`.
   `worker::supervise` still waits for the worker, reaps it and removes its
   directory. It returns the refusal together with the script's output.
4. `choose_prepared` returns the failure to `run`. `run` never reserves
   standard output, makes no managed result channel and writes no routing notice.
5. The common cleanup and `settle` run as before. With no cancellation and no
   cleanup failure, `settle` keeps the refusal, and `main` exits with status 3.

Ravel does not try another configuration script or command when selection
fails. The Rust type `Refusal` also carries worker failures and timeouts. Its
name alone does not tell you that the script
[refused](02-actors-and-words.md#evaluation-and-supervision). The `code` does.

The table locates the other forks. Its statuses describe each failure alone,
without cancellation. The [exit-status table](06-reference.md#exit-statuses)
gives their meaning to the caller.

| Problem | Code that decides | Status and point of failure |
|---|---|---|
| The configuration script file is missing, is not a regular file, or is the retired `policy.ts` | `authority::resolve` | 3, before the worker starts |
| The entry cannot be read, is not UTF-8 or passes the entry limit | `Host::read_entry` on the reader thread, then `serve` | 3, after the worker starts |
| The script fails to load or the table has an invalid field | `lua_worker/engine.rs` and `lua_worker/routes.rs`, then `choice::lua_refusal` | 3, before the program lookup |
| `load_context` refuses or gives too much data | `choice::lua_context`, `context::deliver` or the worker's checks | 3, before the route function |
| The route function returns `nil` | `lua_worker/engine.rs` reports `selection_abstained` | 3, before skill resolution |
| The script refuses the kind | `selection::judge` | 3, before skill resolution |
| A skill reference is wrong or an applied hook has no support on this route | `skills::delivery::check` | 3, after Lua worker cleanup. The `typo` and `raw` routes in chapter 4 give `skill_not_found` and `skill_hook_unsupported`. |
| Skill resolution exceeds its own time limit | `Watch::check` in `skills/watch.rs` | 124, after evaluation and before the managed launch |
| The script's output passes its limit | `worker::supervise`, with `output_limit` | 3, before the program lookup |
| The selection deadline passes | Before the `hello`, `receive_for` in `converse` times out. After it, `watch.until` in `serve` stops the wait. `worker::supervise` then uses `expired` in `worker.rs`. | 124, before the program lookup |
| The worker cannot start, has another identity or breaks the protocol | `worker::supervise`, as `worker_missing` or `worker_failed`, then `verify_hello` and `worker::broken_for` | 5, before the managed launch |
| A harness run cannot be cleaned up | `harness::execute` reports the problem. `Host::run_harness` or `Host::settle` makes `harness_cleanup_failed`. | 5, before the managed launch |
| The conversation succeeds, but worker teardown fails | `worker::supervise` | 5, before the managed launch |
| The selected program is absent | `program::resolve` | 127, before the runner call |
| The selected file cannot execute, and no other `PATH` entry can | `program::resolve` | 126, before the runner call |

The deadline covers the worker start, the read of the entry and the whole
conversation, harness runs included. A timeout can therefore occur before the
worker receives the script. It is not a decision of the script. A valid answer
of the script also cannot override an unconfirmed worker reap or a failed
directory removal.

When failures combine without cancellation, `worker::supervise` uses this
priority. The table separates the primary failure from the reports that stay
in the diagnostic.

| First condition that applies | Primary failure | Other reports |
|---|---|---|
| The script's output passes its limit | `output_limit`, status 3 | The conversation failure and the teardown problems stay |
| The conversation fails | That failure keeps its code, such as 3 for `config_refused` or 124 for `selection_timeout` | The teardown problems stay |
| The conversation succeeds, but teardown fails | `worker_failed`, status 5 | The teardown problems stay |

The program check does not guarantee that a later spawn succeeds. For
example, a script can pass the file checks but name a missing interpreter.
`run::supervision_failure` classifies such a runner error from `started` and
the OS error number. The `Started` event sets `started`.

Excerpt from `crates/ravel/src/run.rs`: `supervision_failure` chooses a
status before it makes the diagnostic.

```rust
    let exit = if started {
        EXIT_WORKER
    } else if errno == Some(libc::ENOENT) {
        127
    } else {
        126
    };
```

`EXIT_WORKER` is 5. After `Started`, a supervision error keeps that status.
Before `Started`, `ENOENT` gives 127 and another launch error gives 126. The
conversion also keeps a signal that the runner consumed, for the final
cancellation decision.

Each of these failures leaves the main closure in `run`, then reaches its
common cleanup and final decision. An allocator that fails partway through
its directory setup attempts its own cleanup before it returns the error.
`run` handles the resources that the allocator returned. Thus, even a failure
without an `Ended` value has cleanup work to complete.

## Follow cancellation

The third path is cancellation. A cancellation is an INT, TERM or HUP signal that reaches the Ravel CLI. It
can arrive during selection, during supervision or during the final cleanup.
The handlers that `handlers.begin()` installed keep the signal in the latch.
Ordinary code then attempts cleanup before the Ravel CLI propagates the
signal.

### Cancel during selection

While the worker runs, `Watch::stopped` in
`serve` looks at the latch every 50 milliseconds. When it finds a signal, it
stops the current wait with `Stop::Signal`.

If a harness run is in progress, `Host::settle` sets the run's
`StopRequest`. It waits up to 8 seconds for a report from the reader
thread. The runner tries to stop the group, reap the direct child and
confirm that the group is gone. If no report arrives in time, the Ravel
CLI cannot confirm the reap. It reports `harness_cleanup_failed`, but
cancellation still takes priority. [Chapter 9](09-jobs-signals-and-the-terminal.md#stop-the-evaluation-at-its-deadline)
explains the same wait when the evaluation deadline expires.

When the run ends and its cleanup succeeds, `serve` returns, and
`converse` retires the runtime. `worker::supervise` sends TERM to the
worker, reaps it, collects its output and removes its directory.

The conversation ended without a reply, so `supervise` first makes a
`worker_failed` refusal. Then it sees the latch, and `cancelled_by` replaces
the primary failure with `selection_cancelled`. The `worker_failed` text stays
under “original failure:”. `run` launches nothing. In its final decision,
`settle` writes that report, then returns `session_cancelled`.

The sequence shows why cancellation stops the harness run before worker teardown.

![During selection, the Lua worker requests a harness run and waits for data. The Ravel CLI starts the fake evaluation harness with its own result channel. The harness sends INT to the Ravel CLI. Ravel attempts harness group shutdown, reap and directory cleanup within the stop bound, then worker teardown and private-directory cleanup. It retains cleanup problems and reports cancellation. It launches no final managed process and returns no result to the caller.](figures/selection-cancellation.svg)

*Figure: After its cleanup attempts, Ravel launches no managed process and raises INT again. The caller receives no result.*

[Open the selection cancellation sequence at full size](figures/selection-cancellation.svg).
The figure is the direct-signal example of
[chapter 5](05-running-sessions.md#cancel-during-selection-or-supervision),
`cancel-selection`. In that example, a fake harness sends INT to its parent,
the Ravel CLI. The configuration script itself cannot send a signal. The
figure does not show keyboard delivery from a terminal.

Lua skill resolution has a separate watch in `skills/watch.rs`.
It checks the latch before its own deadline between operations.
A slow system call can delay the check. If the watch sees a signal,
`skill_resolution_cancelled` keeps the stage `skills` through `settle`.
The worker has already ended. There is no managed job to stop.

The last check before the runner call follows the routing notice. `run` calls
`handlers.try_block_and_check()` after it reserves output and makes the
channel. A signal found here prevents the runner call. The common cleanup
still closes the channel and restores output.

### Cancel during supervision

During supervision, the runner's own handlers catch INT, TERM and HUP. They
write the runner's latch. `watch` checks that latch before it accepts even a child
that has already exited. It forwards the signal to the managed group, then
escalates if needed. It keeps the first signal that it consumes through the
wait, the reap and the recovery that follow.

What happens to a result that the program already sent? Run the
`ravel-parts` example with a changed `fake-agent` to see. The example
directory is `~/ravel-parts-cancel`. Make it and copy the three files that
stay the same:

Fragment: make the example directory and copy three files of chapter 7. This
block omits the new `bin/fake-agent`. The book checker makes its own
directory and does not run this block.

```sh
mkdir -p ~/ravel-parts-cancel/bin
cd ~/ravel-parts-cancel
cp ~/ravel-parts/settings.json ~/ravel-parts/config.lua .
cp ~/ravel-parts/bin/fake-advisor bin/
```

The new `fake-agent` sends `finished`, writes a note and sends INT to its
parent, the Ravel CLI. Then it waits until Ravel stops it.

Complete example: the managed process sends `finished`, then sends INT to the
Ravel CLI. The caller receives no result.

**`settings.json`**

```json
{"harnesses":{"advisor":{"program":"fake-advisor"}},"budgets":{"harnessRuns":1},"skills":{"schemaVersion":2,"defaults":false}}
```

**`config.lua`**

```lua
local function demo(request, context)
    local run = ravel.run_harness { harness = "advisor", args = ravel.array() }
    if run.status ~= "exited" or run.exitCode ~= 0 or run.result ~= "advice" then
        return ravel.refuse {
            code = "no_advice", message = "The advisor failed.",
            remedy = "Check bin/fake-advisor.",
        }
    end
    print("The advisor run ended: " .. run.status .. ", result " .. run.result .. ".")
    return {
        program = "fake-agent", args = { run.stdout, ravel.prompt },
        provider = "local", model = "fake", effort = "none",
        reason = "Show each part of Ravel.",
    }
end

return { contract = 1, version = "parts", kinds = { demo = demo } }
```

**`bin/fake-advisor`**

```sh
#!/bin/sh
{
  echo "advisor: parent is $(ps -o args= -p "$PPID" | cut -d ' ' -f 1-2)"
  echo "advisor: RAVEL_CONFIG_RUN is ${RAVEL_CONFIG_RUN-absent}"
} > advisor.txt
printf '%s\n' "$RAVEL_EXIT_FILE" > advisor.path
printf 'short'
ravel end-session -- "advice"
```

**`bin/fake-agent`**

```sh
#!/bin/sh
ravel end-session -- "finished"
echo "agent: sent finished, then INT to $(ps -o args= -p "$PPID" | cut -d ' ' -f 1-2)" > agent.txt
kill -INT "$PPID"
while :; do sleep 1; done
```

**Command**

```console
$ mkdir -p home/.config/ravel tmp && chmod +x bin/* && cp settings.json home/.config/ravel/settings.json
$ env -i HOME="$PWD/home" TMPDIR="$PWD/tmp" PATH="$PWD/bin:$PATH" ravel start-session --kind demo --config config.lua --prompt 'Show the parts of Ravel.' > result
```

**Standard output**

```text
```

**Standard error includes**

```text
ravel: refused (session_result_invalid, stage exec): session was cancelled; no result is returned
  remedy: correct the named process or temporary-directory error and retry start-session
ravel: refused (session_cancelled, stage exec): session selected by <scratch>/work/config.lua was cancelled by SIGINT
  signal: SIGINT, re-raised once this is reported
  remedy: retry the same command if cancellation was unintended
```

**Exit status**

```text
130
```

**Command**

```console
$ cat agent.txt && test ! -s result && echo "The file result is empty."
$ rmdir tmp && echo "The directory tmp is empty again."
```

**Standard output**

```text
agent: sent finished, then INT to ravel start-session
The file result is empty.
The directory tmp is empty again.
```

**Exit status**

```text
0
```

The note shows that `fake-agent` sent `finished` before the signal. Earlier
lines of standard error show the routing notice and, on macOS, can show
`ravel: stop attempt` lines. Their process-group IDs change from run to run,
so the example does not claim them.

The status is 130, the shell status of INT. Ravel raised INT again, so the
shell reports 128 plus the signal number 2.

Follow the two refusals through the code:

1. `watch` consumed INT from the runner's latch, sent INT to the group and
   stopped the group. `Ended` carries `End::Interrupted`, and `run` keeps the
   signal as `runner_signal`.
2. `result_after` found the cancellation in `Ended` and returned an error
   before it read the file. `run` made that error `session_result_invalid`.
   That is the first refusal.
3. `Handlers::finalise` chose INT as the cancellation observation.
4. `settle` saw a signal and an original failure. It wrote the original
   failure, then returned `session_cancelled`. That is the second refusal.
5. `main` wrote the second refusal and called `cancellation::reraise`.

Two runner outcomes carry cancellation to `run`:

| Runner returns | Where `run` gets the signal | What the value does not establish |
|---|---|---|
| `Ended` with `End::Interrupted` | The `signal` field of that end | Permission to return a result |
| `LaunchError` | `consumed_signal()`, through `supervision_failure` | Confirmed reap, group absence or an `Ended` value |

A result sent before cancellation stays only a candidate.
`SessionChannel::result_after` rejects an interrupted end, even when the file
exists. A later signal can also reach the Ravel CLI after that check.
`Handlers::finalise` collects that observation before `settle` decides the
outcome.

The sequence shows why a sent result does not override cancellation.

![The managed process sends candidate, then sends INT to the Ravel CLI. The Ravel CLI attempts group cleanup, reap, terminal recovery and temporary cleanup. Cancellation returns no result to the caller, even when cleanup fails.](figures/supervision-cancellation.svg)

*Figure: Cancellation suppresses the sent result, even when cleanup fails.*

[Open the supervision cancellation sequence at full size](figures/supervision-cancellation.svg).
The figure shows chapter 5's `cancel-session` example, whose program sends
`candidate`. The path is the same as for `finished` in this chapter. Its
cleanup arrows are attempts, not confirmation that every operation succeeds.

After the final decision, `report_failure` in `main.rs` writes the refusal and
calls `cancellation::reraise`. That function restores the default action of
the selected signal, unblocks it and raises it. If propagation fails, it
reports the problem and exits with the numeric signal status. The shell
statuses are 130 for INT, 143 for TERM and 129 for HUP. Chapter 9 explains
entry masks, terminal delivery and the limits of cleanup.

## Choose the final outcome

The successful session, the script refusal and the cancellation examples
all reach the same two functions. Every return from the main closure
in `run` reaches them, even if `handlers.begin()` fails.
Two checks precede that closure. If `reentry` or `signal_state::recorded`
fails, `run` returns the failure directly.

`Handlers::finalise` and `run::settle` make different decisions. The first
selects the cancellation observation and completes the signal transitions.
The second chooses whether cancellation, a failure or a result reaches the
caller.

`finalise` restores the entry mask while the handlers still protect the
transition. It then attempts to block the handled signals and to inspect the
signals that wait in the queue. Only after that block attempt does it consume
the late runner latch. Otherwise a signal could reach that latch between a
read and the block, and neither read would find it.

Excerpt from `crates/ravel/src/cancellation.rs`: `Handlers::finalise`
chooses the first available observation in this expression.

```rust
        let signal = front.or(outcome).or(late).or(received()).or(pending);
```

This expression gives an order of sources. It does not compare the times
when the signals arrived. The variables have these meanings:

| Expression | Observation |
|---|---|
| `front` | The latch of the Ravel CLI, before and just after the entry mask returns |
| `outcome` | The signal that the runner's end or error kept |
| `late` | The runner's latch, consumed after the final block attempt |
| `received()` | Another read of the latch of the Ravel CLI |
| `pending` | The result of `look(true)`: the latch of the Ravel CLI first, then an eligible signal in the queue |

For signals in the queue, `look` excludes the signals that the process
blocked or ignored at entry. It checks INT, TERM, then HUP. Failures of signal
operations become reports. They are not an invented cancellation, and they
do not prove that no signal exists. `finalise` returns the selected signal
and those reports to `run`.

The helper named `join_cancellation` in `run.rs` is test-only. It is not the
production decision shown above.

In the cancellation example, `outcome` held INT from `End::Interrupted`.
That observation alone is enough to select INT.

`run` gives `settle` the candidate result or the original failure, the
optional `Ended`, all cleanup outcomes and the selected signal. It orders the
cleanup outcomes as mask restoration, channel removal, output restoration,
job directory cleanup and the final signal reports. `settle` reports every cleanup error
and any group that stays. When cancellation overrides an original failure,
it reports that failure too.

The activity shows which outcome wins when several observations compete.

![After the first cleanup steps, Ravel takes the signal, then cleans up the job directory. It reports an original failure only when a signal overrides it, then each cleanup error and a group that survives. A cancelled skill resolution keeps its own refusal. Otherwise Ravel checks for a signal, an original failure, a cleanup error and a group that survives, in that order. Only success permits the result write and flush.](figures/outcome-precedence.svg)

*Figure: Report order and outcome priority are separate. Only a pass of every decision reaches the result write.*

[Open the final-outcome activity at full size](figures/outcome-precedence.svg).
The figure separates report order from outcome priority after the required
cleanup attempts. The signal step shows the priority of sources. In `run`,
the signal check precedes cleanup of the job directory.

If skill resolution already returned a refusal with a signal, `settle`
keeps that refusal. It has no separate original failure to report.
Otherwise, when a signal overrides an original failure, `settle` reports
that failure first, then cleanup errors, then any group that stays.

The primary outcome follows this order:

| First condition that applies | Decision |
|---|---|
| Skill resolution returned a refusal with a signal | Keep `skill_resolution_cancelled` and its signal. No result. |
| The final signal check found a signal | `session_cancelled` and the selected signal. No result. |
| The original operation failed | Keep that failure and its status |
| Otherwise, a cleanup failed | The first cleanup error, status 5 |
| Otherwise, an `Ended` reports a group that stays | `process_group_survived`, status 5 |
| None of these conditions applies | Return the candidate result to `run` for output |

Excerpt from `crates/ravel/src/run.rs`: after its cancellation branch,
`settle` keeps an original error before it selects a cleanup error.

```rust
    let result = result?;
    if let Some(error) = cleanups.into_iter().find_map(Result::err) {
        return Err(error.into());
    }
```

For example, `session_result_missing` plus a channel cleanup error keeps
status 1 and reports the cleanup problem. If INT also reaches the final
decision, cancellation wins and both failures stay as diagnostics. When an
`Ended` reports a group that stays, `result_after` fails first. Thus, the
original failure is already `session_result_invalid`. The final group branch
in `settle` still prevents success independently.

Only a successful `settle` reaches the result write. A write or flush failure
then gives `result_write_failed`, status 5. A later signal can still stop the
Ravel CLI during output, and a failed write can leave a partial value. The
[caller accepts a result only after success](05-running-sessions.md#accept-a-result-only-after-success).
The final decision and the output write are not one atomic operation.

## Find where a change belongs

You now know the order of the path. Which file do you open for a change? The
table names the first file for frequent changes. Short source paths
start in `crates/ravel/src/`. Each row also names the
neighbour that the change can affect.

| Change | Start in | Check also |
|---|---|---|
| A new route or a new refusal of the owner | The configuration script | Nothing in Ravel |
| A Lua host capability | `lua_worker/ravel.rs` and `config_worker/host.rs` | The limits and `configuration-evaluation.md`. Check the Rhai bridge if you change a shared call. |
| A Lua route field | `lua_worker/routes.rs` and `selection.rs` | `lua_worker/engine.rs`, `skills/inspect.rs` and `preview.rs` |
| The code or status of a Lua script failure | `lua_refusal` in `choice.rs` | The worker's failure and the exit statuses in chapter 6 |
| The program arguments for a harness | `adapters.rs` | The decision call in `lua_worker/decide.rs` and the final command in `selection.rs` |
| Project trust or skill priority | `authority.rs` and `skills/delivery.rs` | `skills/catalog.rs` and static inspection |
| A hook event | `skills/native.rs` and `skills/hook.rs` | `skills/turn_state.rs`, `adapters/events.mjs` and the checks in `skills/delivery.rs` |
| The deadline, the output limit or worker teardown | `worker::supervise` in `worker.rs` | `Watch` in `config_worker/serve.rs` |
| A harness run | `harness::execute` in `config_worker/harness.rs` | `Host::run_harness` and `Host::settle` in `config_worker/host.rs` |
| The order of failures and cancellation | `settle` in `run.rs` | `Handlers::finalise` in `cancellation.rs` |
| Process groups, escalation or the terminal | `crates/keyed-launch/src/run.rs` | Chapter 9 |

Suppose that you change how Ravel stores a sent result, and the behaviour of
the Ravel CLI stays the same. Start with `crates/ravel/src/completion.rs`. It owns
allocation, the first complete value, checked reads and explicit channel
removal. A change there also needs checks at its three consumers: the runner,
`run` and `harness::execute`.

| Code to inspect | Property that the change keeps |
|---|---|
| `publish_result` and `SessionChannel` in `completion.rs` | Ravel keeps the first complete value, empty differs from absent, and UTF-8 text stays unchanged |
| `Channel::appeared` in `crates/keyed-launch/src/channel.rs` | Appearance alone tells the runner when to start completion, without a read of the contents |
| `Launch.channel`, `CapturedLaunch.channel` and `Ended` in the runner | Each launch uses its own channel and reports job state separately from appearance |
| `run` in `crates/ravel/src/run.rs` | A fresh session-result context, the inherited `RAVEL_EXIT_FILE` path, for each launch. Also a channel and an `Ended` from the same launch, explicit cleanup and the final priority |
| `harness::execute` in `crates/ravel/src/config_worker/harness.rs` | A harness run's result goes to the script as `run.result`, and a group that stays gives no result |

The completion name now appears only after the complete write. A new
mechanism that shows a partly written value would break that agreement with
the runner. Empty results also need a positive completion event, because zero
bytes do not mean that no result exists.

`SessionChannel::result_after` accepts an `Ended` reference. Its type cannot
establish that this end belongs to this channel. `run` and `harness::execute`
each establish the association. Each passes its own channel to the runner,
then passes that runner's end to `result_after`. A storage change keeps this
association as well as the file contents.

For this change, exercise the result channel with empty, multiline and
Unicode values, repeated sends, invalid files and nested sessions. Then
exercise cancellation after a sent result, as in `ravel-parts-cancel`. Also
exercise a result failure plus a cleanup failure, and cancellation plus a
cleanup failure. A status check alone cannot show that the original failure
and every cleanup report stayed.

The configuration script's choice of program does not depend on how Ravel
stores a result. Its behaviour can stay unchanged for this change. The code
boundaries above tell you where to inspect and test a change. They do not
give a supported public component interface.
