# skill-renames-k178

## Goal

Put to the owner a new name for each existing skill of the product, by the
owner's rule for names.

## Context

- The owner's rule and words, in the running log of `looper-decisions-k100`,
  the follow-ups on names.
- The names that the sitting already decided: `communicating-clearly`,
  `asking-a-person-to-decide`, `drawing-figures`, `writing-documents`,
  `recording-decisions`, `writing-specs` and `keeping-the-glossary`.
- The names that `practices-move-k176` decided for the engineering folder:
  `maintaining-a-taskfile`, `checking-a-repository-wide-claim`,
  `taking-a-measurement` and `supervising-delegated-work`.

## Done when

- The owner decided a name for each existing general skill of the product, or
  kept a name with a reason.
- The skill of each kind of session and the common skill keep their names.
  The owner decides whether the family skills, `editorial-family` and
  `research-family`, keep theirs.
- The running log records each name in the owner's words.

## Notes

- Each rename changes users' configurations, the skills that load it, the
  conformance manifests and the records of the regression screen. The
  question states that cost with each name.
- The design folder's sitting decides no names. So this task covers that
  folder too.
- `skill-renames-k179` applies the names.
- On 9 December 2026, the owner changed `keeping-a-taskfile` to
  `maintaining-a-taskfile`, with the words "to 'maintain' is better than to
  'keep'". Ask whether `keeping-the-glossary` becomes
  `maintaining-the-glossary` too.

## Decisions (running log)

**The owner's earlier choices stand.** In the follow-ups on names in
`looper-decisions-k100`, the owner gave this reason on 9 December 2026.

> I would like to rename existing skills to keep things consistent.

The same reply chose `communicating-clearly` and
`asking-a-person-to-decide`. The sitting also settled `drawing-figures`,
`writing-documents`, `recording-decisions` and `writing-specs`.
`decision-records` has already merged into `recording-decisions`.
Grove finds the common skill and the skills of its session kinds by name,
so `grove` and the `grove-<kind>` names stand.

In `practices-move-k176` the owner chose four skills and changed one verb.

> A, four skills.
>
> the proposed are ok except that to 'maintain' is better than to 'keep'.

The four names are `maintaining-a-taskfile`,
`checking-a-repository-wide-claim`, `taking-a-measurement` and
`supervising-delegated-work`. That reply reopened the earlier choice of
`keeping-the-glossary` for this sitting.

**Scope and order.** This is the session's reading. The inventory uses the
`skills` and `craft` roots of the product's seven sources. It includes
`configure-grove` and `visual-design-discussion`, which live beside the
skills of the session kinds. The owner left `decomposition-design` to
Linkuistics/Ravel#9 in question 4 of `grove-move-k54`.

The naming rule is settled. Each remaining general name can change on its
own. The six languages share one pattern. The two family names share one
rule in the pack spec. No group of three questions has interdependent
answers, so the full interview does not apply. The choice about the family
rule needs the owner's own sentence because the spec states that rule.

The owner chose a fresh reader for each question in
`requirements-decisions-k84`. The running log takes each answer as it
settles. The next task, `skill-renames-k179`, applies the agreed names.

**The three rehearsals.** Each reader identified the decision and the
consequences of the options. The questions now make three details explicit.
Both recommendations to keep a name are open to change. Choosing activities
for the family skills takes both proposed names unless the owner gives
alternatives. The test question distinguishes a change in a skill's own
text from a change in the location of a dependency.

**The approved general names.** The owner's reply below covers every row.
For each rename, a user whose configuration selects that name must update
it or the launch can fail. The application must update each skill that loads
it, each conformance manifest and each record of the regression screen
that refers to it. A name that stays costs no migration.

| Current name | Approved activity |
| --- | --- |
| `keeping-the-glossary` | `maintaining-the-glossary` |
| `technical-communication` | `writing-in-controlled-english` |
| `configure-grove` | `configuring-grove-session-launches` |
| `cli-tool-design` | `designing-command-line-tools-for-ai-agents` |
| `codebase-design` | `designing-code-structure-and-interfaces` |
| `model-led-development` | `choosing-design-checks-and-implementing-from-checked-models` |
| `visual-design-discussion` | `discussing-designs-with-diagrams` |
| `doubt-driven-development` | `challenging-decisions-during-development` |
| `simplify-project` | `simplifying-a-repository-while-preserving-its-contracts` |
| `coding-style-bash` | `applying-bash-coding-conventions` |
| `coding-style-elixir` | `applying-elixir-coding-conventions` |
| `coding-style-python` | `applying-python-coding-conventions` |
| `coding-style-rust` | `applying-rust-coding-conventions` |
| `coding-style-swift` | `applying-swift-coding-conventions` |
| `coding-style-typescript` | `applying-typescript-coding-conventions` |

The glossary needs ongoing maintenance, as the Taskfile does. The writing
rules teach controlled English. A design check can be a type check. When
a formal model earns its place, the developer implements from the checked
model. The six language skills give defaults and respect the project's
own settings.

Keep `writing-code-walkthroughs`, which names the task directly, and
`using-codebase-memory`, which names the tool that the model operates.

**The proposal for the family skills.** The section "The family procedure"
in `looper/docs/specs/external-pack-contract.md` requires the name
`<family>-family`. The suffix shows the grouping. The session recommends
changing that rule to name the activity instead. The four editorial stages
would load `coordinating-editorial-stages` in place of `editorial-family`.
The two research sessions would load `surveying-literature-and-prior-art`
in place of `research-family`. The procedures and the session kinds stay
the same.

**Evidence for the checks.** The pack checks follow instructions to load a
skill. The root check reads packs through Ravel and exercises the regression
runner with stand-ins. The session found two places where a rename needs
particular care.

- `skills/scripts/pack-form.py` builds the list of sources for Ravel from
  `PACKS`. It omits `process`. The process folder checks its rules, but
  this check of the names that Ravel delivers misses the glossary. Include
  that source when checking the glossary rename.
- `skills/scripts/regression-screen/harness.py` uses the test identifier
  for the directory it installs and the name it selects. Ravel requires
  the name in each file to agree with its directory. A mapping of the
  source path alone cannot meet both rules. Keep the frozen identifiers,
  tasks and historical paths intact. Check the names that each version
  actually installs and loads.

The first estimate counted each change to a declared name or an
instruction to load another skill as a change to the tested text.
All the proposed changes together reach the writing rules, Python, the
challenge to a decision and the draft stage. The draft names
`editorial-family` directly. The schedule in question 6 of
`review-method-k29` costs 72 sessions on Claude Code and 18 on Codex, plus
judging. Only the references need a check for a location change alone.

**The owner approved the names on 12 December 2026.** The owner wrote
"I like all of your name suggestions" and continued in the next message.

> `maintaining-the-glossary`. And yes, the skills should describe
> activities, which is what a skill is IMO. I'm sure however that we can
> do the renaming in massively less than 90 real sessions - I do it by
> searching, eliminating the false hits, then bulk applying.

The approval covers each row of the table above, including
`keeping-the-glossary` to `maintaining-the-glossary`. Keep
`writing-code-walkthroughs` and `using-codebase-memory` for the reasons
above.

The owner's sentence about activities settles the rule for shared skills
in the pack spec. Replace the requirement for `<family>-family` with the
activity rule. Keep the rule that reserves `grove-` for session kinds.

| Current name | Approved activity |
| --- | --- |
| `editorial-family` | `coordinating-editorial-stages` |
| `research-family` | `surveying-literature-and-prior-art` |

**How to apply the names.** Follow the owner's method in
`skill-renames-k179`. Search for each old name, classify the hits and
apply the replacements in bulk to the current references. Preserve
historical paths, provenance, quotations and frozen test inputs. Check
each remaining hit against its reason to stay.

For example, `doubt-driven-development` in the credit to
`addyosmani/agent-skills` names the upstream skill. The file
`technical-communication/off` in the user's state directory turns off
the writing rules. Changing its path would turn them back on for users
who disabled them. Both spellings stay in those uses. In contrast, the
draft stage requests the shared editorial procedure by its current name,
so that request changes.

**The cost of testing is separate from the cost of editing.** The rename
fits one implementation task followed by its review. The 90 sessions
belong to the separate comparison of model behaviour. The original
estimate counted changes to the skill's declared name as changes of text
under the rerun rule in the corpus brief. The owner's reply settles how
to edit the files and questions the cost.

The follow-up proposes an exception for this rename alone. In a comparison
copy, reverse only approved substitutions at the verified sites. Compare
each tested skill with its tree before the rename, byte for byte. Check
that Ravel delivers the renamed skills and that their loads reach the
same targets. An unrelated edit must fail the comparison, and a stale
load must fail the reference check. The local checks and review stand
under either option. They cannot show whether the new names alone affect
a model. The fresh reader identified that limit and both options.

**A dry run on matching lines.** The search covered the four tested skill
directories. Of 26 matching lines, seven name the upstream skill, the
state directory or a directory of design documents. In memory, reversing
the proposed substitutions restored the other 19 lines exactly. Changing
"Then load" to "Then skip" as well in the draft instruction failed that
comparison. The file digests matched before and after the search. This
checks the method on those lines only. The actual edit and the check of
what Ravel delivers belong to the application.

**The owner approved the one-time exception.** Asked whether to use the
exception above for verified changes of names alone, the owner answered
"Yes".

For these renames only, skip the real comparison for each screened skill
that passes both checks. Keep the automated checks and the planned
adversarial review. A broken reference needs a repair. Any further change
to a screened skill's instructions still requires that skill's usual
comparison. The earlier reports describe the versions they measured.
They give no evidence of how a model responds to the new names.
