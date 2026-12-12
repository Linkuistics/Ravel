# clarity-kind-k211

**Integrates:** clarity-kind-k210

## Goal

Triage the findings of the review of the new `clarity-review` kind. Read the
findings from the commit of `clarity-kind-k210`, not from this task's body.
Apply only the corrections that meet the agreed acceptance or material-risk
threshold.

## Context

- The implementation is `clarity-kind-k74`, at commit `96f83ad7`.
- Its reader instructions came from the part before "Sources" in
  `skills/communication/docs/clarity-reviewer.md` at `990e13d6`.
- The contract is the record of intended semantics in
  `skills/communication/docs/semantics/grove-clarity-review.md` and the
  owner's running log on `clarity-kind-k74`.
- The review is inspection evidence with two fresh model reads. It ran no
  test, build, lint, format or full session of the kind.

## Done when

- Each finding has a disposition supported by its source, under the
  integration procedure.
- Any surviving correction agrees with the contract and the source
  evidence. The operative instructions, records and pinned wording agree
  if a correction reaches them.
- Relevant checks pass, and the report distinguishes their results from
  model reads and from unmeasured human comprehension.

## Notes

This bounded integration directly serves the existing corpus-review and
provenance acceptance. Optional wording observations impose no new repair
obligation. No new evaluation campaign or adversarial round is required
merely to triage this report.

## Decisions (running log)

**The source revision is wrong (F1).** At `c0b3465a` the lessons end at L130,
the writing sitting has yet to run and the communication paths do not
exist. Use `96f83ad7` for the lessons through L155, the communication
files and the completed sitting. Keep the original revision for the
reader checkpoint and the review method. The source map must let a
maintainer recover the evidence for the new checks.

**The review summary misattributes a judgement (F2).** The review in
`e7f5fabc` compared six explanations with their respective records.
Finding 3 in `a74c9793` asks what
agreement on a criticism can establish. The three readers in `ce8a0cbc`
each read a different skill. Keep these results distinct and attribute
the reason for one reader to the kind itself. The reader instructions
and the policy stay as agreed.

**Keep the evidence about readers specific.** The account in `25fe0f20`
reports questions about existing text, so “added nothing” overstates
what that review established. The twelve readers in `39e51e98` illustrate
how one review can cover many skills with one reader for each.

**The other observations do not block acceptance.** The skill explicitly
asks for human input when the text is missing. The examples identify
the intended record, and the observation category excludes untouched
passages that block nothing. The invented example supplied evidence
about the reader's checks only.

The table shows no dedicated integration,
while the skill gives an explicit fallback. The declaration label
differs from the usual convention, but the handle still reaches the
integration and Grove does not parse the label. Leave these wording
choices unchanged.
