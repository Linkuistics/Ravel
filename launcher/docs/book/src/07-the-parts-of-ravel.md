# The parts of Ravel

Do you want to change Ravel, or find the part that caused a failure? Then you
need to know where the source of each part of Ravel is, and why each part is separate.
This chapter gives you that information. It starts with one session, one run of
`ravel start-session`, that makes each part visible in its output. Then it names the parts, gives their source
locations and explains how they work together.

In [chapter 3](03-a-complete-session.md#run-the-first-session) you ran the
first session in `~/ravel-first-session`. Its configuration script selected
`fake-agent`, and the caller, the program or person that ran Ravel, received
`finished`. You saw the routing notice and the result.

Now suppose that the script needs advice before it can choose the arguments.
We will keep the Lua entry for the kind `demo`, the caller's name for the sort of
session, and add a second fake program.
One fake gives advice to the script. The other sends the result to the caller.
Both record their parent and the path where they send a result.

These are the words that this chapter uses. Each row gives the value that the
word has in the example of this chapter.

<!-- tc: depart synonym-rotation because launch names the runner's launch of a job, while start names other process creation -->

| Word | What it names | In the example |
|---|---|---|
| [Ravel CLI](02-actors-and-words.md#evaluation-and-supervision) | The `ravel` command-line program. It checks the request, runs the programs and decides the outcome. | The process `ravel start-session --kind demo …` |
| [Configuration script](02-actors-and-words.md#caller-and-owner) | The Lua file of the owner, the person who controls the configuration. It selects a program or refuses. | `config.lua` |
| [Lua worker](02-actors-and-words.md#evaluation-and-supervision) | A second copy of the `ravel` executable that evaluates the configuration script | It calls `demo` in `config.lua` |
| [Host capability](02-actors-and-words.md#evaluation-and-supervision) | An operation that the script asks the Ravel CLI to do, because the worker cannot do it | `ravel.run_harness` |
| [Host bridge](#the-host-bridge-carries-each-request-to-the-ravel-cli) | The code on both sides of the worker's private socket. It carries each request of the script to the Ravel CLI and returns the answer. | It carries the call `ravel.run_harness` |
| [Reader thread](#the-host-bridge-carries-each-request-to-the-ravel-cli) | The thread of the Ravel CLI that does every file read and every harness run during evaluation | It reads `config.lua` and runs `fake-advisor` |
| [Harness run](02-actors-and-words.md#evaluation-and-supervision) | One run of a program from the `harnesses` settings, during evaluation. Its output returns to the script. | `fake-advisor`, which prints `short` |
| [Managed process](02-actors-and-words.md#the-managed-process-and-its-result) | The program that the script selects. It does the caller's work. | `fake-agent` |
| [Result channel](02-actors-and-words.md#the-managed-process-and-its-result) | A private temporary directory with one path for a result file. The path goes to a program in `RAVEL_EXIT_FILE`. | One for `fake-advisor`, one for `fake-agent` |
| <!-- tc: depart synonym-rotation because launch names process creation, while start also names the beginning of a step or of a program --> [Runner](02-actors-and-words.md#evaluation-and-supervision) | The Rust library code in the Ravel CLI that launches and supervises a job | It runs both fakes |

## Watch the parts in one session

The example of this chapter is `ravel-parts`. Its directory is
`~/ravel-parts`. It has the same shape as the first session of chapter 3. It
uses settings that name one harness, and adds the fake harness itself. A
**harness** is an agent program, such as OpenCode, in which an LLM works.

When you finish the steps, the directory holds these paths:

```text
~/ravel-parts/
├── settings.json       you save it
├── config.lua         you save it
├── bin/                you make it
│   ├── fake-advisor    you save it
│   └── fake-agent      you save it
├── home/               the first command makes it
├── tmp/                the first command makes it
└── …                   the fakes and the command write five files
```

Use a directory with no `.ravel` in it or above it. Even with `--config`,
Ravel checks each such directory against the private home's trusted roots.
This example trusts none.

The process view separates the harness run from the managed process. Each uses its own result channel.

![The Ravel CLI starts and reaps the Lua worker, supervises fake-advisor during selection, then launches fake-agent after worker cleanup. The harness run and managed process use separate result channels.](figures/session-authority.svg)

*Figure: The Ravel CLI starts all three processes. The worker has no result channel, and the two channels exist at different stages.*

[Open the process authority view at full size](figures/session-authority.svg).

Each path has one purpose:

| Path | Who makes it | Purpose |
|---|---|---|
| `settings.json` | You | Names the harness entry `advisor`, permits one harness run and excludes installed skill sources. The first command copies it into the private home. |
| `config.lua` | You | Asks the harness run for advice. Then it selects `fake-agent` and passes the advice and the prompt as separate arguments. |
| `bin/fake-advisor` | You | The fake harness. It writes `advisor.txt` and `advisor.path`, prints `short` and sends the result `advice`. |
| `bin/fake-agent` | You | The fake agent. It writes `agent.txt` and `agent.path`, then sends the result `finished`. |
| `home/` | The first command | An empty home directory. The first command puts the settings file at `home/.config/ravel/settings.json`. |
| `tmp/` | The first command | A private temporary directory. Ravel makes each result channel here. |
| `result` | The second command | The standard output of `ravel start-session`, which is the result of the session |

Do these steps in the shell where `ravel --version` succeeded in chapter 3:

1. Make the example directory and its `bin` subdirectory. The fragment after
   these steps gives this command and the next.
2. `cd` into the example directory.
3. Save the four files of the complete example at their labelled paths.
4. Type each command of the complete example without its first `$ `.
5. Compare the output and the exit status with the example.

Fragment: make the example directory and `cd` into it. This block omits the
four files. The book checker makes its own directory for each example and does
not run this block.

```sh
mkdir -p ~/ravel-parts/bin
cd ~/ravel-parts
```

In `config.lua`, the function `demo` asks for advice. The adviser needs
no arguments. Why does the call use `args = ravel.array()`?
An empty Lua table `{}` has no keys to tell an array from an object.
The worker converts the whole `ravel.run_harness` request to JSON before
it checks `args`. At that point it needs the array mark to produce `[]`.

A **route** is what the script gives a kind. A command route names a
program and its arguments. For a command route, the worker converts `args` separately. It already
knows that the field holds an array, so it accepts `args = {}` there.

The function checks the exit status and the result before it uses
the output. The marker `ravel.prompt` reserves the next argument for
the prompt that the agent receives.

Complete example. Ask a fake harness for advice, then select a fake agent.
Both fakes record their parent process.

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
config stdout: The advisor run ended: exited, result advice.
ravel: starting provider local, model fake, effort none for kind "demo"
```

**Exit status**

```text
0
```

**Command**

```console
$ cat advisor.txt agent.txt && cat result && printf '\n'
$ test "$(cat advisor.path)" != "$(cat agent.path)" && echo "The two result paths differ."
$ rmdir tmp && echo "The directory tmp is empty again."
```

**Standard output**

```text
advisor: parent is ravel start-session
advisor: RAVEL_CONFIG_RUN is 1
agent: parent is ravel start-session
agent: RAVEL_CONFIG_RUN is absent
agent: argument is short
agent: prompt is Show the parts of Ravel.
finished
The two result paths differ.
The directory tmp is empty again.
```

**Exit status**

```text
0
```

The first command block copies `settings.json` into the private home, because
Ravel reads settings only from `$HOME/.config/ravel/settings.json`. Its second line
puts the standard output of `ravel start-session` in the file `result`. The next
block can then show the result beside the other files.

On macOS, standard error can also show `ravel: stop attempt`
lines. [Chapter 3](03-a-complete-session.md#run-the-first-session) explains
these operation reports.

The second command block checks what the session left. `ps -o args=`
prints the arguments of a process, and `$PPID` is the process ID of the fake's
parent. `cut` keeps the first two words. `rmdir` removes a directory only when
it is empty, so its success shows that Ravel removed both result channels.

Each line of the output comes from one part of Ravel:

| Output | What it shows | Part of Ravel |
|---|---|---|
| `config stdout: The advisor run ended: exited, result advice.` | The script ran, called a host capability and received the run as data. Ravel shows the script's `print` output on its own standard error. | The Lua worker and the host bridge |
| `advisor: parent is ravel start-session` | The Ravel CLI started the harness run. The worker asked for the run but did not start it. | The host bridge and the runner |
| `advisor: RAVEL_CONFIG_RUN is 1` | A harness run receives a marker. A `start-session` inside the run would refuse. | The harness-run code of the Ravel CLI |
| `ravel: starting provider local, …` | The Ravel CLI checked the route that the script chose and wrote the routing notice, after the worker ended | The Ravel CLI |
| `agent: parent is ravel start-session` | The Ravel CLI launched the managed process too | The runner |
| `agent: RAVEL_CONFIG_RUN is absent` | The managed process receives no marker, so it can start a nested session | The Ravel CLI |
| `agent: argument is short` | The advice went from the harness run, through the script, into the arguments of the managed process | The host bridge and the Ravel CLI |
| `agent: prompt is Show the parts of Ravel.` | The caller's prompt reached the fake as one argument after `short`. | The Ravel CLI |
| `finished` | The result of the managed process reached the caller after cleanup | The result channel |
| `The two result paths differ.` | Each program received its own result channel | The result channel |
| `The directory tmp is empty again.` | Ravel removed both result channels | The result channel and the Ravel CLI |

The Ravel CLI started `fake-advisor` and launched `fake-agent`. The Lua
worker made neither process. It asked the Ravel CLI to run the adviser. The rest of
this chapter explains each part and why it is separate.

## Find each part in the source

In the example, both `ravel start-session` and `ravel end-session` use
the same executable. The **launcher** is the component of the Ravel product
that supplies that executable. Its directory, `launcher/`, holds the
Rust code in `crates/`, this book in `docs/` and release tools in `scripts/`.
The **looper** is another component of the same product. It supplies
`grove` and `grove-llm` from `looper/`.

The Cargo workspace in `launcher/` contains two Rust
packages, `ravel` and `keyed-launch`. The runner is library code
inside the Ravel CLI. The Lua worker runs in a separate process even
though it belongs to the same package as the Ravel CLI.

The table shows where each part runs. Paths in this chapter start in `launcher/`.

| Part | Source location | Where it runs | In the example |
|---|---|---|---|
| Ravel CLI | `crates/ravel/src/main.rs`, `run.rs`, `choice.rs` and the other modules of the executable | The `ravel start-session` process | Checks the request, writes the routing notice and returns `finished` |
| Language registry | `crates/ravel/src/languages.rs` | In both copies of `ravel` | Pairs the Lua entry with its evaluator and worker role |
| Lua worker | `crates/ravel/src/lua_worker/`, especially `role.rs`, `engine.rs`, `routes.rs` and `ravel.rs` | A second `ravel` process, during evaluation only | Calls `demo`, which requests the `advisor` run |
| Rhai worker for the 2.x transition | `crates/ravel/src/rhai_worker/`, especially `choose.rs`, `role.rs`, `engine.rs` and `bridge.rs` | The alternative worker for a Rhai entry | No Rhai code evaluates this script |
| Host bridge, Ravel CLI side | `crates/ravel/src/config_worker/front.rs`, `serve.rs`, `host.rs`, `reader.rs` and `harness.rs` | Inside the Ravel CLI, during evaluation only | Receives the request for the `advisor` run and starts it |
| Skill selection and delivery | `crates/ravel/src/skills/catalog.rs`, `delivery.rs` and `native.rs` | In the Ravel CLI after Lua evaluation | No skill to deliver |
| Command and harness arguments | `crates/ravel/src/selection.rs`, `adapters.rs` and `adapters/opencode.rs` | In the Ravel CLI | A command route places the prompt directly. It uses no harness adapter, the code that builds the arguments for one harness. |
| Runner | `crates/keyed-launch/src/` | Inside the Ravel CLI | Runs `fake-advisor`, then `fake-agent` |
| Result channel | `crates/ravel/src/completion.rs`, exported by `crates/ravel/src/lib.rs` | Inside the Ravel CLI and inside each `ravel end-session` process | Carries `advice` to the script and `finished` to the caller |

The figure shows that the runner runs inside the process of the Ravel CLI, while
the worker is a separate process. The dashed outline is the Ravel CLI process.

![Source responsibilities: crates/ravel checks the request, serves host calls through its reader thread and runtime, captures skills and decides the final outcome. The runner from crates/keyed-launch runs inside the process of the Ravel CLI and supervises each evaluation harness run. A separate Lua worker of the same binary evaluates the configuration script and requests host capabilities, and Ravel captures skills after its cleanup. A Rhai entry uses a Rhai worker instead, and Ravel captures skills before that worker starts. Harness-run data returns to the configuration script. Every host call and worker cleanup ends before the runner launches the final managed process.](figures/source-components.svg)

*Figure: The managed launch waits until every host call and the worker cleanup end.*

[Open the source-responsibility view at full size](figures/source-components.svg).

The runner is library code, not a service. `ravel end-session` is another run
of the same `ravel` executable. It is not a request to a daemon that stays
alive. [Chapter 2](02-actors-and-words.md#the-managed-process-and-its-result)
shows the same processes in its process-and-authority figure.

## The Ravel CLI coordinates the session

The Ravel CLI is the only part that knows every condition for a successful
session. It connects the configuration script's choice to the supervision of
the job, and it decides what the caller receives.

`main` in `crates/ravel/src/main.rs` chooses the work of the process. First it
uses `languages.rs` to check the name in `argv[0]`. For example,
`ravel-rhai-config-worker` starts the Rhai worker and
`ravel-lua-config-worker` starts the Lua worker. Each evaluates the
owner's script in a separate process. For an ordinary invocation, `main`
reads the command line.

| Verb | Function that `main` calls | What it does |
|---|---|---|
| `start-session` | `run::run` in `crates/ravel/src/run.rs` | Routes the request and supervises one session |
| `end-session RESULT` | `end_session` in `crates/ravel/src/completion.rs` | Sends one result to the enclosing session |
| `inspect-config` | `skills::inspect::run` | Loads a Lua script and lists its routes and skills. It leaves route functions unevaluated. |
| `preview-session` | `preview::run` | Evaluates a Lua request and shows what the agent would receive. Evaluation can run a harness and use your subscription. The selected program does not start. |
| `skills resolve` | `skills::command::run` | Captures sources for Rhai directory delivery and prints the discovery instructions |
| `skills hook` | `skills::hook::run` | Runs handlers for an event. The harness calls this command through the code that Ravel supplies for that harness. |

Follow `start-session` with the Lua script in this example.

| Step | What the Ravel CLI does | Where | In the example |
|---|---|---|---|
| 1 | Refuses a new session inside a harness run | `run::reentry` | The caller has no `RAVEL_CONFIG_RUN` marker |
| 2 | Finds the script and checks settings, project trust and caller inputs | `choice::prepare` | Finds `config.lua` and reads `home/.config/ravel/settings.json` |
| 3 | Starts the Lua worker, answers its calls and checks the reply | `choice::evaluate_and_resolve_lua` and `config_worker/front.rs` | Runs `fake-advisor` and receives the choice of `fake-agent` |
| 4 | Reaps the worker and removes its directory | `worker::supervise` | The script can no longer ask for a run |
| 5 | Checks the skill selection, completes the arguments and finds the executable | `skills::delivery::deliver`, `selection::judge` and `program::resolve` | Finds `bin/fake-agent` with arguments `short` and the prompt |
| 6 | Reserves standard output, makes the result channel, writes the routing notice and launches the job | `run::run` | Gives `fake-agent` a fresh `RAVEL_EXIT_FILE` |
| 7 | Checks the result and cleanup, decides the outcome and writes the result | `run::run` | Writes `finished` and exits with status 0 |

If step 5 fails, the caller can still see `advisor.txt`. The earlier
run already took place. The failure prevents the launch of `fake-agent`.

The worker does not receive the caller's environment, terminal or standard
output. The Ravel CLI holds them while the worker runs. It reserves standard output for the result.
The output of the managed process and the diagnostics of Ravel go to standard
error. Thus, a configuration script cannot write the result of the session.
In the example, the script's `print` output appears on standard error with the
prefix `config stdout:`.

The `ravel` package has a library target and an executable target. The library
exports `SessionChannel`, `publish_result`, `end_session` and the result
constants. The executable uses this library and `keyed-launch`. This division
lets the result-channel tests use a channel with the runner, with no
configuration script.

Neither the worker nor the runner knows every condition for success. A parent
**reaps** a child when it collects the exit status of that child. For
example, the runner can report a reaped child while the Ravel CLI still has a
temporary directory to remove. Thus, a change to the final output or to the
order of failures belongs in the coordination code of the Ravel CLI, mainly in
`run.rs`.

The table names the one part that makes each decision:

| Decision | Who decides | What crosses the boundary | In the example |
|---|---|---|---|
| Which program to select | Configuration script | A command or a [refusal](02-actors-and-words.md#evaluation-and-supervision) | `fake-agent` with `short` and the prompt |
| Whether the script's reply is valid | Ravel CLI | A checked command, or no launch | The reply has every required field |
| How to launch and stop a job | Runner | Launch options from the Ravel CLI | Two jobs, each with its own channel |
| Whether to return the result | Ravel CLI | Job observations and cleanup reports | Both jobs ended, and cleanup succeeded |
| What the result means | Caller | The result, unchanged | `finished` |

## The Lua worker evaluates the script in its own process

Why does Ravel run the configuration script in a separate process? Because the
Ravel CLI must be able to stop the script, report its failure and stop its
harness runs, whatever the script does. The decision record “Configuration evaluation precedes the launch”
gives the reasons. Its file in the repository is
`docs/adr/configuration-evaluation-precedes-the-launch.md`. The table restates
the reasons in your terms:

| Problem that a thread inside the Ravel CLI would have | What the separate process gives |
|---|---|
| A Lua instruction check cannot interrupt a long native call, such as a pattern search in `string.find`. | The Ravel CLI can signal the worker at the deadline. A kernel stall can still delay exit. |
| A stack overflow in the script could stop the supervisor itself. | The failure stays in the worker. The Ravel CLI can report the failure and prevent a launch. |
| A script that starts a harness itself could leave it alive after the script fails. | The Ravel CLI owns the harness run. It can stop that job even if the worker dies. |

The cost is a private socket and a request and reply for each operation.
The Ravel CLI also has to start, monitor and reap the worker.

The Ravel CLI starts its own executable with `argv[0]` set to
`ravel-lua-config-worker`. On Linux it executes `/proc/self/exe`, the
image that runs now. On macOS it uses the canonical executable path.

That name selects an internal role. You install no file of that name.
`crates/ravel/src/lua_worker/front.rs` supplies the Lua details to
`config_worker/front.rs`, which prepares the launch.
`crates/ravel/src/worker.rs` supervises the process.

The table shows what the worker receives from the Ravel CLI, and what it does
not receive:

| The worker has | The worker does not have |
|---|---|
| A private empty directory with mode 0700, as its working directory | The caller's environment. Its environment is empty. |
| Standard input from `/dev/null` | `RAVEL_EXIT_FILE`, so it cannot end a session |
| A private socket at file descriptor 3 | A skill record or descriptors above 3 after exec |
| Standard output and standard error, which the Ravel CLI reads with a size limit | Lua functions for direct access to files, processes or the network |

The first message on the socket is the worker's `hello`. It holds the protocol
number 1, package version, build identity, language and versions of Lua and `mlua`.
The Rust library `mlua` connects Ravel to its embedded Lua engine. The
Ravel CLI compares these values with its own before it sends the request.

The Ravel CLI refuses a worker with a different build identity, with the code
`worker_identity_mismatch`. If Ravel cannot find
its executable or the system reports `NotFound` at startup, the code
is `worker_missing`. Other errors at the start of the worker give `worker_failed`. The identity shows that the worker
is the same build as the Ravel CLI. It does not prove that the installation
belongs to its owner.

The worker runs the script on one thread with a fixed set of engine limits.
Chapter 6 lists them. An allocator in
`crates/ravel/src/config_worker/heap.rs` counts each live byte of the worker
and limits its heap to 1 GiB.
When an allocation would pass that limit, the worker reports `memory_limit`
and exits.

After it sends its reply, the worker exits. The Ravel CLI reaps it and removes
its private directory. Only then can the Ravel CLI launch the managed process. If the reap
or the removal fails, the Ravel CLI launches nothing. Thus, no code of the configuration
script runs while the managed process runs.

In `lua_worker/role.rs`, one thread runs Lua. Another watches the socket.
When the socket closes, the second thread sets a stop flag.
Lua checks the flag between groups of instructions. The Ravel CLI
can still stop a worker that does not reach the next check.

## The host bridge carries each request to the Ravel CLI

The worker cannot read a file or start a program. So how did the example's
script run `fake-advisor`? It asked the Ravel CLI through the **host bridge**:
the code on both sides of the private socket that carries host calls and their
replies. Follow the `advisor` call:

| Order | Who acts | Where | What happens in the example |
|---|---|---|---|
| 1 | The configuration script | `config.lua` | Calls `ravel.run_harness { harness = "advisor", args = ravel.array() }` |
| 2 | The Lua worker | `lua_worker/ravel.rs` and `link.rs` | Sends a `host` frame with the call `run_harness`, then waits. The script sees an ordinary call that returns a value. |
| 3 | The Ravel CLI, runtime thread | `config_worker/serve.rs` | Receives the frame and gives the call to the reader thread. It continues to watch the deadline, cancellation, the output limit and the worker. |
| 4 | The Ravel CLI, reader thread | `config_worker/reader.rs`, `harness.rs` | Finds the program `fake-advisor` for the entry `advisor`, makes a result channel and runs the program through the runner |
| 5 | The runner | `crates/keyed-launch/src/run.rs`, `run_captured` | Supervises `fake-advisor` in a new POSIX session, captures its output and stops its process group after it exits |
| 6 | The Ravel CLI | `config_worker/harness.rs`, `host.rs` | Removes the run's result channel and sends a `reply` frame with the run's map |
| 7 | The Lua worker | `lua_worker/ravel.rs` | Gives the map to the script. `run.stdout` is `short`, and `run.result` is `advice`. |

Step 5 uses two job-control words. A **process group** is a set of processes
that one signal can reach together. A **POSIX session** is a set of process
groups that can share one controlling terminal. A new POSIX session has no
terminal. [Chapter 9](09-jobs-signals-and-the-terminal.md#each-program-runs-as-a-job)
explains both.

The sequence shows the two threads of the Ravel CLI separately. The runtime thread can watch the worker while the reader thread waits for the harness run.

![The worker sends a host frame to the runtime thread. The reader thread resolves the harness and asks the runner to supervise it. After group cleanup and channel removal, the runtime returns the run map to the worker.](figures/host-bridge.svg)

*Figure: The reply reaches the worker only after the runner reaps the run and the reader thread removes the run's result channel.*

[Open the host bridge sequence at full size](figures/host-bridge.svg).

Why separate these two threads? The Ravel CLI
serves the socket from a Tokio runtime on one thread. Tokio is the Rust library
for asynchronous input and output. That runtime thread never waits for a file
or a program. A separate **reader thread** does all the file work and every
harness run.

Thus, a slow read or a long harness run never stops the code that watches the
deadline and cancellation. The reader is a plain thread, not a task that
`spawn_blocking` starts. Tokio cannot stop such a task while it runs. Also, the
end of a runtime waits for each such task.

Each message on the socket is one frame: a length, then a JSON document. The
module comment of `crates/ravel/src/config_worker/mod.rs` lists every frame and
its fields:

| Frame | From | What it carries | In the example |
|---|---|---|---|
| `hello` | Worker | Its identity | Sent first |
| `evaluate` | Ravel CLI | The entry's source, the request and the limits | The source of `config.lua` |
| `host` | Worker | One host call and where the script made it | The `advisor` run |
| `reply` | Ravel CLI | The value of that call, or an error that the script can catch | The run's map |
| `context` | Worker | What `load_context` returned | Not sent: the script has no `load_context` |
| `delivered` | Ravel CLI | The selection context for a route function | Not sent |
| `selection` | Worker | The script's `version` and the route or refusal | `parts` and the route to `fake-agent` |
| `failure` | Worker | A failure of the script, with its location | Not sent |

The Ravel CLI reads the entry file itself and sends its source in the
`evaluate` frame. When Lua needs another module,
`require` also asks the Ravel CLI for the source.

| Host call | Lua interface | What the Ravel CLI does |
|---|---|---|
| `read_text`, `read_json` | `ravel.read_text`, `ravel.read_json` | Reads and measures a file within the limits of the settings |
| `import` | `require` | Resolves and reads a module |
| `env` | `ravel.env` | Reads a variable that the settings grant |
| `harnesses` | `ravel.harnesses` | Reports the harness entries and whether each program is available |
| `remaining` | `ravel.remaining` | Reports the time and budgets left |
| `run_harness` | `ravel.run_harness` | Runs a harness and returns its data |

The script waits for each reply. On the successful path the worker
sends its `selection` frame only after the last host call ends.

If the script
asks a model for advice, the harness uses its own service connection.
Ravel needs no model credential.

## The configuration script defines the interface

The Lua file returns a table. In chapter 3, the value of `kinds.demo`
was the command itself. Here it is a function. Both paths give Ravel
a program and a list of arguments.

| Part of `config.lua` | Who uses it | Effect in this example |
|---|---|---|
| `contract = 1` | `lua_worker/routes.rs` | Checks which table shape the script uses |
| `version = "parts"` | The worker and the Ravel CLI | Identifies this script in the JSON routing notice |
| `kinds = { demo = demo }` | `lua_worker/engine.rs` | Calls the function on the right for the kind on the left |
| `run.stdout` | The function `demo` | Gives the first argument its value, `short` |
| `ravel.prompt` | `selection.rs` | Puts the prepared prompt in the second argument. Here it is the caller's prompt, because Ravel delivers no skill. |

For a different choice of program, edit `config.lua`. For a change to
the host call itself, follow `run_harness` from `lua_worker/ravel.rs`
to `config_worker/host.rs`. The Rhai bridge in `rhai_worker/bridge.rs`
also uses that code.

## How the Ravel CLI delivers skills

The adviser gets no skills. Can the final agent receive instructions
that the adviser never saw? Yes. The script can use the answer to choose
which instructions to give that agent.

In [the review example in chapter 4](04-write-a-configuration-script.md#test-the-decision-and-the-review),
the same fake OpenCode program runs twice. The first run gets a question.
Its answer selects `data`, a review of changes to database rows.
The second run gets a rule for recovery and access to a database guide.

A **skill** gives an agent instructions for a task. A **hook** asks the
harness to act at a specific event, such as a new prompt.

The script **applies** the recovery skill. Ravel supplies its instructions
and delivers its prompt hook to the second run. The database guide is
**available** for the agent to consult. Its hooks stay inactive.

| Step after Lua worker cleanup | Source under `crates/ravel/src/` | Effect for `data` |
|---|---|---|
| List the skills by namespace | `skills/catalog.rs` | Finds `recovery` and `database` in the owner's `team` directory |
| Check the choice | `skills/delivery.rs`, `inherit` and `check` | Resolves `team:recovery` and `team:database`. Checks whether the route can carry the applied hook. |
| Copy and check the source | `skills/delivery.rs`, `watched` | Captures `team` once. Reads both skills again from that copy. |
| Prepare delivery | `skills/delivery.rs` and `skills/native.rs` | Saves a record with the rule, guide location and hook information |
| Build the command and prepare the job | `selection.rs`, `adapters.rs`, `adapters/opencode.rs` and `run.rs` | Gives OpenCode Mini a session agent and a private plugin. `RAVEL_SKILL_DELIVERY` names the record. |

A **harness adapter** builds the arguments and uses the facilities of
one harness. OpenCode uses a plugin. Claude Code can receive a system
file and a plugin for available skills. Codex receives a developer
message.

The fake program shows only that the launch data carries the hook. Only a test
inside the harness can show whether the hook runs and changes the outcome.
[Chapter 4](04-write-a-configuration-script.md#check-what-each-harness-can-do)
gives the limits of those tests.

A command route such as `demo` has no adapter. It can carry skill
instructions in the prepared prompt. An applied hook on this route
stops the launch because there is no way to deliver the event.
Here the script selects no skills and there are no project skills.
The prepared prompt is then the caller's original prompt, unchanged.

### Where the two languages differ

For the 2.x transition, `languages.rs` still recognises `config.rhai`.
Rhai keeps the behaviour of Ravel 2.0 until a later major release
removes it. The point at which the script gets the prompt matters when
you move a route to Lua.

| Question | Lua | Rhai |
|---|---|---|
| When does the Ravel CLI prepare skills? | After the worker exits, from its choice and the inherited project skills | Before the worker starts, in `skills/launch.rs` |
| What does the script see? | `request.originalPrompt`. The script chooses skills by identifier or bare name. | `request.originalPrompt`, the prepared `request.prompt` and `request.skills` |
| How does a program find the files? | The final job can get a delivery record in `RAVEL_SKILL_DELIVERY`. | A harness run and the final job can get the directory descriptor in `RAVEL_SKILL_DIRECTORIES`. |
| Where can a skill failure stop the session? | After an adviser run but before the final job | Before the worker or any adviser run |

### Which settings apply

Lua uses version 2 of the `skills` settings. Here `defaults` excludes
installed sources. The private home also has no owner skills.

Rhai uses version 1. An explicit empty `sources` list disables its
directory delivery.

When `$HOME/.config/ravel/` holds both `config.lua` and `config.rhai`,
Ravel does not choose between them. It refuses with `config_conflict`.
An explicit `--config` chooses one file. It leaves the settings path unchanged.

## The runner owns the local job mechanics

This chapter writes TERM and KILL without the SIG prefix.

`keyed-launch` holds the code that launches and supervises a job: the process
group, the escalation from TERM to KILL, the reap and the terminal recovery.
A **job** is the launched program and the other processes in its process
group. `Argv` holds a program and its arguments as separate words. `Launch`
adds the working directory, the environment changes, an optional completion
channel, the entry signal state and the escalation times. The runner launches the
program directly. A shell runs only when the command selects one.

The runner does not choose a program, and it gives no meaning to provider or
model labels. It does not read a result either. Its completion channel tells it
only that a file appeared. Its Rust result is `Ended`, or a `LaunchError`. It is
never the [opaque result](02-actors-and-words.md#the-managed-process-and-its-result)
that the caller receives: the one text value that a program sends and that only
the caller interprets.

The Ravel CLI uses two launch interfaces of the runner, one for each kind of
job in the example:

| Runner interface | Information or action | In the example |
|---|---|---|
| `run_observed_with_start_check` | Supervises the managed process. It reports spawn and reap. After spawn, the Ravel CLI restores its own signal mask, the set of signals that it blocks. | Runs `fake-agent` |
| `run_captured`, with `CapturedLaunch` | Supervises a harness run in a new POSIX session. It captures standard output and standard error with a limit, and it installs no signal handler. | Runs `fake-advisor` |
| `StopRequest` | A flag that the Ravel CLI sets to stop a captured job at a deadline or on cancellation | Not set: the run ended by itself |
| `Channel` | A fresh completion path. The appearance of its file starts the escalation. | One for each fake |
| `EntrySignals` | The signal state that the managed process starts with | Recorded when the Ravel CLI starts |
| `Ended` | The child status, the cause of its end, whether the file appeared, the group state and the operation reports | Two values, one for each fake |

The runner also has `run`, `run_observed` and `run_noninteractive`. The
production code of Ravel does not call them. A test of
`crates/ravel/src/cancellation.rs` calls `run_noninteractive`.

Why is the runner a separate package? You can test its job mechanics without
the Lua worker or a configuration script. Its only production dependency is
`libc`, which supplies the operating-system calls. A correction to terminal
recovery can stay inside the runner while the configuration interface stays
the same. [Chapter 9](09-jobs-signals-and-the-terminal.md) explains the
mechanics and their limits.

The Ravel CLI is the runner's consumer. It supplies the environment rules, the
completion channel and the escalation times: a 2-second grace, then up to
5 seconds after TERM. It checks `Ended.group` before it accepts a result, and it
reports the operation reports that `Ended` carries. The runner can change
process-wide signal state, and its return does not restore that state.

Ravel supports no use of its runner outside the Ravel CLI. The runner serves the Ravel CLI, which
supervises one session and then exits. Another program runs the Ravel CLI as
a child process and leaves supervision to it. The private packages do not give
a contract for a [persistent runner](01-what-ravel-is-for.md#decide-whether-ravel-fits):
a component that stays alive in its host after a managed launch ends.

## The result channel carries the value

The [result channel](02-actors-and-words.md#the-managed-process-and-its-result)
adds contents to the runner's file-appearance mechanism. In the example, Ravel
made two channels: one for `fake-advisor` and one for `fake-agent`. Each is a
`SessionChannel`. It owns a private temporary directory, the completion path
and an open directory handle for the read.

`end_session` finds the destination in `RAVEL_EXIT_FILE`. `publish_result`
writes a complete temporary file, then adds the completion name with a hard
link. A hard link cannot replace an earlier result. Thus, Ravel keeps the
first result.

The runner sees the file appear. The result-channel code reads
the contents and rejects invalid files. An empty string is a sent result. An
absent file is no result.

A harness run's result goes to the script, as `run.result`. In the example,
that is `advice`. The managed process's result goes to the caller, as the
output of `start-session`. In the example, that is `finished`.

The table shows why no part alone can decide that a session succeeded:

| Part | What it knows | What it cannot decide alone |
|---|---|---|
| `end-session` | The destination it inherited and whether the send succeeded | Whether supervision and cleanup succeeded |
| Runner | The file appeared, and the child, group and terminal observations | Whether the file holds a valid Ravel result |
| `SessionChannel` | The file contents and the `Ended` that it receives | Whether that `Ended` belongs to its own launch |
| Ravel CLI | Which channel belongs to which launch, and the other cleanup and signal reports | What the result means to the caller |

The Ravel CLI pairs each channel with its launch. The Rust type of
`SessionChannel::result_after` accepts an `Ended` from any launch. `run.rs`
gives it the outcome of the launch that received that channel. Then it closes
the channel and checks the other cleanup outcomes. A readable file alone does
not show success.

Thus, a change to result storage affects the result channel, the runner's
observation and the coordination of the Ravel CLI. It needs no change to a
configuration script. The file format stays private, so neither scripts nor
callers depend on it. [Chapter 8](08-follow-a-session-through-the-code.md)
follows this order and the failure paths.

## The program contract stays loose

The configuration script selects a program, Ravel runs it, and a program in the
session sends one value with `end-session`. Ravel expects a
[harness](02-actors-and-words.md#the-managed-process-and-its-result) in normal
use. But it needs no model-provider interface from the selected program. The
script decides whether the program receives the prompt.

For a Lua command route, `selection::judge` in
`crates/ravel/src/selection.rs` replaces each prompt marker in `args`.
`run.rs` passes those arguments to the runner. It adds no extra prompt.

In this example `fake-agent` receives `short` and the prompt.
If you remove the marker, only `short` reaches the fake.

`end_session` accepts text and uses the path that it inherited. After
successful cleanup, the Ravel CLI writes that text unchanged to standard output.

The table shows which decisions can change while the interfaces between the
parts stay the same:

| Change | Part that owns the decision | Boundary that stays the same |
|---|---|---|
| Select a different harness or an ordinary program | Configuration script | The runner still receives a program and argument words |
| Pass the prompt in a different way | Configuration script | The Lua function can still read `request.originalPrompt` |
| Give a result a new meaning | Caller | Ravel still carries one opaque value |

The program still needs to be executable. A successful session still needs a
sent result and successful cleanup. A program that exits with status 0 and no
result does not complete that contract.

## The installed executable supplies both roles

The package supplies `bin/ravel`, `bin/grove` and `bin/grove-llm`.
Only `bin/ravel` serves as the configuration worker, in its Lua or Rhai form. The Ravel CLI finds its own
executable to start the Lua worker. Thus, a symlink to `bin/ravel` uses the
same binary for both roles. Ravel does not look for the worker on `PATH`.

The `hello` of the worker holds its build identity. The Ravel CLI compares it
with its own before it sends the request. Thus, the Ravel CLI refuses a worker of
another build. The check finds a mismatch. It does not authenticate the installation
against its owner. A change to the Lua worker needs one new build of
`bin/ravel`.

The installation also has `share/ravel/examples/`, with Lua and Rhai scripts,
and `share/ravel/notices/THIRD-PARTY-NOTICES.md`, the notices of the Rust
dependencies. A Homebrew installation adds the installation record
`share/ravel/installation.json`, which names the default skill directory.
The [installed layout in chapter 6](06-reference.md#installed-layout) lists
each file, and [chapter 11](11-deliver-ravel.md) explains delivery.

To summarise the chapter: the Ravel CLI starts the worker and each harness
run, and it launches the managed process. It decides every outcome and writes
the only result. The Lua worker only computes, and it asks
the Ravel CLI for each effect through the host bridge. The runner supervises
each job inside the Ravel CLI. Each job receives its own result channel.

The example shows how two fake programs, `fake-advisor` and `fake-agent`,
work with the Ravel CLI.
It gives no guarantee that another program you supply works with Ravel.
The packages also give no contract to a program that embeds them. The
[test record in chapter 1](01-what-ravel-is-for.md#see-what-we-tested-and-what-remains-unchecked)
separates measured platforms from the others. Chapter 9 gives the process and
terminal guarantees within those limits.
