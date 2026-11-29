# The guaranteed core
<!-- book-page id="the-core" slice="too-late-to-say-later" order="18" -->
[Previous: Which calls the lease admits](17-the-epoch.md) | [Contents](README.md) | [Next: The loop](19-the-loop.md)

<a id="too-late-to-say-later"></a>
## The rule: a sentence rides `${prompt}` only if its failure mode is one the skill cannot repair

Chapters 16 and 17 read the lease that admits a driver and the calls its
sessions make. This one reads what a launch is handed. `${prompt}` is the
source's own name for that prompt, and this 279-line module is the whole of what
goes in it.

> **A sentence rides `${prompt}` only if its failure mode is one the skill cannot
> repair — because by the time the skill could speak, the moment has passed.**
> Three driver-authored parts and no methodology: an imperative naming the
> `grove-<kind>` skill, the runtime facts, and grove's own signalling contract.

The interesting word in that rule is **fact**, and the module closes on it rather
than leaving it to taste. A driver fact is a *launch-varying value the
methodology cannot know at authoring time*; its static meaning, and every
normative consequence of it, stay in the skill. Without that closure the test
admits anything a reader thinks important, and importance is unbounded — which is
why the [glossary entry](../../../CONTEXT.md#guaranteed-core) lists importance,
frequency and brevity as the three criteria it exists to refuse.

The closure is what makes the module small, and the smallness is a result rather
than a target. Every sentence that would have explained what a value *means* went
to the skill; what is left states values and stops.

The carried example reaches the point where a selected leaf becomes a session.

```text
  the walk has chosen a leaf              kind `impl`, handle `plan-k1`
  the lease has admitted the driver       chapters 16, 17

  compose(Mandate { handle, kind, workspace, version, ending_command, force_stop_command })

    part 1  load bare `grove-impl`, or force-stop    -> the first action
    part 2  handle, stated VCS, version              -> three launch-varying values
    part 3  caller ending instructions with canonical path -> the last action

  -> one String, ~2.7 KiB, and the driver never looks inside it again
```

Three parts in the session's own timeline order — what to do first, what is true
now, how to end — and nothing between them but a blank line.

This is the outcome's third question in its most direct form. *On the way out — the
policy: what does this layer choose that nothing beneath it could have
defaulted?* This chapter answers
it with the contents of the prompt, and the cost the outcome
names — *a chosen value must be stated where a reader can find it, and the layer
must not restate what the layer above owns* — is visible here as a rule with a
test beside it rather than as a principle. The pin is
`the_runtime_facts_restate_no_rule_the_skill_owns`.

<a id="what-the-instruments-see"></a>
## What the instruments see here, and the one thing they do not

**176 of the 279 lines are comment prose**, counting lines whose first non-space
characters are `//`. That is 63.1%, and counting every root whole under the same
rule it is still the **second densest in the crate**, behind `driver.rs` — an
enumeration rather than a reading of the brief's table, which splits the roots
that carry inline tests and so ranks a different set of things. The structure
brief's table says 69% here, which was this rule's reading before
`grove-skill-mandate-k22` added the missing-guidance rule. The count is given
here rather than the percentage, because the rule behind the brief's figures is
not stated: chapter 15 gave its three roots' counts rather than their
percentages, and chapter 16 is the page that records why.

**173 of the 176 are `///` or `//!`, and the root has no `#[cfg(test)]`
module.** The other three are plain `//` comments inside `compose`, and they
explain the order of its substitutions. `cargo doc` cannot see those three, so
they are the one blind spot here, and the composition section reads them in
full. The general case is worse: `loop_driver.rs` carries an inline test module
`cargo doc` cannot see at all, and that holds for chapter 19. Only the
measurement settles which case a root is in.

So the reading here means something in both directions. `cargo doc --no-deps
--document-private-items -p grove-loop` reports twenty-six warnings over the crate
and names this file in **none** of them. It named it in exactly one until
`unresolved-doc-links-k151` landed — the unresolved intra-doc link at line 28,
which the section below reads. That the instrument reaches this file is a
measurement rather than an assumption: planting a broken link inside a `///`
docblock in it takes the crate to twenty-seven and names the new line, so the
silence over the 173 doc-comment lines is silence about links that resolve.

**One thing it still cannot see, and this root has none of them.**
`cargo doc` says nothing at all about a Markdown link with
an explicit URL target. This block contains no such link: every citation in it is
a backticked path or a record named in prose, which is this file's convention
throughout. So the two broken addresses this chapter does adjudicate are of two
other kinds — one the instrument reports, and one no instrument in this repository
looks for at all.

**The block holds no test, and that is why it takes *do not restate*.** There is
no `#[cfg(test)]` module and no `#[test]` function in the 279 lines, so the book's
*supply the claim* obligation has nothing here to attach to; chapter 18 is not on
the structure brief's list for it. At 63% comment prose the instruction is the
third one — the comments already argue, the fragment graph quotes them verbatim,
and prose here connects arguments, names the test, and stops.

**The evidence is twenty-one tests, and the brief pins four of them.**
`crates/grove-loop/tests/prompt.rs` is 720 lines and twenty-one `#[test]` functions;
it is `tests/`, so it is evidence and not a root, cited by name here and
reproduced nowhere. The count is taken from the file rather than from any prose
list of it. Chapter 17's block turned out to hold eighteen tests where the
structure brief named nine, and the discipline that correction left is to count
the block before writing a word.

<a id="the-file-that-fails"></a>
## The file the whole book's baseline is made of

Chapters through this book have measured coverage by mutating the crate in a copy
of the workspace and diffing the failures against an unmutated control of the same
copy, and **seven of them — chapters 11 to 17 — cite the same environmental
baseline**: 560 tests, 549 passed, eleven failed before any mutation, in
`crates/grove-loop/tests/prompt.rs`. Each of those seven took that control in its
own copy and states it in its own words rather than citing this page, and no two
of them disagree about a number. That file is this chapter's evidence, so this is
the chapter that owes the reason.

The reason is `Mandate`'s third field. The suite scaffolds no fixture tree — its
own comment says a resolved workspace is *a value the prompt only renders* — and
resolves one from the repository root instead, unwrapping the result on the
stated ground that the repository is a jj workspace. In a copy it is not, so
every test that composes a prompt dies in the fixture rather than in an
assertion, with `Refusal(NotAWorkspace { … })`. Nothing about composition is
under test in a copy; the tests are refused entry to it. The fixture is entitled
to fail closed, because a prompt
that cannot state the version control has nothing to state.

**Ten of the eleven have that cause, and the eleventh has another** — which
chapter 11 recorded exactly, and which the summary carried forward since has not.
Ten of this file's sixteen tests reach `compose`: nine through it or
`compose_with` directly, and one through `signalling_contract()`, which composes
an `impl` prompt and slices from `**Signal.**`. Those ten are the ten that die in
the fixture. The eleventh, `the_namespace_is_the_shipped_plugin_entrys_declared_name`,
composes nothing: it reads `.claude-plugin/marketplace.json`, which the copy
recipe does not carry. Chapter 10, whose copy was scoped differently — 626 tests
over three crates — reports **ten** rather than eleven for the same reason, and
the two numbers have never disagreed about anything but what the copy contained.

The distinction is worth more than the arithmetic, which is why losing it
matters. A control taken at a flat eleven records the marketplace test as
*already failing*, and a mutation that broke it — anything touching `PLUGIN`,
which that test reads five times — would then be invisible, its newly-failing set
empty against a baseline that had already written the test off. A control wrong
in that direction hides an observer, which is the same failure mode the `cargo
build -p grove --bins` step exists to prevent at seventeen.

**So the recommendation for the next study is the clean ten**: copy
`.claude-plugin/` with the rest and the baseline is ten of one cause, with the
other six tests — which read the shipped plugin, its marketplace entry or the
spine, compose nothing, and pass wherever the repository is copied whole —
green alongside everything else. That is advice about how to copy, not a
description of what chapters 11 to 17 did. Their controls are the eleven, taken
against the recipe those chapters state, and the eleventh's cause is separated
here rather than in the copy. Re-deriving them against a ten would change what
each of those paragraphs is *about* on top of changing its number, which is why
the eleven stands in all seven and the clean ten stays a recommendation.

**The eleventh test no longer exists.** `grove-skill-mandate-k22` removed the
prompt's fixed `grove:` namespace, and with it the marketplace test that held
that namespace against `.claude-plugin/marketplace.json`. Its replacement,
`the_prompt_names_no_fixed_plugin_namespace`, composes prompts and dies in the
fixture in a copy like the other ten. The file now holds twenty-one tests:
fifteen reach `compose`, and the six that do not read only the shipped plugin.
So a copy without jj now fails one cause, and copying `.claude-plugin/` no
longer changes this file's result. The counts above stay as chapters 11 to 17
took them.

**And the recommendation does not retire the discipline it sits beside: a
control is a set, not a count.** Two copies can agree on eleven and disagree
about which eleven, so each mutant is read as the difference against those
*names* — the rule chapters 11 and 13 state, and the one that survives whatever
the copy contains. Chapter 17 carries the sharpest case of what the count alone
cannot tell you, where a test that cannot execute a mutated line at all came
back newly failing under four runs and reads exactly like a newly attributed
observer; that account belongs there, with the study that met it, and is not
repeated here.

**Could a check have caught the seven pages going stale together?** No — and the
reason is worth setting down here, because a neighbouring case *is* checkable and
a reader is otherwise left wondering why one got a check and the other did not.

The number above is not derived from anything in this repository. It is produced
by a run in a scratch copy that is deliberately not a jj repository and carries no
marketplace manifest, and re-deriving it means taking that run — a full build and
the whole of two crates' suites. Nothing in `scripts/check.sh` reads a number of
that kind, and nothing could, because there is no artifact holding the answer to
compare a page against. `ledger-rollup-check-k207` is the contrast that makes
this legible: an assembly chapter's roll-up over the two ledgers in
`source-index.md` is also spelled in English prose, but it is derived from a file
in this repository that `book-check` already parses. A checker there has
something to compare a sentence against and needs only to be told where in the
prose to look. Here there is nothing to compare against at all, and a checker
that took the run itself would be a second measurement rather than a check on the
first.

The one mechanism that needs no external truth — require every page stating an
environmental baseline to state the same one — would have been green for the
whole time the number was wrong, because the seven agreed with each other and
disagreed only with the suite. A check on agreement rewards copying, and copying
is how one stale reading reached seven pages. It is not worthless: it would catch
a *partial* re-derivation, where some pages are corrected and others forgotten,
which is the likelier next failure. But it cannot see the failure that actually
happened, so it is a guard on the repair rather than a check on the claim, and
the honest answer to *is this class mechanically checkable* is no.

What replaces it is structural. Every page that measures now states its own
control, in its own words, taken in its own copy — so the pages carrying the
number are an enumerable set rather than a chain of citations to one sentence,
and a re-derivation has a list to work down. That does not stop them going stale;
the suite grows and they all will. It makes the staleness locatable, and it puts
the roll-up that speaks for other pages — this one — last, where the cheap
substitute for a check is reading the seven pages it speaks for and confirming
they say what it says they say. That reading is what this section rests on.

<a id="the-block-declared"></a>
## The block, declared

The 279 lines are one composite whose children are the file's own items in file
order. The order is already the argument: the header states the rule, the two
names it needs, then the three parts **in the order they appear in the prompt**,
then the values one launch varies, then the composition that joins them, and last
the one derived value the module computes for itself.

<!-- fragment «the-prompt-core» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="1-279" parent="source-prompt" -->
<!-- insert «core-header» -->
<!-- insert «core-imports» -->
<!-- insert «core-prefix» -->
<!-- insert «core-skill-name» -->
<!-- insert «core-load-instruction» -->
<!-- insert «core-runtime-facts» -->
<!-- insert «core-signalling-contract» -->
<!-- insert «core-mandate» -->
<!-- insert «core-compose» -->
<!-- insert «core-stated-vcs» -->
<!-- /fragment -->

<a id="the-header-and-the-closure"></a>
## The header, and the word the test is closed on

Forty lines, and they are the chapter. The module states its rule, closes it,
says what the closure costs, and names the one coupling it cannot close.

<!-- fragment «core-header» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="1-42" parent="the-prompt-core" -->
````rust
//! The **guaranteed core** — the whole of `${prompt}`.
//!
//! Three driver-authored parts and no methodology: an imperative naming the
//! `grove-<kind>` skill, the runtime facts, and grove's own signalling contract
//! (`docs/specs/module-decomposition.md`, decisions 9 and 10). What earns a
//! place here is settled by the **too-late test**: a sentence rides `${prompt}`
//! only if its failure mode is one the skill cannot repair, because by the time
//! the skill could speak the moment has passed. Three shapes pass — a fact only
//! the driver holds, the instruction to open the skill, and the mechanism the
//! session's last action drives — and the test is closed on the word *fact*:
//!
//! > A driver fact is a **launch-varying value** that the methodology cannot
//! > know at authoring time. Its static meaning, and every normative consequence
//! > of it, stay in the skill.
//!
//! That closure is why the runtime facts below are bare values. *This selection
//! is authoritative*, *do not probe for the version control* — both are rules
//! with counterparts in the shipped spine (`skills/looper/plugins/looper/skills/grove/SKILL.md`,
//! *What the driver settled before your session*), and restating either here
//! would be the second source this design exists to avoid.
//!
//! **The prose drift surface is zero bytes, and it is now zero by construction
//! rather than by assertion.** This module reads nothing: the whole template is
//! driver prose, so there is no embedded content for a Rust literal to drift
//! from and no per-kind content decision to keep in step. That is what
//! `prompt-names-the-kind-k18` deleted — `reference_file`'s nineteen-to-ten
//! `match`, `ending_file`'s nineteen-to-two one, the `${locations}` slot, and
//! with all three this module's dependency on `crate::methodology`. The driver
//! now interprets a kind **nowhere**: it renders the kind's own label into a
//! skill name and stops.
//!
//! **One coupling remains, and it is not closeable from here.** The prompt names
//! a `grove-<kind>` skill, and the user's chosen delivery route has to supply
//! it (`docs/adr/homebrew-installs-skills-and-ravel-delivers-them.md`). Nothing in this
//! workspace can check what a machine supplies, so the assertion available is
//! over the shipped set, and it lives in `tests/prompt.rs`. The residue is
//! answered in the prompt itself, because a missing skill cannot state it: the
//! load instruction says what to do when the named skill cannot be found or
//! read (`docs/specs/codex-skill-provisioning.md`, *Installation and
//! bootstrap*). Grove also states its version, so a session can see which
//! guidance it needs.

````
<!-- /fragment -->

Read the block quotation at lines 12 to 14 as the load-bearing sentence. Every
other statement in the file follows from it, and two of them are worth checking
rather than reading.

**"This module reads nothing" is structural, and it is stronger than it looks.**
There is no `fs`, no `include_str!`, no path and no I/O anywhere in the 279
lines — and, enumerated, there is also **not one conditional**. The word `if`
occurs three times, `else` and `match` twice each, and **all seven are prose**: `if` and `else` in
comment text and inside the prompt's own wording, and the two `match`es only in
the header sentence naming the two this module no longer has. A module with no
branch
cannot make a per-kind content decision, which is the property the header claims
and the shape of `compose` at the end of the chapter confirms.

**The two rules it names as deliberately absent are in the spine, and a test
holds them there.** *This selection is authoritative* and *do not probe for the
version control* both have counterparts under *What the driver settled before
your session* in `skills/looper/plugins/looper/skills/grove/SKILL.md`, where the spine states
that the mandate is authoritative and that the stated VCS is definitive.
`the_spine_carries_the_two_rules_the_core_sheds` is the assertion, and it is one
of the six tests in the file that never compose anything — which is why it is
also one that passes in a workspace copy with no jj repository in it.

**What this block cites, it cites correctly on all but one count — and only the
enumeration shows which.** Counted across all 279 lines, the block carries
**nineteen** citations to a document or an anchored record: seven to
`docs/specs/module-decomposition.md`, naming four distinct decisions (4, 5, 9 and
10); two each to `skills/looper/plugins/looper/skills/grove/SKILL.md`,
`docs/specs/codex-skill-provisioning.md`, `crates/grove-loop/tests/prompt.rs`
and `docs/ARCHITECTURE.md` anchors; one each to
`docs/adr/homebrew-installs-skills-and-ravel-delivers-them.md` and
`docs/research/wording-micro-test.md`; one to
`docs/common-loading-acceptance-record.md`; and one to a methodology rule id.
`claude-force-stop-report-k136` added the record citation to a count of
eighteen. `grove-skill-mandate-k22` kept that count, but changed three
citations. The two to `skills/looper/README.md` and one to the spine went with the
fixed namespace, and the delivery decision and specification replaced them. Two grove task keys — `prompt-names-the-kind-k18`
and `open-kind-k20` — date changes rather than cite arguments, and one code span
names a module this workspace no longer has; both fall outside that count and are
read below.
**Eighteen of the nineteen resolve and support the sentence that cites them** —
decision 9 carries `Mandate`'s four fields and `compose`'s signature as
written source, and its own paragraph on the provisioning gap is nearly this
header's wording. The one that did not is at line 268, and the last section of
this chapter reads it. That census is worth taking because chapter 16 found a name that
resolved to nothing, and because this file cites more heavily than that one.

**The module name in that sentence is deliberately not a link, and `cargo doc` is
why.**
`crate::methodology` is written as a plain code span, and it is the one name in
this block that resolves to nothing. The prose around it is true: a `methodology`
module is exactly what `prompt-names-the-kind-k18` deleted, along with the two
`match`es and the `${locations}` slot the same sentence lists. Until
`unresolved-doc-links-k151` it was spelled as an intra-doc link, and it was one of
the crate's five unresolved ones — the sentence was right and the link was broken
*because* the sentence was right, so rustdoc rendered the target text literally
and warned. **The repair was to unlink rather than to re-point**, and that is the
part worth keeping: there is no module to point at, so any path spelled here would
be a second broken link wearing a resolvable shape. A code span says the name and
claims nothing about where it lives. Nothing in `scripts/check.sh` runs `cargo
doc`, so nothing failed either way — the warning was the whole of the report, and
it is gone.

**The coupling the header ends on is the one it cannot close, and the honesty is
the point.** The prompt names a `grove-<kind>` skill, and whether a machine
supplies it depends on the delivery route the user chose. The binary reads
neither route. What a `cargo test` can reach is the *shipped* set — this working
tree's own `skills/looper/plugins/looper` — and that is where the assertion lives:
`every_kind_names_a_skill_the_plugin_ships` walks the plugin's own skill
directories, asserts that every one but the bare `grove` spine is a
`grove-<kind>`, and then checks that the name `skill_name` renders for each of
those kinds is a directory that exists. It composes nothing — the coupling is
between the renderer and the directory listing, not between a prompt and a file —
and `the_skill_set_claim_fails_on_a_kind_the_plugin_does_not_ship` is its
control, so the sweep is shown capable of failing.

Neither test can say anything about what a machine supplies. The header answers
that residue in the prompt itself: the load instruction says what a session does
when it cannot find or read the named skill. That sentence passes the too-late
test more plainly than any other, because the skill it would otherwise live in
is the thing that is missing. The header also points at grove stating its
version, so a session can see which guidance it needs, which is decision 10's
inversion arriving one paragraph early.

<a id="what-it-imports"></a>
## Three types, and no runner

Two `use` lines, three types, and the module's whole outward dependence is in
them.

<!-- fragment «core-imports» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="43-46" parent="the-prompt-core" -->
````rust
use crate::{Handle, Kind};

use jj_workspace::Workspace;

````
<!-- /fragment -->

Two of the three are chapter 3's, and the third is another crate's. The absence
is the striking part. No launcher crate appears in this module. Yet this
module builds a string that exists only to be handed to the command that
`ravel_job` launches.

This module hands the runner nothing. It returns a `String` to its caller.
Chapter 19's `session_prompt` passes it on.

<a id="one-prefix"></a>
## One prefix, and the namespace it no longer spells

The first of the module's two names, and the only `const` here that is not one
of the prompt's three parts.

<!-- fragment «core-prefix» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="47-55" parent="the-prompt-core" -->
````rust
/// The prefix every kind skill's name carries.
///
/// This is a convention of skill names, not a plugin namespace. A kind skill
/// can ship in any plugin or skill directory, and the plugin that supplies it
/// decides its native namespace (`docs/specs/codex-skill-provisioning.md`,
/// *Launch and compatibility*). The prompt therefore names only the bare skill.
/// `tests/prompt.rs` holds this prefix against the shipped skill directories.
pub const SKILL_PREFIX: &str = "grove";

````
<!-- /fragment -->

The constant was once `PLUGIN`, and it had a second use. The load instruction
spelled the skill twice — bare, and as `grove:grove-<kind>` for a harness that
namespaces plugin components — and one constant held both halves to one target.
That justification ended with the namespaced spelling. A kind skill can move to
another pack, and the plugin that supplies it then decides its namespace. A
fixed `grove:` alias would address nothing after such a move, so the prompt now
names only the bare skill. It tells the session to use whatever namespace its
harness actually installed the skill under.

What is left is a naming convention: every kind skill's name starts with
`grove-`. `SKILL_PREFIX` names that convention and nothing else. The rename
matters because the old name claimed a plugin, and the prompt no longer refers
to one.

**`pub`, and reached from nowhere in production.** Enumerated across the
workspace, `SKILL_PREFIX` and `skill_name` have no consumer outside this file
except `crates/grove-loop/tests/prompt.rs`; and `lib.rs` re-exports only
`compose` and `Mandate` from this module, not these two. What makes the tests'
access legal is `pub mod prompt` in the library root. What the `pub` buys is an
out-of-process suite's ability to name the convention without hard-coding it.

The suite once held this constant against the marketplace entry's declared
`name`, because the namespaced half of every load instruction used it. That test
went with the namespaced half. `the_prompt_names_no_fixed_plugin_namespace`
replaces it with the opposite claim: no composed prompt names its skill under any
`<plugin>:` qualifier. `the_namespace_claim_finds_a_qualified_alias` is its
control, and it finds the alias the old instruction spelled.

<a id="a-rendering-not-an-interpretation"></a>
## A rendering, not an interpretation

The second name, and the only function in the file besides `compose` and the
value it computes at the end.

<!-- fragment «core-skill-name» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="56-66" parent="the-prompt-core" -->
````rust
/// The skill a session of `kind` is told to load: the per-kind skill, named for
/// the kind's own label.
///
/// **This is a rendering, not an interpretation.** Nothing here branches on
/// which kind it is, which is the whole of what decision 5 asked for: grove
/// names a kind only where grove writes the leaf, and the last two places that
/// *interpreted* one were the two `match`es this replaces.
pub fn skill_name(kind: &Kind) -> String {
    format!("{SKILL_PREFIX}-{}", kind.label())
}

````
<!-- /fragment -->

Three lines of body, and the doc comment above them is longer than the function
because the argument is about what the function does *not* do. Decision 5 of
`docs/specs/module-decomposition.md` is titled *Grove names a kind only where
grove writes the leaf*, and this is the last place in the driver that had to be
changed for that to be true.

The claim generalises, and it holds under enumeration. `loop_driver.rs` calls
`label()` three times, each time for a diagnostic's argument, and none of the
three is a branch. The one other use hands `Ravel` its `--kind`. It sits in
`session_command::lifecycle`, and it is not a branch either. Together with this module's zero conditionals, *the driver interprets a
kind nowhere* is a statement about code that can be checked rather than a
statement of intent. The crate does still know that two kind tokens are reserved,
but that is chapter 4's grammar refusing a name, not the driver reading one.

<a id="part-one"></a>
## Part 1 — the load instruction, and the element that was measured

Part 1 is forty-six lines of doc comment over an eighteen-line constant — the
longest argument in the file, ahead of the module header's forty-one — because
its wording was partly tested rather than reasoned, and because the rest of it
answers what the test could not.

<!-- fragment «core-load-instruction» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="67-131" parent="the-prompt-core" -->
````rust
/// **Part 1 — the load instruction.** First, because it is the first action.
///
/// The wording descends from `docs/research/wording-micro-test.md`, *The winning
/// wording*, and carries the two elements of it that survive the plugin:
///
/// * **One imperative naming one target.** The driver resolved the kind before
///   the session existed, so the session performs no selection and has nothing
///   to defer. This is the element the test measured as load-bearing: the
///   control opened `SKILL.md` in 9 of 10 sessions and reached its kind's
///   *procedure* only after starting work, in every session of both arms. The
///   test's imperative named two targets because the methodology was one skill
///   with a routing table; the plugin gives each kind its own skill, so one
///   target is now the whole procedure and the property is preserved rather than
///   weakened.
/// * **An ordering clause that enumerates the tempting alternatives.** The
///   enumeration is what makes an ordering clause bite; "read this first"
///   without it is advice.
///
/// **The target is the bare skill name, with no namespace.** The prompt once
/// spelled a fixed `grove:` namespace beside it. A pack move can change the
/// plugin that supplies a kind skill without changing the kind, so a fixed
/// alias would point at nothing. The instruction tells the session to use the
/// namespace under which the skill is actually installed, and Grove keeps no
/// kind-to-plugin map. A name with "load" is a name request: with no native
/// copy, the agent can find the same name in directories Ravel supplies.
///
/// **"First" is qualified with "after any mandatory guidance".** Ravel's
/// directory delivery can place mandatory reads before the caller's block, and
/// an unqualified "first" would contradict that order.
///
/// **The missing-guidance rule rides here, because the missing skill cannot
/// state it.** A session that cannot find or read its skill reports that in a
/// visible reply, leaves the leaf live, records no teardown and runs the
/// launch's exact force-stop command. A report with no defined ending could
/// otherwise relaunch the same live leaf indefinitely. Part 3 keeps the
/// force-stop mechanism and its result meaning, so this part states only when
/// to use it. It still names the visible reply, because a load can fail before
/// the session reads part 3.
///
/// **The third measured element is gone with the thing it described.** The
/// provisioned directories rode this instruction by absolute path, and no
/// directory is provisioned any more. The gap is recorded rather than argued
/// away (`docs/specs/module-decomposition.md`, decision 9): a harness with a
/// skill-loading affordance is unaffected, one without loses its fallback, and
/// the reopen condition is a session that cannot reach the methodology by the
/// affordance alone.
const LOAD_INSTRUCTION: &str = "\
**Load the `{skill}` skill now.** Your kind is `{kind}`; Grove resolved
that before this session existed, so there is no selection for you to make.
This is the bare skill name. If your harness requires a plugin namespace, use
the namespace under which `{skill}` is actually installed. Do not assume one.

Do this **first**, after any mandatory guidance and before anything else you
might reach for: before reading the task file, before running any `grove-llm`
verb, before looking at `.grove/`, before inspecting the working tree, and
before answering a question.

If you cannot find or read `{skill}`, report that its guidance is missing or
unreadable. Give that report in a visible reply to the human, as its own step
before the force-stop call. Leave the task live: do not retire the leaf, record
a teardown or run the continue command below. Run this exact force-stop command
as your last action instead:
`{force_stop_command}`
";

````
<!-- /fragment -->

The provenance is unusual for this crate: the wording was **measured**, not
argued, and `docs/research/wording-micro-test.md` is the record. Its finding is
sharper than *sessions did not read the skill*. The control opened `SKILL.md` in
9 of 10 sessions and every control session in both arms eventually reached its
kind's reference file; what failed, in **every** session, was reading the
*procedure* before starting work — four of them bundling the read into the same
shell call as a `grove-llm` verb or a `.grove/` read. So the defect was deferral,
not omission, and one imperative naming one target is what removes the thing to
defer.

Two of the three measured elements survive in the 932 bytes above, and the
comment is careful about what changed under the third. The micro-test's winning
wording named *two* targets — the skill and its reference file — because the
methodology was then one skill with a routing table; the plugin gives each kind
its own skill, so one target is now the whole procedure. That is the property
preserved under a smaller instruction, and the comment says so rather than
claiming the test measured what is written here.

The element that left is visible by comparing the two texts. The winning wording
carried a third paragraph naming the provisioned skill directories by absolute
path, as a fallback for a harness with no skill-loading affordance. Nothing is
provisioned any more, so the paragraph went with the thing it described, and the
gap is **recorded** — a harness with the affordance is unaffected, one without has
no fallback, and the reopen condition is a session that cannot reach the
methodology by the affordance alone. That sentence is decision 9's own, nearly
word for word, which is the file's habit: where a record already argues a cost, the
comment cites and does not re-argue.

`the_load_instruction_says_the_kind_was_already_resolved` is the test, and it
asserts on the rendered instruction per shipped kind rather than on the template.

**Three clauses were added after the measurement, and each answers a delivery
change rather than a wording question.** The first names the bare skill and
leaves the native namespace to the plugin that supplies it, as the previous
section reads. The second qualifies *first* with *after any mandatory guidance*.
Ravel's directory delivery can order mandatory reads before the caller's block,
and an unqualified *first* would contradict that order. The ordering clause
still enumerates the same tempting alternatives, and the enumeration is the
element the micro-test measured.

The third is the missing-guidance paragraph, and it is the one sentence here
that no skill could carry. A session that cannot find or read its skill reports
that in a visible reply. It then leaves the leaf live, records no teardown and
runs the launch's exact force-stop command. The paragraph names the visible
reply itself, because a load can fail before the session reads part 3.

Without that rule, a session could end on the ordinary
continue command, and the driver would relaunch the same live leaf without end.
The fixture in `crates/grove/tests/native_skill_delivery.rs` drives this through a
real loop with actual Ravel. It shows one launch, a force-stop and a live leaf,
and then a repaired rerun of the same handle.
`the_load_instruction_states_the_missing_guidance_force_stop` pins the
paragraph per shipped kind, and
`the_missing_guidance_rule_carries_this_launchs_command` is its control. The
paragraph names when to force-stop. Part 3 still owns what a force-stop means.

<a id="part-two"></a>
## Part 2 — three values, and the tail that left

Part 2 is the shortest of the three, and the closure on *fact* is why.

<!-- fragment «core-runtime-facts» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="132-149" parent="the-prompt-core" -->
````rust
/// **Part 2 — the runtime facts.** Three launch-varying values and no normative
/// tail; see this module's header for why the tail left.
///
/// The version is the third, and it is what
/// `docs/specs/module-decomposition.md`'s decision 10 inverts the compatibility
/// check onto: the machinery states what it is, and the methodology decides
/// whether that is good enough. A value in the prompt needs no command to
/// succeed and cannot fail — where a verb would need the CLI on `PATH` and would
/// fire only if the session thought to run it, which is exactly the deferred
/// read the micro-test measured.
const RUNTIME_FACTS: &str = "\
Grove mandate: the leaf selected for this session is `{handle}`.

Version control: {stated_vcs}.

Grove version: {version}.
";

````
<!-- /fragment -->

The whole template is 124 bytes and three substitutions, which is what the
closure on *fact* buys: a launch-varying value each, and not one sentence saying
what any of them means. The handle is chapter 3's projection, the stated VCS is
computed at the bottom of this file, and the version is the workspace's own.

The third is where a design decision is visible in a line of text. Decision 10 —
*Grove publishes its version in the prompt* — inverts a compatibility check:
rather than the methodology asking the machinery whether it is new enough, the
machinery states what it is and the methodology decides. The comment gives the
mechanical reason for choosing a value over a verb, and it is the micro-test's
finding again in another costume: a verb would need the CLI on `PATH` and would
fire only if the session thought to run it, which is the deferred read the test
measured. A value in the prompt needs no command to succeed and cannot fail.

`the_runtime_facts_restate_no_rule_the_skill_owns` is the structure brief's pin
for this chapter and for the outcome's third question, and
`the_prompt_publishes_the_release_version_the_version_flag_renders` holds the
version against what `grove --version` prints — the fallback the decision keeps,
explicitly not as the mechanism.

<a id="part-three"></a>
## Part 3 — one text for every kind

Part 3 supplies the ending mechanism and caller-owned result meanings for
every kind. The kind's skill decides which ending its work calls for.

<!-- fragment «core-signalling-contract» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="150-196" parent="the-prompt-core" -->
````rust
/// **Part 3 — grove's own signalling contract.** Last, because it describes the
/// last action.
///
/// One text for every kind: Ravel owns process supervision and opaque result
/// transport, while Grove reads the public result after reap. The kind's
/// ending remains the sentence's object; the exact ending command is supplied.
/// A finish records teardown separately before publishing the same result.
/// A finish whose skill is unread can publish only that result after deleting
/// the tree, causing a relaunch. Decision 9 records that residue and its reopen
/// condition: a continue result after an unrecorded teardown.
///
/// **A force-stop states its reason in a visible reply, before the call.** An
/// agent writes its closing reply after its last tool call, and no step follows
/// a force-stop. In three trial runs, Claude Code therefore put an accurate
/// report in a thinking block, directly before the force-stop call
/// (`docs/common-loading-acceptance-record.md`). The rule passes the too-late
/// test, because it governs the mechanism of the last action. Only this
/// contract states that mechanism, and a session whose skill is missing can
/// read no other source. A normal ending asks for no reply.
const SIGNALLING_CONTRACT: &str = "\
**Signal.** Your kind's skill states how this session ends. After retirement and
commit (including any settled parent cascade), run this exact command as your
**last action — then do nothing else**:
`{ending_command}`
A finish session first runs `grove-llm record-teardown`, then the same command.
To force-stop the sequence without acknowledging completion, first state the
reason in a visible reply to the human, as its own step. Reasoning alone is not
that reply, because the human may not see it. No step follows the force-stop
call. Then, as your last action instead, run this exact command:
`{force_stop_command}`. Remaining live work is resumable by rerunning Grove;
force-stop does not retire a leaf.
Ravel finds the enclosing session from inherited process context, terminates and
reaps its managed group, and returns Grove's opaque result unchanged.
Grove interprets it only after reap and epoch invalidation. Driver interruption
takes precedence, then successful Ravel status with exactly `grove-force-stop`
stops without completion even if teardown was recorded. Otherwise a recorded
teardown finishes; absent teardown, successful status and exactly
`grove-continue` continue with fresh context only after the group is gone.
Without a supported result the
loop stops with the leaf live; ending a turn in an interactive harness may leave
it waiting at its prompt. A crash or Ctrl-C can end the harness without a result.
Outside a Ravel session, `end-session` refuses; it needs no session ID argument.
The ending command in this launch prompt governs this session. Legacy sessions
launched by Grove 22.1.0 through dispatch keep their original
`harness-dispatch exit` command and channel, including admission and teardown.
";

````
<!-- /fragment -->

This is the largest of the three parts. Its ending command varies with the
canonical Ravel path resolved for the launch. Grove states a fact about the
process tree: an interactive harness can remain at its prompt without publishing
completion, leaving Ravel and Grove waiting. Ravel owns the managed process's
channel and escalation; Grove owns returned-result interpretation.

The kind's ending remains the object, with exact continue and force-stop
commands subordinate to it. Grove supplies those instructions and meanings; Ravel
returns the argument unchanged after cleanup. A finish first records teardown
with `grove-llm record-teardown`. Driver interruption takes precedence, then
successful exact force-stop overrides teardown without restoring a removed tree.
Teardown otherwise finishes regardless of the supervisor's result or status.
A successful exact continuation advances only when no teardown is recorded.
Original live-v22 sessions retain the ending named in their original prompt.

**A force-stop states its reason in a visible reply, before the call.** The
continue path needs no report, because the work is the evidence. A force-stop
leaves work undone, so the human needs the reason. An agent usually writes its
closing reply after its last tool call, but no step follows a force-stop. In
three Claude Code trials, the agent therefore wrote an accurate report in a
thinking block, directly before the call. The human saw no reply.

The contract now orders the reply first, as its own step, and says why reasoning
is not that reply. `a_force_stop_states_its_reason_in_a_visible_reply_before_the_call`
pins the sentence, and it also holds that no other sentence of the contract
asks for a reply.

The accepted residue remains a finish whose skill is unread and whose teardown
is not recorded before the exit signal. The loop cannot infer confirmation from
`.grove/` being absent. Grove's prompt tests pin its supplied ending command and
teardown instructions. Ravel's channel/escalation controls belong to Ravel's
runtime evidence. The shipped skills use the exact command in the launch prompt;
Grove's CLI exposes the separate teardown record operation.

<a id="what-one-launch-varies"></a>
## Everything one launch varies

The mandate fields, and the doc comment on each names the owner of the thing rather
than explaining it.

<!-- fragment «core-mandate» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="197-223" parent="the-prompt-core" -->
````rust
/// Everything one launch varies, and the whole of what composition reads.
///
/// The shape is `docs/specs/module-decomposition.md`'s, decision 9. `kind` is
/// borrowed rather than owned: it became a validated token holding a `String` at
/// `open-kind-k20`, and a mandate is read once and dropped.
pub struct Mandate<'a> {
    /// The selected leaf's stable handle. Held as the owning type rather than as
    /// a rendered string: a handle is a projection of a name and the name's
    /// owner does the projecting (`docs/specs/module-decomposition.md`,
    /// decision 4). This module composes text and spells no grammar of its own.
    pub handle: &'a Handle,
    /// The selected leaf's kind — rendered into a skill name, never interpreted.
    pub kind: &'a Kind,
    /// The resolved jj workspace the session will run in. The **value** the
    /// prompt states the version control from, so no session ever detects it
    /// (`docs/ARCHITECTURE.md#symmetric-vcs-rule`).
    pub workspace: &'a Workspace,
    /// Grove's published release version — the workspace's single version, which
    /// orders and means something to a human. `grove --version` renders the same
    /// value and remains as a fallback, not as the mechanism.
    pub version: &'a str,
    /// Exact shell command built from this launch's once-resolved Ravel path.
    pub ending_command: &'a str,
    /// Exact force-stop command built from the same resolved executable.
    pub force_stop_command: &'a str,
}

````
<!-- /fragment -->

The fields are decision 9's, and unusually the record carries them as
written source rather than as prose: the `Mandate` struct in
`docs/specs/module-decomposition.md` has these fields in this order, beside
`pub fn compose(mandate: &Mandate<'_>) -> String`. So *the shape is the record's*
is checkable by reading the record.

Each field's doc comment names the owner of the thing rather than describing it,
which is what *do not restate* looks like when the module writes it itself. The
handle is held as the owning type because a handle is a projection of a name and
the name's owner does the projecting; the workspace is here as a **value**, not as
a capability to detect anything; the version is the workspace's single release
version, chosen because it orders and means something to a human. And `kind` is
borrowed rather than owned for a reason that dates a change: it became a validated
token holding a `String` at `open-kind-k20`, and a mandate is read once and
dropped.

<a id="composition"></a>
## Composition, and the deletion that made it infallible

The function the whole module exists for, and the only place its three parts
meet.

<!-- fragment «core-compose» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="224-256" parent="the-prompt-core" -->
````rust
/// Compose the whole of `${prompt}` for one launch.
///
/// Three parts in the session's own timeline order — load instruction, runtime
/// facts, signalling contract — joined by a blank line, for every kind.
///
/// **Infallible**, which is the shape of the deletion rather than a convenience:
/// composition used to read the embed and could fail on a path the corpus did
/// not carry. It reads nothing now, so there is no launch left to fail.
pub fn compose(mandate: &Mandate<'_>) -> String {
    // The command is substituted last, so a path that contains a template
    // token is not expanded again.
    let load = LOAD_INSTRUCTION
        .replace("{skill}", &skill_name(mandate.kind))
        .replace("{kind}", mandate.kind.label())
        .replace("{force_stop_command}", mandate.force_stop_command);
    let facts = RUNTIME_FACTS
        .replace("{handle}", &mandate.handle.to_string())
        .replace("{stated_vcs}", &stated_vcs(mandate.workspace))
        .replace("{version}", mandate.version);

    [
        load,
        facts,
        // Substitute only template text; literal paths may contain either token.
        SIGNALLING_CONTRACT
            .split("{ending_command}")
            .map(|part| part.replace("{force_stop_command}", mandate.force_stop_command))
            .collect::<Vec<_>>()
            .join(mandate.ending_command),
    ]
    .join("\n")
}

````
<!-- /fragment -->

Three substitutions on the load instruction, three on the runtime facts, and the
contract joined around its two commands. The three plain `//` lines are the only
comments `cargo doc` cannot see in this root. They record one ordering rule
twice: a launch's commands are substituted after the template's own tokens, so
an executable path that happens to contain a token is not expanded again.
`ending_commands_preserve_template_tokens_in_the_selected_path` holds that for
both commands. **Infallible is checkable and it is
absolute**: enumerated, the whole 279-line root contains no `Result`, no `?`, no
`unwrap`, no `expect`, no `panic!` and no `bail!`. There is no error type here and
no failure path to test, which is why this chapter has no refusal arms to
attribute and no mutation to run over them — the two instruments Part V has leaned
on hardest have nothing to bite on, and that absence is the deletion's shape
rather than a gap in the evidence.

`the_prompt_is_three_parts_in_the_sessions_own_timeline_order` is the structure
brief's first pin and the one test in the file that could catch an addition. It
does not sweep for substrings: it reassembles the prompt from its parts and
compares the whole, so a driver-authored sentence added anywhere — an
introduction, a footer, a restated rule — fails it even though every `contains`
assertion in the file would still pass. That is the *and nothing else* claim,
which is the half of the rule that a positive check cannot make.

`no_placeholder_survives_composition` is its complement from underneath: a
substitution that stopped matching would leave `{handle}` or `{skill}` in the
output, and a prompt with a literal brace in it would state a fact no one
resolved.

The sizes are worth a paragraph, because the module is judged against a number
and because what moves the number is instructive. With the kind `impl`, a
handle of `plan-k1`, Homebrew's Ravel path and this checkout's root, a composed
prompt runs about 3,000 bytes. That is roughly three quarters of the suite's
4 KiB alarm. The growth since this chapter first measured it comes mostly from
the missing-guidance paragraph, the longer signalling contract and the
force-stop reply rule.

**The kind's label appears four times per prompt**: three times inside the skill name and once on
its own. What
moves the absolute figure most is the workspace root, which the stated VCS
renders in full, and the Ravel path, which both commands render twice. So the
launch-varying values that push this module toward its alarm are paths, not
kinds. The alarm lives in the suite rather than the build deliberately, because
it measures a judgement against an admittedly arbitrary number and failing a
contributor's build on that is a gate this design declines to erect.
`every_kinds_prompt_stays_under_the_size_alarm` is the sweep and
`the_size_alarm_fires_on_an_oversized_prompt` is its control.

<a id="the-value-and-the-clause"></a>
## The value, and the clause that went to the skill

The last item, and the only value this module computes rather than receives.

<!-- fragment «core-stated-vcs» owner="too-late-to-say-later" source="crates/grove-loop/src/prompt.rs" lines="257-279" parent="the-prompt-core" -->
````rust
/// The **value** that states this working tree's VCS to the session.
///
/// The fact is the driver's: the workspace resolved before this session existed.
/// Only the session re-derived it, and re-derived it badly — a harness banner
/// computed from `.git` alone reads a jj workspace as no repository at all, and
/// detection carried as skill instructions is skippable, so a session that never
/// loaded them commits with Git in a jj tree and bypasses the operation log.
///
/// **Two elements, and the third one left**: identity and the resolved root, and
/// no *do not probe for it*. That clause is a normative consequence of a value,
/// and the closed fact test hands every such consequence to the skill — the
/// spine's `stated-vcs-is-definitive` states it, and stating it here again
/// would be the second source the core exists to avoid.
///
/// Still deliberately **not** the commit-boundary commands — those live in the
/// methodology's Commit step, and a copy here would drift across the build
/// boundary (`docs/ARCHITECTURE.md#the-boundary-is-a-build-not-a-commit`).
fn stated_vcs(workspace: &Workspace) -> String {
    format!(
        "this working tree is jj-enabled (jj workspace root: `{}`)",
        workspace.root().display()
    )
}
````
<!-- /fragment -->

Six lines of body under seventeen of argument, and the argument is the book's
spine in miniature: the fact is the driver's, and only the session was
re-deriving it — badly. A harness banner computed from `.git` alone reads a jj
workspace as no repository at all, and detection carried as skill instructions is
skippable, so a session that never loaded them commits with Git in a jj tree and
bypasses the operation log. `docs/ARCHITECTURE.md#symmetric-vcs-rule` argues
exactly that, and the section's own residue marker names this sentence's subject.

**Two elements, and the third one left — and the third is where the closure on
*fact* does its work.** The [rendered value](../../../CONTEXT.md#stated-vcs)
carries identity and the resolved root — *this working tree is jj-enabled*, and
the workspace root. What it does not carry
is *do not probe for it*, because that is a normative consequence of a value, and
the closed test hands every such consequence to the skill. The clause is not lost;
it is one rung up, and the spine's *do not re-derive which lane this working tree
is on* is where a session meets it.

**The record naming that rule once did not resolve, and it was the one address in
the block no instrument checks.** The comment attributes the shed clause to
`stated-vcs-is-definitive`, and the methodology's rule inventory —
`skills/looper/plugins/looper/conformance/rules.tsv`, 182 rows whose ids are unique across the
file — carries exactly that id, owned by `grove/SKILL.md`. As this chapter first
read it the comment spelled it `skill-stated-vcs-is-definitive`, and no id in the
inventory begins with `skill-`. So the claim was true twice over — the rule
exists, and the spine's own text states it — and only the identifier was wrong,
by one prefix. `prompt-rule-id-prefix-k174` dropped the prefix, and because
removing six characters cannot lengthen a line the file stayed at 245 lines: no
ownership range, manifest `lines` value or fragment range on this page moved
then.

**The prefix was not the inventory's own earlier grain, which is the first thing
a repair here has to rule out.** That file's header does record a regrading — but
of its *owner* column, which used to be written skill-relative and stopped being
unambiguous once every kind owned a file called `SKILL.md`. That is the second
column, not the first, and it never licensed a `skill-` id. The prefix belongs to
a namespace the changelog still carries: the composed methodology's units, which
were spelled `skill-bootstrap`, `skill-do-not-pick-again`, `skill-finish-cycle`
in the era before `content/` was deleted at `delete-provisioning-k19`. Their
stems differ from the rule ids that state the same things today —
`bootstrap-order`, `no-second-pick` — so the broken token was a unit prefix over
a rule stem, and named nothing under either scheme. It is also the only rule-id
citation in any crate's `src/`: enumerating every backticked kebab-case token
under `crates/*/src` and resolving each against the 169 ids returns this one and
nothing else. The suites cite the inventory more freely — ten ids across
`composition_guidance.rs`, `commit_guidance.rs` and `plugin_fallback.rs` — and
every one of those resolves; run over every `.rs` file in the workspace, the same
enumeration now returns no token that becomes an inventory id when a leading
segment is dropped. The repair had one site because there was only ever one.

**And it sat in the blind spot of every instrument this book has used.** It is
not an intra-doc link, so `cargo doc` is silent; it is not a Markdown link, so no
link sweep sees it; and it is not an `ADR <slug>` citation, so
`every_adr_citation_names_a_decision_record` does not read it either. It was
found by enumerating the block's backticked tokens and resolving each one, which
is the only procedure that finds this class — the class chapter 16 met in a
comment naming a reader called `probe_lease_holder`, a name resolving to nothing
and repaired there since. `unresolved-doc-links-k151` repaired the other broken
address in this same root, the link at line 28.

**And one clause the module keeps out on a different ground.** The
commit-boundary commands are *not* here, and the reason cited is
`docs/ARCHITECTURE.md#the-boundary-is-a-build-not-a-commit`: a running driver is
the build already in memory and never re-execs, so a change to the prompt reaches
no session in the same loop. A copy of the methodology's Commit step embedded in
this file would drift across exactly that boundary, and the section argues it in
those terms. That citation holds.

<a id="what-could-not-move-here"></a>
## What could not move

The book's three questions, asked of the smallest root in Part V. That ranking
is an enumeration rather than an impression, and it is worth writing down because
the unit is the trap that caught chapter 16: Part V's roots run `driver_lease.rs`
1,383, `loop_driver.rs` 742 and `prompt.rs` **279**,
and its owned blocks run 819, 615, 564 and 279. `prompt.rs` is last in both
lists, and because this chapter owns a whole unsplit root there is no
unit under which that changes.

**On the way in — the names.** Almost nothing, and the almost is the interesting
part. This module spells no grammar: it takes a `Handle` and a `Kind` already
parsed, renders the handle through the type that owns it, and turns a kind's label
into a skill name with a `format!`. The one name it does own is `SKILL_PREFIX`,
the `grove-` convention every kind skill's name follows. It once owned a plugin
namespace as well, and gave it up because a namespace belongs to whichever plugin
supplies the skill. The cost is the outcome's: a chosen value stated where a
reader can find it, held against the shipped skill directories by the suite and
by nothing else.

**On the way through — the preconditions.** None. Enumerated across the crate's
Rust roots — counting the lines that match `Result`, `?`, `bail!`,
`unwrap`, `expect` or `panic!` once `//` comments are stripped — `prompt.rs` is
the **only one with no fallible construct at all**, and it is a zero rather than
a minimum: the next lowest root carries four, and the two heaviest carry 257
apiece. The precondition work happened upstream — the lease admitted the driver,
the walk chose the leaf — and composition is what happens once none of it can
fail. The outcome's second cost, *the check
must run against the same snapshot the operation then plans from*, is discharged
here by there being nothing left to check: `loop_driver.rs` reads the selection
once and does not recompute it before the spawn, so the mandate the prompt states
is the same value every other consumer of that read was given.

**On the way out — the policy.** This chapter's
answer is a **test** rather than a value. Grove chooses what
a session is told at the moment it can still be told anything, and the too-late
test is what bounds that choice: a sentence earns the channel only when its
failure mode is one the skill cannot repair. Closing the test on *fact* is what
stops it from growing — a driver fact is a launch-varying value, and every
normative consequence of a value stays in the skill — and the visible price is
paid in three places on this page: a rule shed to the spine at `stated_vcs`, an
ending deferred to the kind's skill in part 3, and a compatibility check inverted
into a bare version string in part 2. Each of those is a sentence grove could have
written into every prompt and chose not to.

**And the thing this chapter is really for.** The other three chapters of Part V
are about a runner's authority. They say who holds the lease, which calls it
admits, and how a session is launched and ended. This one is about a **channel**.
A channel poses one question: what has to be said now because it cannot be said
later? Nothing beneath this layer could answer it.

`ravel_job` starts a command and knows nothing about sessions. `jj-workspace`
resolves a workspace and knows nothing about what the answer is for. The store
has no word for a kind at all.

The too-late test could not move, because it is a judgement about a methodology
that the crate deliberately does not contain. The module owns a judgement that it
cannot check. So it writes the judgement down and
closes it on a definition. It keeps 176 lines of comment prose that argue why each absent
sentence has somewhere better to be.

[Previous: Which calls the lease admits](17-the-epoch.md) | [Contents](README.md) | [Next: The loop](19-the-loop.md)
