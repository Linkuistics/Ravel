# Embedding Lua in Ravel: runtimes and Rust bindings — survey (a)

Leaf `lua-runtime-k18`, research-a, 2026-11-26. This survey compares the Lua
runtimes and the Rust bindings that Ravel could embed for its
[configuration script](../../CONTEXT.md). GitHub issue 6 names Lua 5.4 and
`mlua` as candidates, not choices. After the summary, the sections follow the
three consumers that the task names: `configuration-contract`, `lua-routing`
and `release`.

Today Ravel evaluates a Rhai script in a [Rhai worker](../../CONTEXT.md). The
worker is a separate process. It asks the Ravel CLI for each
[host capability](../../CONTEXT.md), and the CLI bounds its time, memory and
output. The question is which Lua runtime and binding can fill the same role,
and where each one fails. Each claim names its source and the date of that
source. "Where the search found silence" lists each question that has no
primary source.

## The answer in brief

**The fallback holds as a base, but it fails in six named places.** The
fallback is Lua 5.4 through `mlua` with vendored source. It builds for all
three release targets with Cargo and Zig alone, and it runs at the glibc 2.17
floor. Its allocations pass through the worker's counting allocator. `mlua` is
the only maintained binding with full features. But Lua 5.4 is at end of life,
and four defaults of the binding and one gap in the notices fail Ravel's
contract.

**Lua 5.5 is the current line, and it has three costs of its own.** Lua 5.5.1 was
announced on 3 August 2026. Lua.org says: "There will be no further releases of
Lua 5.4." Lua 5.5 adds `global` declarations. Inside such a declaration, a
misspelt name is a compile-time error. That is the nearest Lua analogue of the
strict mode that Ravel gives Rhai.

The line is 11 months old. Its seed function does not link at glibc 2.17
through `mlua-sys` 0.14.0. Also, the length of a table with holes can change
from one run to the next.

**LuaJIT and Luau fail the brief for different reasons.** LuaJIT has no tags to
pin, and its count hooks do not fire in compiled code. It now also accepts
syntax that standard Lua rejects. Luau has the most complete interrupt and a
real sandbox mode. But it is a dialect of Lua 5.1 with no integers. Issue 6
asks for "embedded standard Lua", and issue 5 says that the owner chose Lua
"because of its popularity as an extension and configuration language".

**An embedded runtime is not a sandbox, and the evidence is direct.** `mlua`'s
`Lua::new()` opens `io`, `os` and `require`. `load`, `loadfile` and `dofile`
remain even with no library opened, and binary chunks load by default.
`debug.sethook()` removes the host's hook. A use-after-free in the Lua 5.4
collector let its reporter run `/bin/sh` "without os.execute and io.popen"
(CVE-2021-44964).

**Only two bounds held against a script that ignores them: the counting
allocator and a kill of the worker.** With the allocator bound armed, the
worker ended with exit status 4 inside `pcall`. Every bound inside the runtime
leaked. `pcall` caught the binding's memory-limit error and the hook's error,
and the script continued. One `string.find` call ran past 30 seconds with no
hook call. So Ravel's process design applies to Lua without change, and the
worker must latch each breach.

**The default value conversion loses data in silence.** `mlua`'s serde
conversion turned `{1,2,x=3}` into `[1,2]`, and `{[1]="a",[3]="c"}` into
`["a"]`. It turned NaN and infinity into `null`. The `pairs` order changes from
one process to the next. The evidence supports a strict converter of Ravel's
own.

**The release notices need one manual addition.** With Ravel's `about.toml`,
cargo-about 0.8.4 replaces the Lua licence with a template. The template has no
"Lua.org, PUC-Rio" line. A `clarify` block restores the line. But a stale
checksum makes cargo-about drop that block and still exit 0, so a content check
must guard it.

## Method

| Component | Version examined | Released | Evidence |
|---|---|---|---|
| PUC Lua 5.4 | 5.4.9 | Announced 2026-08-25 | Tarball, manual, bugs page, local builds |
| PUC Lua 5.5 | 5.5.1 | Announced 2026-08-03 | Tarball, manual, bugs page, local builds |
| LuaJIT | 2.1.1795687819 at the tip. 2.1.1795119671 from Homebrew. 2.1.1794386141 vendored | Rolling | Source at commit, documentation, issues, local runs |
| Luau | 0.748 | 2026-11-20 | Source at tag, documentation, local builds through `mlua` |
| `mlua` and `mlua-sys` | 0.12.3 and 0.14.0 | 2026-11-22 | Source at tag `v0.12.3`, local builds |
| `lua-src` | 551.1.1 | 2026-11-22 | Crate file, build script, local builds |
| `luajit-src` | 210.7.5+63c8f1a | 2026-11-15 | Crate file, build script, local builds |
| `luau0-src` | 0.24.1+luau748 | 2026-11-22 | Crate file, build script, local builds |
| cargo-about | 0.8.4 | Ravel's checkout copy | Runs on probe projects with Ravel's configuration |

The machine was an Apple M4 Max with macOS 27.2.1. Rust 1.99.1, Zig 0.17.1 and
cargo-zigbuild 0.23.4 came from the launcher's `mise.toml`. Linux binaries ran
in the pinned `centos:7` image that `scripts/release-smoke.sh` uses.

Five research helpers gathered the evidence in parallel. Two searched the web:
one for the runtimes, one for the records of real embedders. One read the
binding sources at their release tags. Two ran experiments in scratch
projects: one on runtime behaviour through `mlua`, one on release builds. The
embedders helper also built a small C host, so the hook and memory tests ran
on a second instrument without `mlua`.

The scratch projects stayed outside the repository, and no run reached a
model. This session then repeated or read 26 load-bearing claims, and "Checks
made by this session" lists them.

Each claim carries one of five marks:

- **local**: a command on the named version.
- **source**: code at a named tag or commit.
- **doc**: vendor documentation, read on 2026-11-26.
- **report**: an issue, a pull request, an advisory, a CVE record, a release
  note or a mailing-list post.
- **inference**: reasoning, with its basis.

## Where the fallback fails

The task names the fallback to beat: "Lua 5.4 through `mlua` with vendored
source". The table names each place where it fails Ravel's contract. Each
failure has a workaround, but the workaround is Ravel's work, not a default.

| Where it fails | Evidence | Consequence for Ravel |
|---|---|---|
| Lua 5.4 receives no more fixes | "There will be no further releases of Lua 5.4" (doc, [versions page](https://www.lua.org/versions.html)). Bugs 5.5.1-5 and 5.5.1-6 exist since 5.4.0 and 5.0.0, with no 5.4 fix (doc, [bugs page](https://www.lua.org/bugs.html#5.5.1)) | A pinned 5.4.9 keeps known memory-state bugs for good |
| `Lua::new()` gives the script files and processes | It opens `io`, `os` and `package`, with `os.execute`, `os.exit` and `io.popen` (local). `StdLib::ALL_SAFE` leaves out only `debug` and FFI (source) | The contract must name its own library list |
| The base `load` accepts bytecode | `load(string.dump(f))` ran under `Lua::new()`, and `Lua::load` defaults to mode `"bt"` (local, source) | Ravel must force text mode on every load |
| An instruction hook does not bound the script | `pcall` caught the hook's error. A coroutine escaped `set_hook`. A `<close>` handler ran with hooks disabled. `string.find` ran 30 s with no hook call (local) | Only a latch in Rust and a kill of the worker bound CPU time |
| The default conversion drops data | `{1,2,x=3}` became `[1,2]`, and NaN became `null` (local). `mlua`'s own test turns `{1,2,3,key="value"}` into `[1,2,3]` (source) | Ravel needs a strict converter |
| The notices miss the Lua copyright | cargo-about wrote the MIT template with no "Lua.org, PUC-Rio" line (local) | Ravel must add a `clarify` block and check its output |

**The fallback holds in four places.** Lua 5.4.9 builds for all three release
targets with Cargo and Zig alone, and the binaries ran at glibc 2.17 (local).
Lua's allocations pass through Rust's global allocator, so the worker's
counting allocator sees them (local, source). `mlua` released three patch
versions between August and November 2026 (report). `lua-src` compiles the
lua.org sources unchanged, except for guards for WASI (local, by `diff`
against the tarballs).

**The alternative, Lua 5.5 through the same binding, fails in three places.**

- **Linking at the glibc floor.** `mlua-sys` 0.14.0 seeds Lua 5.5 with
  `libc::getrandom` on Linux. glibc added that symbol in 2.25, so the link
  fails with `undefined symbol: getrandom` (local, source). Ravel's release
  smoke already uses `getrandom` as its probe above the floor (local,
  `scripts/release-smoke.sh`). A 10-line shim through the `getrandom` system
  call linked and ran at glibc 2.17 (local).
- **Table length between runs.** In Lua 5.5.1, `#t` on one table with holes
  returned 12 on five runs and 7 on three runs, one second apart. Lua 5.4.9
  returned 7 every time (local). The 5.5 source seeds the search on purpose:
  "we use the state's seed as a source of randomness" (source, `ltable.c`).
- **Youth.** The bugs page lists 8 bugs against 5.5.0, all fixed in 5.5.1, and
  6 against 5.5.1. Two of the six have no fix yet (doc).

## `configuration-contract`

### Candidate runtimes

| Runtime | Newest version | Licence | Maintenance | Record | Fit for Ravel |
|---|---|---|---|---|---|
| PUC Lua 5.4 | 5.4.9, announced 2026-08-25 | MIT, PUC-Rio | End of life | 13 CVEs from 2020 to 2022. In OSS-Fuzz | Builds everywhere, but frozen with known bugs |
| PUC Lua 5.5 | 5.5.1, announced 2026-08-03 | MIT, PUC-Rio | Active. Point releases every few months | 14 bugs listed in 11 months. No CVE | Typo checks by declaration. Needs the seed fix on Linux |
| LuaJIT | Rolling, 2.1.1795687819 on 2026-11-26 | MIT, with the PUC-Rio and dlmalloc notices | One maintainer. No tags since July 2026 | 3 CVEs published in 2025. Embedder escapes in 2026 | Nothing to pin. Hooks miss compiled code. Lua 5.1 semantics |
| Luau | 0.748, 2026-11-20 | MIT, Roblox and PUC-Rio | Roblox. Weekly releases at 0.x | No CVE. A bounty programme | A dialect of Lua 5.1. Needs C++17 |

**PUC Lua 5.4 is frozen.** The bugs page says: "That was the last release of
Lua 5.4. Bugs reported later are most likely fixed in Lua 5.5." (doc).

The bugs page lists about 34 bugs in 5.4.0 to 5.4.8 that let a script crash
the interpreter or corrupt memory (doc). Each one
has a fix in a later 5.4 release. NVD lists 13 CVEs for Lua 5.4, the newest
published on 2022-07-01 (report).

**PUC Lua 5.5 adds the features that a strict configuration needs.** The
manual says: "Inside any global declaration, Lua works without a default: All
variables must be declared." (doc, [§2.2](https://www.lua.org/manual/5.5/manual.html#2.2)).
These local results come from Lua 5.5.1:

- `global print` followed by `prnt("hi")` fails to compile with "variable
  'prnt' not declared" (local).
- A chunk with no declaration compiles, so global names stay the default
  (local).
- `global<const> *` catches writes to globals, but not misspelt reads (local).
- The check is only syntactic: "the effect of any declaration is only
  syntactical" (doc, §3.3.7). A field read such as `cfg.naem` still gives
  `nil` (inference, from the parser).
- An assignment to a loop variable fails with "attempt to assign to const
  variable 'i'" (local). The same chunk runs on 5.4.9.

**Lua 5.5 also changes the embedding interface.** `luaL_openselectedlibs`
chooses libraries by bit, such as `LUA_IOLIBK` and `LUA_DBLIBK` (source,
`lualib.h`). `lua_newstate` takes a seed for string hashing as a third argument
(doc, §8.3). Large arrays use less memory: one million integers took 9,216 KiB
on 5.5.1 and 16,384 KiB on 5.4.9 (local).

The default `luaconf.h` sets `LUA_COMPAT_GLOBAL 1`, so `global` is not a
reserved word on a default build (source). The manual's incompatibility list
names a reserved `global`, read-only loop variables, a limit of 15 `__call`
links, and a seed argument for `lua_newstate` (doc, §8).

**LuaJIT cannot be pinned, and its hooks miss compiled code.** Mike Pall
announced rolling releases on 22 August 2023: "No release tarballs or binaries
are made available." (report, [archived post](https://web.archive.org/web/20240128052200/https://www.freelists.org/post/luajit/LuaJIT-uses-rolling-releases)).
In July 2026 he removed every git tag: "This is intentional. LuaJIT uses
rolling releases." (report, [LuaJIT#1495](https://github.com/LuaJIT/LuaJIT/issues/1495)).

The LuaJIT FAQ says of the debug hook: "this is ignored by compiled code."
(doc, [FAQ](https://luajit.org/faq.html)). With the JIT on, a count hook never
fired in a two-second loop. With `jit.off()` it fired (local).

Three more facts weigh against LuaJIT:

- A July 2026 change added `+=`, `!=`, `?:`, `continue` and `const` to the
  2.1 branch (report, commit a2ce8114f107). No build option disables this
  syntax (inference, from the patch). Lua 5.4.9 and 5.5.1 reject it (local).
- The FAQ says: "parsing, loading or running untrusted source code or bytecode
  is not considered safe." (doc).
- WezTerm left LuaJIT because it once "required that allocations from the OS
  fall within a 32-bit addressable range" (report, [wezterm#4917](https://github.com/wezterm/wezterm/issues/4917),
  2024-01-31). LuaJIT now uses 64-bit objects by default (source,
  `doc/install.html`).

**Luau has the best controls, but it is not standard Lua.** Its compatibility
page says: "Luau is based on Lua 5.1" (doc, [compatibility](https://luau.org/compatibility)).
It has no integer subtype, no `goto`, no `<close>` and no `global`
declarations. It adds type annotations, compound assignment and `continue`
(doc).

Luau's security policy says: "Any source code can not result in memory safety
errors or crashes during its compilation or execution." The same policy gives
no guarantee that a script stops (source, `SECURITY.md` at 0.748).
Luau needs a C++17 compiler, and it releases about once a week at 0.x (source,
local).

**The other runtimes have no place here.** Lua 5.3 ended with 5.3.6 in 2020,
and Lua 5.1 ended with 5.1.5 in 2012 (doc). Pluto is "A superset of Lua 5.5"
with no named users (report). Ravi's last release was in January 2023, and
piccolo "is still very experimental" (report).

### Candidate Rust bindings

| Binding | Newest | Runtimes | Maintenance | Safety record | Risk for Ravel |
|---|---|---|---|---|---|
| `mlua` | 0.12.3, 2026-11-22 | Lua 5.1 to 5.5, LuaJIT, Luau | One main maintainer. Monthly patches. A breaking minor about once a year | No advisory. Ten soundness bugs fixed in 0.12.3 | Low to medium. Each gap has a workaround |
| `mlua-sys` | 0.14.0, 2026-11-22 | The same | The same | The same | Every C rule falls on the caller |
| `rlua` | 0.20.1, 2024-07-20 | Through `mlua` 0.9 | Archived and deprecated | Old soundness bugs | High: no future |
| `hlua` | 0.4.3, 2025-09-11 | Lua 5.2 only | Maintenance releases | Open undefined behaviour on allocation failure (#133) | High |
| `tlua` | 8.0.0, 2026-03-19 | Tarantool's LuaJIT | Active | None found | Not usable outside Tarantool |
| piccolo | 0.3.3, 2024-06-16 | Its own virtual machine | Experimental. Last commit 2025-07-10 | Open panic #144 | High: sparse standard library |
| `luars` | 0.26.3, 2026-09-09 | Its own runtime for Lua 5.5 | Created in 2026 | Too young for a record | High: unproven |

**`mlua` is the only maintained choice, and one person carries it.** The only
crates.io owner of `mlua` and `mlua-sys` is `khvzak` (report). That account
wrote 306 commits in the last 12 months, and no other author wrote more than
two (report). The minor releases 0.10, 0.11 and 0.12 came in October 2024,
July 2025 and July 2026, and each one broke the interface (report).

**`mlua` says itself that it is not proven safe.** Its README says: "This
library contains a huge amount of unsafe code. There are almost certainly bugs
still lurking in this library!" (doc).

One reporter filed ten soundness bugs against `mlua` between 13 and 15
November 2026, and 0.12.3 fixes all ten (report, for example
[mlua#755](https://github.com/mlua-rs/mlua/issues/755)). Most of them need
finalisers, scoped userdata or a resume of a thread from Rust (inference). No
RustSec or GitHub advisory names any Lua binding (report, advisory database at
c9f6c91a).

**A C Lua error crosses Rust frames by `longjmp`.** `lua-src` compiles Lua as C,
and an error jumps with `_longjmp` (source, `ldo.c`). `mlua` runs each Rust
callback inside `catch_unwind`, and it raises the Lua error only after the
closure has returned (source, `src/state/util.rs`). Rust RFC 2945 says a jump
over Rust frames "must be considered undefined behavior" in general, and that
"in the current implementation of `rustc`, however, it is safe" (doc). Every
binding to C Lua relies on that behaviour (inference).

**`panic = "abort"` is a known weak point.** The maintainer wrote: "The most
reliable option for `panic=abort` is to use Lua 5.4." (report,
[mlua#628](https://github.com/mlua-rs/mlua/issues/628)). Ravel sets no `panic`
key in its manifests, so it uses unwinding (local).

**`rlua` now only wraps `mlua`.** Its README says: "rlua is now deprecated in
favour of mlua" (doc). The repository is archived, and 0.20.1 depends on
`mlua` 0.9 (report).

**Each binding vendors the Lua source in its own way.** `mlua` takes PUC Lua
from `lua-src`, which ships the lua.org files with guards for WASI as the only
change (local, by `diff`). It takes LuaJIT from `luajit-src` at one upstream
commit, and Luau from `luau0-src`, which copies a fork that the `mlua` project
keeps (source).

`rlua` inherits `mlua`'s crates. `hlua` bundles Lua 5.2.4
through `lua52-sys` (report). piccolo and `luars` are written in Rust and
contain no C source (report). Without the `vendored` feature, `mlua` looks for
a Lua library through pkg-config (source).

### The libraries that a configuration can use

**`mlua`'s "safe" means memory safety for Rust, not isolation.** These results
come from `mlua` 0.12.3 with Lua 5.4.9 and 5.5.1 (local):

| Name | `Lua::new()` | Selected libraries only | `StdLib::NONE` |
|---|---|---|---|
| `io`, `os`, `package`, `require` | Present | Absent | Absent |
| `debug` | Absent | Absent | Absent |
| `load`, `loadfile`, `dofile` | Present | Present | Present |
| `collectgarbage` | Present | Present | Present |
| `string.dump` | Present | Present | Absent, with no `string` table |

The selected set was table, string, math, UTF-8 and coroutine. Under
`StdLib::NONE`, `loadfile("/etc/hosts")` failed with "/etc/hosts:2: unexpected
symbol near '#'". So the base library still read the file (local). The base
library is always loaded, through `luaL_requiref` (source, `src/state/raw.rs`).
A safe state refuses `debug`: "The unsafe `debug` module can't be loaded using
safe `new_with`" (local).

**Real embedders keep a short list.** Each source below names what it keeps or
removes:

- **Redis** loads base, table, string, math, `cjson`, `struct`, `cmsgpack`,
  `bit`, and `os` with `clock` only. It sets `debug` to `nil` once its error
  handler exists.
  It denies `dofile`, `loadfile` and `print`, and it never opens `package`
  (source, `src/script_lua.c` at 8.12.0).
- **Factorio** removes `loadfile`, `dofile`, `coroutine`, `io` and `os` (doc,
  2.1.25).
- **Luau** removes `io` and `package`. It keeps four `os` functions, and only
  `traceback` and `info` of `debug` (doc, [sandbox](https://luau.org/sandbox)).
- **HAProxy** 3.4 added `tune.lua.openlibs`. It says that "omitting "debug"
  prevents introspection of HAProxy internals" (doc). The default is still all
  libraries.

**Four library questions have direct evidence.**

- **`debug`.** It removes the host's hook (local, two instruments). The manual
  says these functions "can compromise otherwise secure code" (doc, §6.10).
- **`load`.** Ravel disables `eval` in Rhai. The spec gives the reason: "A
  configuration script cannot run text as code, such as the answer of a model"
  (doc). Under Lua, `load` with mode `"t"` still runs
  text, so the same rule needs `load` removed or wrapped (inference).
- **`loadfile` and `dofile`.** They read files outside the measured reads of
  the Ravel CLI (local). The spec requires that the worker "reads no file"
  (doc).
- **`os.exit`.** It would end the worker with a status that the script chooses
  (inference, from E1 and the manual). Ravel judges the worker by its result
  frame, so the effect is a failed evaluation (inference).

**Module loading needs its own searcher.** The manual says `require` tries four
searchers in turn: the preload table, `package.path`, `package.cpath` and an
all-in-one C loader (doc, §6.3). Of `package.loadlib`, it says: "This function
is inherently insecure" (doc). `mlua`'s safe mode replaces `loadlib` with an
error and removes the C searchers (source, `disable_c_modules`). The Lua
`package` library also reads `LUA_PATH` and `LUA_CPATH` from the environment,
unless the host sets `LUA_NOENV` (source, `loadlib.c`, local). Ravel's worker
has an empty environment, so that route is closed today (inference, from the
spec).

**Embedders that restrict modules replace the searchers.** Nmap sets
`package.searchers` to the preload searcher and one loader for its own library
(source, `nse_main.lua`). WezTerm puts its configuration directories first in
`package.path`, and it wraps the Lua searcher to watch each file for reloads
(source). Factorio resolves `require` from the mod root and refuses `..` (doc).

On Luau, `mlua` installs a `require` that reads files from disk. It works when
the chunk name starts with `@`, and refuses with a `=` name (local, source).
A Ravel searcher that asks the Ravel CLI for each module would keep the
current measured-read rule (inference). A helper that Ravel ships, such as the
planned `ravel.decide`, fits the preload table (inference).

### Tables and Rust values

**Arrays and maps share one type, and the conversion guesses.** The manual
defines a border of a table and says: "When t is not a sequence, #t can return
any of its borders." (doc, §3.4.7). By default, `mlua` serialises a table as an
array when its raw length is above zero (source, `src/serde/de.rs`). These
results come from `mlua` 0.12.3 into `serde_json::Value` (local):

| Lua value | Default result | With `detect_mixed_tables` |
|---|---|---|
| `{}` | `{}` | `[]` |
| `{1,2,x=3}` | `[1,2]`. The key `x` is lost | An error: "invalid type: integer `1`, expected a string key" |
| `{[1]="a",[3]="c"}` | `["a"]`. The value `"c"` is lost | `["a",null,"c"]` |
| `{1,nil,3}` on Lua 5.4 | `[1,null,3]` | `[1,null,3]` |
| `{1,nil,3}` on Lua 5.5 | `[1]` | Not tested |
| `0/0` and `math.huge` | `null` | Not tested |
| `"\xff"` | An error: "invalid type: byte array" | Not tested |
| A table that contains itself | An error: "recursive table detected" | The same |

**These traps follow from the language.** Each item names its source:

- **Nil removes a key.** "Any key associated to the value nil is not considered
  part of the table." (doc, §2.1). JSON `null` therefore needs a sentinel.
- **The null sentinel is true in a condition.** `mlua`'s `lua.null()` is a light
  userdata with a null pointer (source). The manual says that only `nil` and
  `false` make a condition false (doc, §2.1). lua-cjson uses the same
  representation for `cjson.null`, and dkjson uses a table (source).
- **Empty tables have no type.** `mlua` writes `{}` unless
  `encode_empty_tables_as_array` is set, or the table has the array metatable
  (source). dkjson's default for an empty table is an array (source). A JSON
  `[]` arrives in Lua with a protected array metatable (local).
- **Two number subtypes.** On Lua 5.3 and later, `10/2` is the float `5.0`
  (doc, §3.4.3). Into a Rust `i64`, `mlua` accepts `1.0` and refuses `1.5`
  (local). On Luau every number is a double, so 9007199254740993 arrived as
  9007199254740992 (local).
- **Float keys become integers.** "if you write a[2.0] = true, the actual key
  inserted into the table will be the integer 2." (doc, §2.1).
- **Metamethods do not count.** The conversion uses raw access, so `__index`,
  `__pairs` and `__len` have no effect (source).
- **The order of `pairs` changes between processes.** "The order in which the
  indices are enumerated is not specified" (doc). Lua 5.4 seeds string hashes
  from addresses and the time (source, `lstate.c`). The order of 20 keys
  differed in each of three runs on 5.4 and 5.5, and it was stable on Luau
  (local).

**A misspelt field gives no error in Lua, and serde's error has no path.** Lua
reads an absent field as `nil`. Ravel's Rhai engine makes "an absent map
property" an error with a source location (doc, spec). Through `mlua`, serde's
`deny_unknown_fields` gives this error (local):

```text
deserialize error: unknown field `nmae`, expected `name` or `count`
```

The message names no line and no path. `strict.lua` came only with Lua 5.1.5,
in `etc/`, and it needs `debug.getinfo` (source). The 5.2 to 5.5 tarballs have
no copy (local). Penlight's `pl.strict` also needs `debug` (source). So a
location for each refused field would come from Ravel's own converter
(inference).

### Why an embedded runtime is not a sandbox

**The debug library removes the host's controls.** The manual says that the
debug functions "violate basic assumptions about Lua code" and "can compromise
otherwise secure code" (doc, §6.10). After `debug.sethook()`, an endless loop
ran with zero hook calls on both instruments (local). Mike Pall wrote: "The
debug library is defined as unsafe. There are tons of ways to produce a crash
with it." (report, [LuaJIT#1264](https://github.com/LuaJIT/LuaJIT/issues/1264)).

**Lua checks no bytecode, by design.** The Lua 5.5 manual says: "Lua does not
check the consistency of binary chunks. Maliciously crafted binary chunks can
crash the interpreter." (doc). The default mode of `load` is still `"bt"`
(doc).

The Lua team removed the bytecode verifier in 5.2. Luiz Henrique de Figueiredo
wrote that it seemed "useless to make a promise that we can't seem to deliver"
(report, lua-l, 4 March 2009).

Bytecode was the escape route in these real systems:

- **Redis**, CVE-2015-4335: `EVAL` accepted bytecode. The write-up says the
  escape was "heavily based on Peter Cawley's work with Lua bytecode type
  confusion" (report, [Ben Murphy, 2015](http://benmmurphy.github.io/blog/2015/06/04/redis-eval-lua-sandbox-escape/)).
  The fix disabled bytecode loading (source, commit fdf9d45).
- **Roblox**, 2012: "loadstring(bytecode) is impossible to sandbox" (report,
  [archived post](http://web.archive.org/web/20120909151159/http://blog.roblox.com:80/2012/08/bye-bye-bytecode/)).
- **Garry's Mod**, 2013: "ByteCode is disabled in GMod for safety purposes."
  (report, Facepunch/garrysmod-issues#432).
<!-- tc: depart synonym-rotation because the quotation keeps the source's own words -->
- **Luau** today: "Bytecode is hard to validate and using untrusted bytecode
  may lead to exploits." (doc).

**A native module is native code.** `package.loadlib` "allows Lua to call any
function in any readable dynamic library in the system" (doc, §6.3). `mlua`
disables it at run time, but the release binary still imports `dlopen` and
`dlsym` (local, `nm -u`). The import comes from `LUA_USE_DLOPEN`, which
`lua-src` defines on Linux and macOS (source).

**A memory limit inside the runtime is an ordinary error.** Under a 64 MiB
limit, `pcall(string.rep, "x", 1 << 30)` returned `false` and "not enough
memory". The script continued, and it kept 54 MiB near the limit (local). The
C host showed the same result (local).

<!-- tc: depart synonym-rotation because the quotation keeps the source's own words -->
HAProxy documents the same behaviour for its memory limit: "The current Lua
execution is terminated with an error and HAProxy continues its processing."
(doc). HAProxy also crashed on more than 40 servers when an allocation failed
inside unprotected host code (report, [haproxy#2745](https://github.com/haproxy/haproxy/issues/2745)).

<!-- tc: depart spelling,long-sentence because the CVE record is quoted in its own words -->
**The interpreter has its own memory bugs.** CVE-2021-44964 reads: "Use after
free in garbage collector and finalizer of lgc.c in Lua interpreter 5.4.0~5.4.3
allows attackers to perform Sandbox Escape via a crafted script file." (report).
Its reporter wrote that they could "execute '/bin/sh' without os.execute and
io.popen" (report, lua-l, 29 November 2021). Removing libraries does not help
against this class of bug (inference).

The record continues after 2022:

- NVD lists no CVE against PUC Lua 5.4 or 5.5 after 2023-04-10 (report). But
  the bugs page lists crash bugs with no CVE, such as 5.4.6-6 "Buffer overflow
  in string concatenation" (doc).
- Copies of Lua that projects vendored and froze got new CVEs for old core
  bugs in 2025 and 2026, such as CVE-2025-52938 and CVE-2026-24809 (report).
- Redis froze Lua 5.1, and three of its 2025 CVEs sit in that core, among them
  CVE-2025-49844, a use-after-free in the parser (report,
  GHSA-4789-qfc9-5f9q).

**The people who found the escapes put the boundary at the process.** Peter
Cawley wrote in 2015: "Lua should be sandboxed at the operating-system-process
level, as opposed to at the Lua level." (report, corsix.org, "Malicious LuaJIT
bytecode"). Redis's documentation says that circumvention "isn't hard. However,
it is difficult to circumvent the protection by accident." (doc). Ravel's
decision record already puts the boundary at the worker process, for the same
reasons of native calls and memory (doc, `configuration-evaluation-precedes-the-launch`).

### What long-lived embedders learnt

**Long-lived hosts freeze their Lua version.** Neovim says: "Lua 5.1 is the
permanent interface for Nvim Lua." (doc, `:help lua-compat`). Roblox kept a
"5.1 language baseline that remained unchanged for more than a decade" (doc,
[luau.org/why](https://luau.org/why)). The mpv FAQ says: "Lua 5.3 is a
different language from 5.1 or 5.2" (doc). Defold tells authors to "ONLY use
language features from Lua 5.1." (doc).

**A late move is expensive.** Wireshark stayed on Lua 5.2 until 4.4.0 in August
2024. Its notes say: "support for Lua 5.1 and 5.2 has been removed." (report).
A plugin that called `require("bit")` then failed with "module 'bit' not
found" in 4.4.1 (report, wireshark#20213). The step from 5.4 to 5.5 breaks
fewer forms (local, parse test). It breaks a reserved `global` and an
assignment to a loop variable.

**Most of Redis's Lua CVEs are outside the Lua core.** Redis has 17
Lua-related CVEs (report). Six are in bundled C libraries, and five in Redis's
own glue, lifecycle or debugger code (report, classified from the fix commits).
Three come from the design of the environment, and three from the frozen Lua
core (report).

Two of Redis's lifecycle bugs freed a Lua state that code could still reach.
One is CVE-2026-23631, a script still running at a reset (report, commit
837ca7f). A worker that evaluates once and exits has no such reset
(inference).

**Redis also shows two environment traps.** It once built each script by
wrapping the owner's text in `f_<sha>() ... end`. Its fix notes say: "User can
do code injection like this: return 1 end <run code on compling phase>
function() return 1" (report, redis#10651). CVE-2025-46818 let a script change
the metatables of basic types (report). Ravel loads each chunk as its own unit,
so the first trap needs no concatenation in the design (inference).

**A configuration runs more than once.** WezTerm's documentation says: "The
configuration file may be evaluated multiple times" (doc). Factorio changed
`pairs` to iterate in insertion order, to keep the game deterministic (doc).
Ravel evaluates a script on each `start-session`, and the planned evaluated
preview evaluates it again (doc, root brief). So the `pairs` order and the
length of a table with holes matter to the contract (inference).

## `lua-routing`

### Bounds on memory, instructions and wall time

| Bound | Mechanism | What happened when the script ignored it |
|---|---|---|
| Worker heap | Ravel's counting `#[global_allocator]`, copied into the test | Exit status 4 inside `pcall`. "after pcall" never printed (local, three runtimes) |
| `mlua` memory limit | `set_memory_limit`, through `mlua`'s allocator | `pcall` caught "not enough memory", and the script continued (local) |
| Instruction budget | `set_hook` every 1,000 instructions | `pcall` and `xpcall` caught the error, and the script returned "escaped" (local) |
| The same, with `<close>` | `set_hook` | The `__close` handler ran with hooks disabled. An endless handler ran until the 20 s kill (local) |
| The same, in a coroutine | `set_hook` | A coroutine that the script made ran forever with zero hook calls (local) |
| Coroutine coverage | `set_global_hook` | A coroutine made after the call stopped at the budget (local) |
| Luau interrupt | `set_interrupt`, erroring on each call after the budget | The script could not continue (local) |
| Wall clock | A watchdog thread that calls `_exit` | The process ended at 2.0 s, during a `string.find` that no hook stopped (local) |

**Lua's heap passes through the worker's counting allocator.** `mlua`'s
allocator calls `std::alloc::alloc`, `realloc` and `dealloc` (source,
`src/memory.rs`). A 100 MiB string raised the Rust count and `used_memory()`
by the same 104,858,133 bytes (local). So Ravel's 1 GiB heap bound applies to
Lua as it applies to Rhai. A breach ends the process before any Lua handler
runs (local). A fresh Lua state used about 22 KB, and a Luau state about
470 KB (local).

**A hook error is an ordinary Lua error.** `mlua` raises the hook's `Err` with
`lua_error`, so `pcall` catches it (source, `src/state/util.rs`). After the
catch, the hook keeps firing (local).

Redis met the same problem. After `SCRIPT KILL`, Redis switches to a line
hook. Its source says why: "so the user will not be able to catch the error
with pcall and invoke pcall again" (source, `script_lua.c`). The `mlua`
maintainer advised to "simply return a error from the hook" (report,
[mlua#416](https://github.com/mlua-rs/mlua/issues/416#issuecomment-2164000409)).
That advice holds only when no `pcall` stands between the hook and the host
(local).

**A to-be-closed variable runs code inside the failing hook.** When the hook
callback fails, `mlua` calls `lua_settop` (source). The manual warns that
`lua_settop` "can run arbitrary code" when it removes a to-be-closed slot
(doc). It also says that "While Lua is running a hook, it
disables other calls to hooks" (doc). So the `__close` handler ran unbounded
(local). Luau has no `<close>` (doc).

**A per-thread hook misses coroutines.** `lua_newthread` copies the creator's
hook into the new coroutine (source, `lstate.c`). The manual does not say so.
`mlua`'s `set_hook` stores its callback per thread. Its hook function finds no
callback for a new coroutine, and it then clears the hook (source,
`src/state/raw.rs`).

`set_global_hook` shares one callback, so coroutines made after it stay
covered (source, local). An older issue records the per-thread design and its
fix "with global hooks" (report, mlua#347).

**Embedders bound the same three resources, and each limit leaks the same
way.** Each item names its source:

- **HAProxy** sets no memory limit by default (`tune.lua.maxmem` is 0). It
  yields every 10,000 instructions and allows 1,000 ms per burst (doc,
  configuration manual 3.5). Its manual warns of time spent "in a specific lua
  library function that cannot be interrupted" (doc).
- **Redis** answers `BUSY` after 5,000 ms, but the script keeps running. "SCRIPT
  KILL and FUNCTION KILL will only be able to stop a script that did not yet
  call any write commands" (doc, `redis.conf` at 8.12.0).
- **Luau** imposes "no memory limits" by default, and a memory exhaustion ends
  with "the host process getting terminated by the OS" (doc, sandbox guide).
  Roblox Studio "Limits the runtime of any script in Studio to 10 seconds"
  (doc). Roblox documents no limit for live servers (silence).

**The evidence points to three rules for the Lua worker.**

- Latch every breach in Rust, and refuse the evaluation whatever the script
  returns afterwards. The Rhai worker already latches its operations bound
  (doc, spec). This rule is an inference from the escapes above.
- Install `set_global_hook` before any script code runs, and never open `debug`
  (local).
- Keep the counting allocator and the kill of the worker as the hard bounds.
  Treat `set_memory_limit` and the hook as early, catchable signals (inference,
  from the table).

### Stopping a script inside a native call

**A count hook runs only between Lua instructions.** The manual says the count
hook "only happens while Lua is executing a Lua function" (doc, §4.7). So a
long C function runs to its end. These calls ran with a watchdog flag set at
2 seconds (local):

| Call | Lua 5.4.9 | Lua 5.5.1 | Luau 0.748 |
|---|---|---|---|
| `string.find(string.rep("a", 40), string.rep("a*", 40) .. "b")` | Killed at 30.0 s, zero hook calls | Killed at 30.0 s, zero hook calls | Stopped at 2.0 s |
| `string.rep("x", 1024 * 1024 * 1024)` | 1.8 s, zero hook calls | 1.4 s | 0.24 s |
| `string.rep("x", 2^31 - 1)` | 3.5 s, not stopped | 2.8 s, not stopped | Refused: "resulting string too large" |
| `table.sort` on 30 million numbers | 11.1 s, zero hook calls | 8.4 s | 4.1 s. The error came after the sort |
| `table.sort` with a Lua comparator | Stopped at 2.0 s | Stopped at 2.0 s | Stopped at 2.0 s |

The C host measured the same growth. One `string.find` with K copies of `a?`
took 0.19 s at K=22 and 1.67 s at K=25, with zero hook calls (local). Dan Tull
reported in 2013: "Only 22 hyphens in a row takes over 25 seconds and it is
worse than exponential" (report, lua-l). Redis fixed a stack exhaustion from
deep string patterns in November 2026 (report, redis#16203).

**Luau stops pattern matching, but not every C function.** Luau calls the
interrupt in each step of `match()` (source, `lstrlib.cpp`). Its sandbox guide
names the gap that remains: "a single C function that takes a lot of time"
(doc). `table.sort` ran past the watchdog on Luau (local). LuaJIT ignores
hooks in compiled code, so it has a second gap (doc, local).

**Another thread cannot stop the script inside the process.** Lua's source says
that `lua_sethook` "can be called during a signal, under "reasonable"
assumptions" (source, `ldebug.c`). Even then, the new hook acts only at the next
Lua instruction (inference, from the manual). With the `send` feature, `mlua`
holds its lock during the call, so `set_hook` from another thread waits for the
script (source, `src/function.rs`). Luau's `InterruptHandle::arm` works from
another thread, but it too acts only at a safe point (source, `mlua` 0.12.3).

**So the only hard stop is the end of the process.** A watchdog thread that
called `_exit` ended a stuck `string.find` at 2.0 s (local). Ravel's spec
already stops the worker with TERM and then KILL, and it names "A native call
that does not yield" as a scenario (doc). The decision record rejected a Rhai
thread because "A thread cannot stop a native call that does not yield" (doc).
The same reason holds for each Lua runtime (inference, from the table).

### Vendoring Lua into a static release binary

**The build features are `lua54` or `lua55`, plus `vendored`.** `vendored`
makes both `lua-src` and `luajit-src` build dependencies, although only one
runtime compiles (source, `mlua-sys` 0.14.0 `Cargo.toml`). `lua-src` compiles
each `.c` file into a static library, and it links nothing else itself. On
Linux it defines `LUA_USE_LINUX`, and on macOS `LUA_USE_MACOSX`. Both turn on
`LUA_USE_POSIX` and `LUA_USE_DLOPEN` (source, `luaconf.h`).

| Runtime and features | macOS size added | Linux build with Zig only | New dynamic dependency | Highest GLIBC symbol | Clean build time added, macOS and Linux |
|---|---|---|---|---|---|
| `lua54,vendored` (Lua 5.4.9) | 487,296 bytes | Yes, both architectures | Linux: `libm.so.6` | 2.17 | 5.2 s and 8.4 s |
| `lua55,vendored` (Lua 5.5.1) | 501,840 bytes | No: `getrandom`. Yes with a shim | Linux: `libm.so.6` | 2.17 with the shim | 5.1 s and 8.4 s |
| `luau,vendored` (Luau 0.748) | 1,820,224 bytes | Yes | macOS: `/usr/lib/libc++.1.dylib`. Linux: `libm.so.6` | 2.17 | 15.2 s and 23.4 s |
| `luajit,vendored` (LuaJIT 2.1) | 861,552 bytes | No: needs GNU make, a host compiler and `TARGET_LIBS=-lunwind` | Linux: `libm.so.6` | 2.17 | 10.9 s and 20.0 s |

The sizes include `mlua`'s own Rust code. The build times are medians of three
clean builds on a shared machine (local). Every Linux binary ran in `centos:7`
on amd64 and arm64. Each printed `2` for `return 1 + 1`, and each reported a
Lua error correctly (local).

**Three details matter to the release scripts.**

- **Luau links C++.** `luau0-src` asks for the C++ library without `static=`.
  On macOS that adds the system `libc++`. On Linux, Zig maps `stdc++` to its
  own libc++ and links it statically (source, local). No binary gained a
  `GLIBCXX_` symbol (local).
- **LuaJIT runs make.** `luajit-src` builds the host tools `minilua` and
  `buildvm` with a host compiler. The host compiler must match the target's
  pointer size (source). The Linux link of LuaJIT's own executable failed until
  `TARGET_LIBS=-lunwind` was set (local). That remedy is undocumented (silence).
- **The archives gain no file.** The runtime is inside `bin/ravel`, so the
  archive manifest stays the same (inference, from the spec's layout).

## `release`

### Licence notices

**PUC Lua has no separate licence file.** The MIT text is at the end of
`src/lua.h` and in `doc/readme.html`. Its copyright line is "Copyright (C)
1994-2026 Lua.org, PUC-Rio." (local, in the 5.4.9 and 5.5.1 tarballs).

<!-- tc: depart long-sentence because the licence condition is quoted exactly -->
The MIT terms require that "The above copyright notice and this permission
notice shall be included in all copies or substantial portions of the
Software" (doc). The Lua team also asks for credit "by including the
copyright notice somewhere in your product or its documentation" (doc,
[licence page](https://www.lua.org/license.html)).

**cargo-about misses the Lua notice with Ravel's configuration.** Ravel runs
cargo-about with `no-clearly-defined = true` (local, `about.toml`). cargo-about
accepts a licence file at a confidence of 0.8 or more (source). The scores and
results were these (local):

| Crate | Licence files | Score | Result in the notices |
|---|---|---|---|
| `lua-src` 551.1.1 | `LICENSE`, with the crate's MIT text and a Lua MIT text dated 1994–2017 | 0.66 | The MIT template, "Copyright (c) <year> <copyright holders>" |
| `mlua-sys` 0.14.0 | None | None | The MIT template |
| `luajit-src` 210.7.5 | `LICENSE`, the crate author's only. `luajit2/COPYRIGHT` scored 0.59 | — | The crate author's text, without Mike Pall's line or the dlmalloc statement |
| `luau0-src` 0.24.1 | `LICENSE`, naming Roblox and PUC-Rio | Accepted | Present, with Roblox years 2019–2024 |

`luajit-src` appears in the notices of every vendored build, because the
`vendored` feature pulls it in (local). Ravel's `about.toml` already records a
similar case for `smartstring` under Rhai (local).

**A `clarify` block closes the gap, but it can fail in silence.** A
`[lua-src.clarify]` entry that names the notice block of `lua.h` put three
"Lua.org, PUC-Rio" lines into the output (local). With `start` or `end` set,
the checksum covers the selected text, not the whole file (source,
`src/licenses.rs`). On a mismatch, cargo-about printed `[WARN] ... checksum
mismatch`, wrote the template text, and still exited 0 under `--fail` (local).
A check that the generated file contains "Lua.org, PUC-Rio" would catch that
case (inference).

**The other runtimes need more notices.** LuaJIT's `COPYRIGHT` holds three
parts: Mike Pall's MIT notice, the Lua 5.1 notice and the dlmalloc dedication
(source). Luau's upstream `LICENSE.txt` names "Roblox Corporation" for
2019–2026 and "Lua.org, PUC-Rio" for 1994–2019 (source). The libc++ that Zig
links into a Luau build carries the LLVM exception. That exception waives the
notice for "portions of this Software … embedded into an Object form"
(source, Zig 0.17.1 `lib/libcxx/LICENSE.TXT`). This survey gives no legal
advice.

## Walk-away checks

With each runtime removed, this stays legible to a person:

- **Lua 5.4 and 5.5.** A configuration file is plain Lua, and the reference
  manual describes it. A file with `global` declarations fails to parse on
  5.4.9, but a reader still reads it as Lua (local).
- **LuaJIT.** A file stays plain Lua only if the owner keeps to the 5.1 subset.
  `+=`, `!=` and `continue` parse on LuaJIT and fail on Lua 5.4 and 5.5
  (local).
- **Luau.** The same holds. Type annotations, if-expressions and backtick
  strings fail on every PUC parser (local).
- **`mlua` and the other bindings.** They leave nothing on disk. The meaning of
  a script's host calls lives in Ravel's documentation (inference).

The embedders show one pattern. Files that return plain data stay legible,
such as WezTerm's configuration table and WoW's saved variables. Binary files
and dialects do not, such as Roblox's `.rbxl` places (doc, inference). Calls
to the host's interface move meaning out of the file, as in Neovim and HAProxy
(inference). The owner chose a `config.lua` that returns a table, with code
only where a value needs logic (doc, running log of `configuration-experience-k7`).
That shape keeps most of the file legible without Ravel (inference).

## Where the search found silence

No primary source answered these questions. Each line records the search, so
that a later reader need not repeat it.

- **`mlua`**: no issue reports the `getrandom` link failure at glibc 2.17. No
  issue reports the coroutine gap of `set_hook` or a `<close>` handler inside a
  hook. No document says that the base `load` accepts bytecode in safe mode.
  The searches used `gh search issues --repo mlua-rs/mlua` with "getrandom",
  "glibc", "hook coroutine", "set_hook", "to-be-closed", "bytecode" and
  "binary chunk". A search for "panic=abort" found mlua#628, so the instrument
  works.
- **The Lua manuals**: neither the 5.4 nor the 5.5 manual says that
  `lua_newthread` copies the hook. The entries for `lua_newthread`,
  `lua_sethook` and `debug.sethook` say nothing about it.
- **Advisories**: no RustSec or GitHub advisory names a Lua binding, and NVD
  lists no CVE for PUC Lua 5.4 or 5.5 after 2023-04-10.
- **LuaJIT build**: no documentation of `TARGET_LIBS=-lunwind` for
  cross-builds with Zig.
- **Luau**: no statement of interface stability or long-term support.
- **Embedders**: no source gives the Factorio version that blocked bytecode.
  No primary source covers bytecode in World of Warcraft, and no Garry's Mod
  changelog entry records its block. No Neovim commit shows who wrote
  "permanent interface". WezTerm has no Lua-specific memory issue, and Roblox
  documents no time limit for live servers.
- **Pluto**: no named users.

## Checks made by this session

This session checked each claim below again before the survey used it.

| Claim | Check | Result |
|---|---|---|
| The heap bound ends the worker inside `pcall` | Ran experiment E2b on the Lua 5.4 build | Held: "before pcall", then exit status 4 |
| `pcall` catches a hook error | Ran E4a | Held: "escaped" after three caught errors |
| An endless `__close` runs past the hook | Ran E4c2 | Held: killed at 20.0 s |
| `set_hook` misses a script coroutine, and `set_global_hook` covers it | Ran both cases of E5 | Held: zero hook calls, then an error after 1,001 calls |
| `debug.sethook()` removes the host's hook | Ran E7a | Held: zero hook calls, killed at 5.0 s |
| Binary chunks load by default, and text mode refuses them | Ran E8 | Held |
| `string.find` runs with no hook call | Ran E6-find, with E6-sortcmp as the positive control | Held: zero calls at 30.0 s. The control stopped at 2.0 s |
| Lua 5.5 reports a misspelt declared name at compile time | Ran Lua 5.5.1 and 5.4.9 on the same files | Held: "variable 'prnt' not declared" |
| LuaJIT ignores the hook in compiled code | Ran the hook script with the JIT on and with `jit.off()` | Held: no call, then a call |
| `mlua`'s allocator uses Rust's global allocator | Read `src/memory.rs` at 0.12.3 | Held |
| `Lua::load` defaults to mode `"bt"` | Read `load_chunk` in `src/state/raw.rs` | Held |
| `mlua`'s hook function clears the hook of an unknown thread | Read `hook_proc` in `src/state/raw.rs` | Held |
| `mlua-sys` seeds Lua 5.5 with `getrandom` on Linux | Read `src/lua55/lauxlib.rs` and the link log | Held: `undefined symbol: getrandom` |
| Ravel's release smoke probes `getrandom` above the floor | Read `scripts/release-smoke.sh` | Held |
| No `mlua` issue reports the Lua 5.5 seed failure | Searched the issues for "getrandom" and "glibc", with "panic=abort" as the positive control | Held: no match. The control found mlua#628 |
| cargo-about leaves out the Lua copyright | Counted "Lua.org, PUC-Rio" in both generated files | Held: zero lines, and three with `clarify` |
| Luau calls the interrupt inside pattern matching | Read `match()` in `lstrlib.cpp` | Held |
| Lua 5.4 has no further releases | Read lua.org's versions page | Held |
| LuaJIT removed its tags on purpose | Read LuaJIT#1495, and counted the mirror's tags | Held: zero tags |
| The 5.4 and 5.5 manuals warn about bytecode, and so does Luau | Read the three pages without markup | Held. A first search of the raw HTML found nothing, because markup split the sentences |
| Ravel uses unwinding panics | Searched the manifests for `panic`, with `profile.dev` as the positive control | Held |
| Lua 5.5's table length can change between runs | Ran one table on 5.5.1 and 5.4.9, one second apart | Held: 12 or 7 on 5.5.1, always 7 on 5.4.9 |
| The `package` library reads the environment unless `LUA_NOENV` is set | Read `loadlib.c` in Lua 5.4.9 | Held |
| CVE-2021-44964 names a sandbox escape | Read the CVE record | Held |
| Neovim calls Lua 5.1 its permanent interface | Read `runtime/doc/lua.txt` on `master` | Held |
| The 5.5 manual drops "safe to load malformed binary chunks" | Read the 5.5 manual without markup | Held |

The table-length check needed three attempts. Two tables with an empty array
part gave stable lengths, because the seeded probe then has a width of zero
(source, `ltable.c`). The third table reached the seeded path, but twenty runs
inside one second still agreed. The standalone seed mixes in `time(NULL)`, so
runs one second apart were needed (source, `lauxlib.c`).

## Where the findings landed

The design leaf `configuration-contract-k19` adopted these findings on
2026-11-27:

- **The runtime and the binding.** Lua 5.5.1 through `mlua` 0.12.3, with a
  `getrandom` shim at the glibc 2.17 floor. The decision record
  [the configuration script uses Lua](../adr/the-configuration-script-uses-lua.md)
  records the choice, and the
  [Lua configuration specification](../specs/lua-configuration.md#runtime-and-bindings)
  names the reason against each other candidate.
<!-- tc: depart synonym-rotation because the title of the decision record is a name -->
- **The process boundary.** The counting allocator and the kill of the worker
  stay the hard bounds. The record
  [configuration evaluation precedes the launch](../adr/configuration-evaluation-precedes-the-launch.md)
  cites the native calls and the caught limits of this survey.
- **The libraries, the conversion and the hook.** The Lua specification opens a
  short list of libraries, loads text only and installs a global hook before any
  script code. Its converter reads every key and never trusts `#` or the order
  of `pairs`. A breach of the instruction bound ends the worker from Rust.
- **The notices.** The configuration evaluation specification adds the
  `clarify` entry for `lua-src` and a check of the generated notices.
