# Ravel language

Ravel runs an LLM session in an agent harness as a supervised part of another
program. It routes a caller's request through the owner's configuration and
supervises the selected process. Then it returns the result that the session
sends. These terms separate configuration authority, session authority and
the meaning that a caller gives a result.

## Language

**Caller**: The person or program that invokes Ravel and interprets the opaque
result that Ravel returns. An example is an orchestrator that runs **Harness**
sessions as steps of its own work. The caller owns its task conventions and
continuation decisions.

**Owner**: The person who controls Ravel's **Configuration** for an account.
The owner and the caller can be the same person. Their configuration and task
responsibilities stay distinct.

**Session**: One `start-session` invocation. Ravel routes a **Caller**'s
request through the **Configuration script** to one **Managed process**. Ravel
supervises that process until it reports the **Opaque result** or a failure,
after the required cleanup attempts.
_Avoid_: run, job, POSIX session

**Kind**: The **Caller**'s open token that names the sort of **Session** that
it requests. Only the **Configuration script** gives it meaning.
_Avoid_: task kind, type

**Launcher CLI**: A one-session, process-lifetime consumer that supervises a
**Managed process**, reports its **Opaque result** or failure after required
cleanup attempts, then exits.

**Persistent runner**: A separate component whose host lifetime continues after
a managed launch finishes. Its contract for a host that continues is distinct
from the **Launcher CLI**'s one-session lifetime.

**Configuration**: The **Owner**'s **Configuration script** and **Settings**
together.

**Configuration script**: The owner's executable Lua or Rhai script that has
the authority to select a command or refuse the caller's request. Its default
file is `config.lua`, or `config.rhai` for Rhai. Its author controls how it
routes requests.
_Avoid_: owner policy, policy (unqualified)

**Settings**: The **Owner**'s values in `settings.json`, such as bounds, the
harnesses, trusted project roots and environment grants. The **Configuration script** cannot change
them.
_Avoid_: owner settings

**Selection**: The stage in which the **Configuration script** chooses
what to run for a **Kind** or refuses the request.

**Selection context**: The JSON data that the selection step of the
**Configuration script** receives. It is the **Caller**'s context document, or the context that
the script's own loader assembled. Ravel measures each source that the loader
reads through a **Host capability**. It is data, never authority.
_Avoid_: policy context, context (unqualified), session context

**Refusal**: A decision not to launch. The **Configuration script** itself makes
it, or Ravel makes it when it cannot accept that script's file, behaviour or
data. It is not a failure of the **Configuration worker** or of supervision.
_Avoid_: rejection, error

**Configuration worker**: The separate process, a second copy of the `ravel`
executable, that evaluates the **Configuration script** for the **Ravel CLI**.
It only computes, and it asks the Ravel CLI for each **Host capability**. It is
not a managed process and receives no session-result context. A Lua worker and
a Rhai worker are its two forms.
_Avoid_: policy worker, Rhai worker for both forms

**Language registry**: The one table in the **Ravel CLI** that names each
configuration format: Lua, Rhai and the retired TypeScript. It is the only
place outside a language's module that names that language. A later major
removes Rhai there.

**Route**: What a Lua **Configuration script** gives one **Kind**. A harness
route names a harness entry of the **Settings**, a **Provider**, a model and an
effort, and the **Harness adapter** builds its command line. A command route
names a program and its arguments, as a Rhai selection does.
_Avoid_: selection, for the Lua value

**Harness adapter**: Ravel's code for one **Supported harness**. It builds the
launch of a harness route, delivers its skills and extracts the answer
of a **Deciding model**. A harness entry in the **Settings** names its adapter.

**Deciding model**: The model that `ravel.decide` asks to choose the **Route**
of a **Kind** from a menu that the **Owner** writes. It runs in a **Harness
run**, and it never chooses a route outside the menu.

**Host capability**: An operation that the **Configuration script** asks the
**Ravel CLI** to perform during evaluation. Examples are a measured read and a
**Harness run**. The Ravel CLI performs it and returns data to the script.
_Avoid_: host binding, SDK function

**LLM call**: A **Harness run** in which the **Configuration script** asks a model one
question and reads the answer as data. The **Harness** signs in with the
**Owner**'s own sign-in, and Ravel holds no model credential.
_Avoid_: API call, completion request, LLM endpoint

**Provider**: The owner's label for the origin of the model that the script
chooses, such as `anthropic`. Ravel reports it unchanged and never connects to it.
_Avoid_: vendor

**Model service**: The service that runs the model of a **Session** and bills
its use, through a subscription sign-in or an API account. The **Harness**
connects to it with its own sign-in or key, and the **Provider** labels it.
A harness can use several services. It runs the **Skill hooks** even when
another program makes the model request.

**Evaluation budget**: A limit that the **Owner** sets for one **Session** on
**Host capabilities**, such as the number of **Harness runs**. The
**Configuration script** cannot raise it or catch its exhaustion.
_Avoid_: quota

**Ravel CLI**: The Rust `ravel` command-line program. During
`start-session` it checks the configuration script, supervises the managed process and
chooses the final result or failure to report.
_Avoid_: front, native front

**Launcher**: The component of the Ravel product that holds the **Ravel CLI**
with its crates, documents and release tools. It is one peer of the
product's components and has no privilege over the others.
_Avoid_: Ravel, for the component

**Looper**: The component of the Ravel product that holds Grove's programs,
`grove` and `grove-llm`, with their crates, documents and release tools, in
`looper/`. It is one peer of the product's components, like the **Launcher**.
_Avoid_: Grove, for the component

**Runner**: The Rust library code in the Ravel CLI that launches and supervises
the managed job. It is not a separate service process. It is not the
undelivered **Persistent runner**.

**Managed process**: The direct child that the configuration script selects and that the
Ravel CLI supervises as a job. Its process group is the scope of job cleanup.

**Harness**: The agent program, such as OpenCode, in which an LLM
session works on the **Session**'s prompt. The **Configuration script** selects it. An
interactive harness does not end itself. Thus, the LLM sends the **Opaque
result** with `end-session`. Ravel treats the harness as any other **Managed
process**.
_Avoid_: agent runtime, test harness

**Harness run**: One execution of an owner-configured **Harness** that the
**Configuration script** requests during evaluation. The **Runner** supervises it as a
job with its own **Result channel**. It is not a **Session** and selects
nothing.
_Avoid_: nested session, sub-session

**Supported harness**: A **Harness** for which Ravel owns the **Harness
adapter** and requires the same skill behaviour as on every other supported
harness. A command route receives skills through the prompt only, with no
**Skill hook**.
_Avoid_: first-class harness

**Full skill support**: What a **Route** gives a **Skill selection** in two
conditions. Its **Harness adapter** carries every hook of every **Applied
skill**, and the harness runs hooks. Only a route to a **Supported harness**
can give it, with any **Model service** that the harness can use.

**Session-result context**: The inherited `RAVEL_EXIT_FILE` path that
identifies the ephemeral completion channel of the enclosing session. A nested
session replaces it only for that session's managed process.

**Opaque result**: The single UTF-8 argument that a program in the session
sends with `end-session`. After successful supervision and cleanup, Ravel
returns it unchanged. Only the caller assigns it meaning. An explicitly empty
result is not the same as no result.
_Avoid_: publish, publication, submit (`end-session` sends the result, and
Ravel keeps the first result that it receives)

**Result channel**: Ravel's private temporary directory and completion file
that carry the **Opaque result** for one launch. The result channel uses the
runner's completion channel, which reports only that the file appeared. Ravel
checks and reads the result.

**Harness sandbox**: The restriction that a **Harness** applies to the tools of
its agent. Examples are the `--sandbox` mode of Codex and the sandbox settings
of Claude Code. The **Configuration script** selects it through the arguments of
the harness. It is the only boundary of a **Managed process** and of a
**Harness run**, because Ravel 2.0.0 applies no confinement of its own.
_Avoid_: confinement, for anything that Ravel 2.0.0 does

## Skill delivery

**Skill source**: A local directory of skill guidance. The
**Owner** names it in the **Settings**, or a package exposes it in the
**Default skill directory**. Each **Skill namespace** of the **Owner skill
directory** and each trusted project directory `.ravel/skills` is one too. It holds the guidance with its resources. Ravel reads it
and never fetches, installs or updates it. A tool outside Ravel puts it in
place, for example as a checkout of a repository or as a Homebrew keg.

**Skill identifier**: The **Skill namespace**, a colon and the **Bare name**
of one skill, such as `superpowers:brainstorming`. No two skills share an
identifier.
_Avoid_: skill name, for the identifier

**Skill namespace**: The part of a **Skill identifier** before the colon. It
is the source ID of an installed or configured **Skill source**, or the name of
a directory in the **Owner skill directory**. For a project source it is
`project-N`. Ravel numbers the skill directories from one, from the working
directory towards the filesystem root.
_Avoid_: plugin, scope

**Bare name**: The part of a **Skill identifier** after the colon. It is the
name of the skill's file, without `.md`, or of its directory.

**Owner skill directory**: The directory `$HOME/.config/ravel/skills`, where
the **Owner** keeps their own skills for a Lua **Configuration script**. Each
directory in it is one **Skill namespace**.

**Skill selection**: The **Applied skills**, the **Available skills** and the
bare-name namespaces for one **Session**. Ravel adds inherited project
skills to those the Lua **Configuration script** selects.
_Avoid_: selection (unqualified)

**Skill hook**: An action that the metadata of a skill declares for one of
seven portable events of a **Session**. It adds context or observes. On a
question to the human and at the end of a **Turn**, it can also **Block**. Only
the hooks of an **Applied skill** run.

**Turn**: The work that follows a human prompt which the model takes
while no turn is open. The turn includes tools, work that wakes the
model when a **Delegate** finishes, further input that steers that work
and any correction after a **Block**. It ends when the work finishes
and no block holds the reply, or when the human cancels the turn.

**Block**: The outcome of a **Skill hook** that stops a question dialog or the
end of a **Turn**, and gives the model a message. Ravel lets one block of the
end act in each turn.
_Avoid_: veto, for this outcome

**Applied skill**: A skill that the **Configuration script** gives a
**Session** unconditionally. The agent follows it for the whole session, and
its **Skill hooks** run. The **Owner**'s writing rules are an example.

**Available skill**: A skill that the **Configuration script** offers a
**Session** for use that depends on the task. The agent reads it when the task
needs it.

**Default skill directory**: The directory whose entries are the installed
**Skill sources**. A Rhai **Configuration script** reads it when the
**Settings** name no `sources`, and a Lua one unless `defaults` is `false`.
Each entry name is a source ID. Homebrew formulae link their **Source aliases** into it. It belongs to one
Ravel installation, not to a `HOME`.

**Source alias**: A relative directory symlink that a package installs in
place of a **Skill source**. It names a private copy of the source in the same
package. A package manager that merges directories then never expands the
source into links to its files.

**Installation record**: The file `share/ravel/installation.json` in the
prefix of one Ravel installation. It names the **Default skill directory** of
that installation. Ravel's Homebrew formula writes it, and an installation
without it has no default skill directory.

**Skill directories**: The absolute search directories that Ravel adds to the
prompt of a Rhai **Configuration script**. They are in retained copies of the **Skill sources**. The agent finds
the applicable skills there. Ravel keeps no index of skill names or
descriptions.

**Directory descriptor**: The immutable record of one prepared set of **Skill
directories**. It holds the source provenance, the search directories and the
ordered **Mandatory guidance**. Ravel supplies its absolute path in the prompt
and in `RAVEL_SKILL_DIRECTORIES`. It grants no read access, and it gives no
authority to end a **Session**.

**Skill snapshot**: The retained, immutable copy of one whole **Skill
source**, without its `.git` and `.jj` entries. Ravel names it by the digest
of its manifest. A later edit of the source does not change it.

**Source resolution**: The capture, check and storage of each **Skill
source** and of the **Directory descriptor**. `ravel skills resolve` runs it
without a **Session** and prints the discovery instructions. It reads no skill
name.

**Mandatory guidance**: Files that the **Owner** names by their path in a
**Skill source**. The agent reads them before optional discovery and before
task actions. They are file references, not skill names.

**Original prompt**: The caller's exact prompt, in the request field
`originalPrompt`. It includes the caller's instructions that end the
**Session**.

**Prepared prompt**: The text that the **Harness** receives when a
**Session** delivers skills. It holds the **Original prompt**, intact, in a
block of its own. Under Rhai, it is the request's `prompt`, with the **Skill
directories** first. Under Lua, Ravel builds it after the **Skill selection**,
with a **Preamble** first. It gives configured content no system authority.

**Delivery record**: The immutable record of one Lua **Skill selection**, in
the skill cache. It holds the applied skill files, the catalogue of the
available skills, the bare-name map, the hooks and the **Preamble**. Ravel
names it in `RAVEL_SKILL_DELIVERY`, and a **Harness adapter** sends its parts
through the channels of its harness.

**Preamble**: Ravel's text for the agent before the caller's block. Under Lua,
the whole preamble holds the bodies of the **Applied skills**, the catalogue,
the bare-name map and the obligations. The catalogue gives each **Available
skill** as its identifier, description and file, never its body. A harness
route puts a short preamble in the prompt,
which names the **Delivery record**, because its adapter sends the whole
preamble natively.
_Avoid_: skill prompt

**Delegate**: An agent that a **Harness** creates for delegated work. Under
Rhai, it reuses the **Skill directories** and the **Directory descriptor** of
its parent. Under Lua, it receives the skills through the channel of its
harness, or the **Delivery record** that its parent forwards. Ravel
does not intercept its creation, so it can inherit the **Session-result
context** of its parent. The instructions in the prompt forbid it to use that
context. A nested **Session** is not a delegate.

## Flagged ambiguities

- **"Ravel"** alone means the product, and the **Launcher** is one of its
  components. The other entries of this glossary describe the launcher, so
  "Ravel" in them means the launcher. **Launcher CLI** means a role of the
  launcher's program, not the component.
- **"Grove"** names the method and its programs `grove` and `grove-llm`. The
  **Looper** is the component that holds those programs. The skill source
  `looper`, in `skills/looper/`, holds the core skills of the method. Say
  "the `looper` skill source" for it.
- **"Session"** alone means a Ravel **Session**. It never means a POSIX session
  (`setsid`), a login session or the LLM session in a **Harness**. Say "LLM
  session" for that. A **Managed process** stays in the **Caller**'s POSIX
  session, in a process group of its own.
- **"Context"** alone is ambiguous. Say **Session-result context** for the
  inherited `RAVEL_EXIT_FILE` path. Say **Selection context** for the data
  that the selection step receives. Say working directory for the request's
  `cwd`.
- **"Kind"** is the **Caller**'s token. Grove passes its own task kind as the
  **Kind**, but Ravel neither knows nor checks Grove's kinds.
- **"Channel"**: the result channel is Ravel's private directory and completion
  file, through which `end-session` sends the result. It uses the runner's
  completion channel, which only signals that a file appeared.
- **"Worker"** means the **Configuration worker** process, never a thread.
- **"Decision"** in the Lua specification is the value that `ravel.decide`
  returns. Say decision record for an architecture decision record.
- **"Provider"** means only the owner's label for the origin of the model.
- **"LLM call"** means a **Harness run** that asks a model a question. Ravel
  sends no request to a model service itself.
- **`config_*` diagnostic codes** name the **Configuration script**.
  The code `confinement_withdrawn` names the removed `--confine` and
  `--runtime-read` flags.
- **"Result"** means the **Opaque result**, never the **Managed process**'s
  exit status or the work a **Harness** did.
- **"Skill name"** alone is ambiguous. Say **Skill identifier** for the
  namespaced name, and **Bare name** for the part without its namespace.
  Grove's prompts name skills by their bare names.
- **"Selection"** alone names the stage, as in “during selection”.
  Name the value that the script returns. Lua gives a **Kind** a **Route**.
  A Rhai selection is the map with `status: "selected"` that `select`
  returns. A **Skill selection** specifies which skills the **Session**
  receives.
- **"Block"** alone is ambiguous. A **Block** is the outcome of a **Skill
  hook**. Say caller block for the delimited part of the **Prepared prompt**
  that holds the **Original prompt**.
- **"Prompt"** alone is ambiguous when skill delivery is enabled. Say
  **Original prompt** for the caller's bytes and **Prepared prompt** for the
  text that the harness receives. With delivery disabled, the two are equal.

## Example dialogue

Caller author: “If the managed process sends `continue`, will Ravel run
the next task?”

Ravel maintainer: “Ravel completes the cleanup of the managed job and returns
those bytes. The caller decides whether they mean another task. The
configuration script chooses the command for each request. The configuration
worker never receives the session-result context.”

Owner: “Can my configuration script ask a model which harness to use for a
task?”

Ravel maintainer: “Yes. The script makes an LLM call: a harness run of Claude
Code or Codex, which your settings name. The harness signs in with your own
sign-in, and the script reads the answer as data. Ravel never holds the
credential. The provider stays your own label.”
