# explicit-terms-k141

## Goal

Bring the shared writing rules into line with the owner's rule on explicit
words, before the cleanup of the research skills reads them. When a term is
unclear, a text uses a more explicit word, and it does not add a definition.

## Context

- The running log of `requirements-decisions-k84` holds the owner's words.
  Lesson L132 of `launcher/docs/documentation-lessons.md` records the rule.
- Two shared texts resolve an unclear term with an explanation today:
  - `skills/writing/docs/clarity-reviewer.md`, the section "A project term
    stays only where the person needs it". A needed term gets a plain
    explanation there.
  - The rule `domain-terms` in `references/words.md` of the
    `technical-communication` skill, with its test of need.
- Grove's rule for questions to the human is in Grove's core. The cleanup of
  Grove's core changes it, so this task leaves it as it is.

## Done when

- The clarity reviewer's instructions tell the reviewer to mark a defined
  term that a more explicit word could replace.
- The rule `domain-terms` prefers a more explicit word to a defined term, in
  text that a person reads. A coined term stays only with a reason.
- Each reworded pinned statement has its new row in the writing folder's
  conformance manifest. Its retired wording is in the list of removed
  paraphrases.
- The writing folder's checks and the root `check` pass.
- As the last act of the work, a `review-impl` with the slug
  `explicit-terms` is cut with `leaf-insert` on the next sibling entry.

## Notes

- The owner's reason concerns people. A person who works in several domains
  at once does not keep each domain's defined terms in mind. Skill files are
  text that a person reads, because the corpus review judges them as clear
  for a person.

## Decisions (running log)

**The scope is text that a person reads.** The writing skill puts skill files
under text for other models. The old test of need applied only to text for
the human, so it did not reach skill files. The task's notes say that a person
reads skill files too. So the new rule names text that a person reads, such as
a reply, a document or a skill file. Text that only a model reads keeps the
glossary rule, with a definition at first use.

**A known field name is an explicit word.** The rule still prefers the name of
the field, such as "queue", to a description. The rule targets terms that a
project or a writer invented, which a person must learn.

**No manifest row changes.** No conformance manifest of any folder pins a
statement of the two texts. A sweep of all 207 pinned phrases found one hit in
the clarity reviewer. It is a quotation of Grove's house style in a map table,
and this task does not change it. The same sweep finds 3 phrases in `grove-draft`, as
a control.

**Three more places change with the rule.** The record of intended semantics
of `technical-communication` states the old test of need, so it changes too.
The project-verb condition in `references/words.md` cites the test of need, so
it changes too. The clarity reviewer's question items mark an instruction that
skips a definition. An instruction that uses a more explicit word would fail
that check, so the item states that it passes. Grove's own question rule stays
as it is, as the task's context directs.

**The lessons map gains L132 only.** The clarity reviewer's map lists lessons
L01 to L130. L131, L133 and L134 are also missing from it. Mapping them needs
judgement about checks, outside this task, so the report passes them on.
