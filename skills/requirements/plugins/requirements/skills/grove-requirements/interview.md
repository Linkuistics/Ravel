<!-- adapted from mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/productivity/grilling/SKILL.md and
     skills/engineering/domain-modeling/SKILL.md) — MIT licensed; see
     LICENSES/mattpocock-skills.LICENSE -->
<!-- The two upstream skills are fused on purpose. Grove has no invocation from
     one skill to another, so a split would be cosmetic. -->
<!-- The upstream wrappers `<supporting-info>` and `<what-to-do>` are gone. The
     interview text speaks to the agent about the human, in Grove's voice. -->
<!-- Upstream also carried sections on the glossary, on the placement of ADRs
     and on test seams. Grove states each of those rules once, elsewhere: the
     glossary rules in CONTEXT-FORMAT.md, the placement of ADRs in
     ADR-FORMAT.md, the timing of the seam check in this skill's SKILL.md, and
     what a seam is and where the agreement is recorded in SPEC-FORMAT.md. This
     file points to them and does not restate them. -->

# The full interview of a `requirements` session

**This is a procedure reached on a condition, not a standing instruction.**
A `requirements` session runs it to settle open questions with the human.
This skill's `SKILL.md` decides whether this session's open questions meet the
threshold for the full interview. Read the threshold there. Below that
threshold, nothing on this page runs. When the leaf meets the threshold, this
is the procedure.

## The interview

Interview the human relentlessly about every aspect of the plan under
discussion, until you reach a shared understanding. Walk down each branch of
the design tree: each decision, then each decision that depends on it. Resolve
the dependencies between decisions one by one. For each question, give your
recommended answer.

Ask the questions one at a time. Wait for the human's feedback on each
question before you continue. Several questions at once bewilder the human.

If you can find a *fact* by exploring the codebase, look it up instead of
asking the human. The *decisions* belong to the human. Put each decision to
the human, and wait for their answer.

Record each decision in the task file's running log as it settles, as Grove's
common skill directs. Wait until the human confirms that you share an
understanding. Only then write decisions into a spec, a decision record or a
brief, and add leaves to the task tree.

## Discuss concrete scenarios

When the discussion turns to domain relationships, stress-test them with
specific scenarios. Invent scenarios that probe edge cases. Make the human
state the boundaries between concepts precisely.

## The files that hold the rules for what the interview writes

The interview writes into artifacts. One file states the rules of each
artifact, and a session opens that file before it writes the artifact. The
`grove` skill holds each file, except this skill's own `SKILL.md`:

- How to resolve a term, challenge a term that conflicts with the glossary and
  sharpen a fuzzy term: `CONTEXT-FORMAT.md`.
- When to offer a decision record (an ADR), and where records live in a
  repository with one domain context or several: `ADR-FORMAT.md`.
- How to put the test seams to the human while they are here: this skill's
  `SKILL.md`. `SPEC-FORMAT.md` says where to record the agreement.
