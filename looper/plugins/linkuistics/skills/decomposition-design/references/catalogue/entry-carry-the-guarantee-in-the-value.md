---
id: carry-the-guarantee-in-the-value
substantive-revision: 3
title: Carry the guarantee in the value (parse, don't validate; make illegal states unrepresentable)
kind: re-conception
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [parse don't validate, make illegal states unrepresentable]
conditional: [checkability, requirement, transition]
---

# Carry the guarantee in the value

Adapted from rows C16 and C17 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis merges as row EK5.8. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

The mechanism has two deliveries. **Parse at the boundary** (C16) replaces a
check that returns nothing with one that returns a restricted value. **A
variant per state** (C17) replaces flags and optional fields governed by an
implicit rule with one case per state, each carrying only its own fields. Both
restrict what can be built, so a value's existence carries the guarantee.

Where the operations that now take the restricted value were never published,
the move keeps every promise. Where a published operation narrows its accepted
input, or a published representation loses states, the provider stops
delivering the outcome it promised for the excluded input, even when every
known caller is inside the change, has moved or none is known, since the
promise was published whoever currently uses it. A raw wrapper that stays
offered keeps only the outcomes it still delivers, such as its own report of
invalid input; the narrowed operation's dropped outcome is not preserved by the
wrapper's presence. That branch earns no preservation credit for the dropped
outcome, and its [requirement change](#requirement-change) record must be
complete before the move is applied there.

## Selection

**Entanglement.** A check establishes a fact about some data, such as "this
list is not empty" or "this record's courier field is set only while it is in
transit". Afterwards, the data is passed on in a form that could equally hold
data that fails the check. Every consumer further on either checks again,
guards against the impossible case, or relies on remembering that someone
checked earlier. Checking any consumer means finding where the fact was
established and confirming that no path skips it.

### Route: caller-obligation

**Choose when:** A named fact about some data is established by a check or by
an implicit field rule; consumers downstream re-check it, guard against its
failure, or depend on it without being able to see that it holds; the fact is
a property of the data itself, which stays true for as long as the value
exists; and the language or a module boundary can restrict construction of the
value to the code that establishes the fact. Where a published operation's
accepted input would narrow, or a published representation would lose states,
its owner also authorises the recorded
[requirement change](#requirement-change), whoever currently passes the
excluded input. Check
[the preconditions](#conditions), especially the intrinsic-fact condition and
the accepted-input condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The restricted representation and the removed re-checks are King's and
Minsky's via DM C16 and C17. The intrinsic-fact condition is DM-B's
remote-resource limit, stated generally.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several consumers each
re-check the same fact, or each carry a guard for its failure, they duplicate a
protocol, which gives `yes`. A single consumer that relies on a fact
established far away, or one reader of an implicit field rule, pays the cost
without duplicating anything, which can give `no`. The move applies in both
cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Each consumer currently owns a copy of the check, or
relies on another party's check without being able to see it. Afterwards, the
parser or constructor owns establishing the fact, and the representation keeps
it. A responsibility that several parties held separately comes under one
owner. Nothing now under one owner is separated, so the current-unit regroup
counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: the same validity check, or a guard such as "cannot
  happen: list is empty", appears in several functions that each receive data
  someone has already validated.
- `caller-obligation`: a record carries a status flag and several optional
  fields, and every reader tests the flag before reading a field, because
  which fields are set depends on the status by a rule that no type states.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The fact is intrinsic to the data: once it holds for a value, nothing outside the value can make it false while the value exists | Well-formedness | State the fact and ask what could falsify it. A fact about external state that can change, such as a remote resource's availability, a file's presence or a permission, cannot be carried by a value (DM-B). Leave that check where the state is acted on ([Assign each condition to its authority](entry-assign-obligation-to-its-authority.md)) |
| Construction can be restricted to the parser or constructor, by the type system or by a module boundary that only it can cross | Well-formedness | Name the mechanism that stops other code building an unchecked value, and every other path that builds one, such as deserialisation, reflection or a public raw constructor. The guarantee depends on the type system (DM C16, C17). If construction cannot be restricted, state the fact as a precondition instead ([State pre- and postconditions](entry-state-pre-and-postconditions.md)) |
| The parser accepts exactly what the check accepted, and each state the old representation allowed and consumers treated as valid has a case | Preservation | Compare the parser's accepted inputs with the old check's, and map each valid old record to its case. An input or state that consumers handled normally before, but that the new representation cannot hold, is a narrowed promise |
| The value is used after the check by consumers who re-check it, guard it, or rely on it at a distance | Quality | Count those consumers and their guards. Construction and conversion cost is weighed against them. An unsupported prediction makes this a probe candidate |
| Narrowing a published operation's accepted input, or a published representation, is authorised | Authority | Where the operation or representation was published and had a defined outcome for the excluded input, or the representation held the excluded states, its owner decides, and the [requirement change record](#requirement-change) is completed first. That holds even when every known consumer is inside the change or has moved, or none is known: the promise was published whoever passes raw input or builds the old representation now. Calling the outcome or the states an incidental choice does not move the decision from the contract owner. Where the operation was never published, or the excluded input already violated a stated precondition, record that finding instead |

**Contraindications and alternatives.** If the fact concerns external state
that can change, do not parse it into a value. The value would go stale, and
the owner of that state should check it and act in one step
([Assign each condition to its authority](entry-assign-obligation-to-its-authority.md)).
If the type system cannot express the restriction and no module boundary can
enforce it, state the fact as a precondition that consumers can rely on
([State pre- and postconditions](entry-state-pre-and-postconditions.md)). King
names cases where making every illegal state unrepresentable is impractical.
If only one function checks the value and uses it at once, leave the design as
it is: the type adds conversions and removes no work.

**Near miss.** A seat-booking flow checks that a seat is free and then passes a
`FreeSeat` value to the payment step, so that payment does not re-check.
It looks like parsing into a value that carries its guarantee. But another
customer can take the seat between the check and the payment, and the value
still says "free". The distinguishing fact is that availability is external
state, not a property of the value, which is the intrinsic-fact condition.
Keep the check where the seat is taken, as one step at the seat's owner.

**Forces.** Downstream code needs no re-checks, and invalid combinations cannot
be built. Construction and conversion cost more, and the guarantee is only as
strong as the type system or the boundary that restricts construction. A value
can carry only facts about itself. (DM C16, C17)

## Application

1. The designer names the fact, the check or rule that establishes it, and
   every consumer that re-checks it, guards it or relies on it.
2. The designer confirms that the fact is intrinsic to the data, and names the
   mechanism that will restrict construction, with every path that builds the
   value.
3. The parser or constructor is written so that it returns the restricted value
   or reports the failure that the old check reported. For a variant per state,
   each case is defined with exactly the fields that its state has.
4. The designer compares the new accepted inputs or cases with the old ones,
   input by input and state by state.
5. Consumers move one at a time: each takes the restricted value, and its
   re-check or guard is removed.
6. A raw form that was never published is then removed. A published raw form
   stays until the requirement change record authorises its retirement, whoever
   still calls it and even when every known caller has moved or none is known.

**Transition (conditional field).** A published operation is about to take the
restricted value, or a published representation is about to lose states, and
consumers outside the change may pass raw input or build the old
representation. Publish the parser and the narrowed operation beside the raw
one. The raw operation becomes a wrapper: it parses, reports the same outcome
that it reported before for invalid input, and delegates. Both the raw
operation alone and all three together are supported stopping states, and the
wrapper keeps the old promise. Consumers migrate one at a time. The end
condition says when the owner may retire the raw operation, never whether a
record is owed: retiring it, or narrowing the operation it wraps, drops the
published outcome whoever has moved. The owner retires it only after the
requirement change record is complete and the owner's decision is recorded; an
inventory that shows no consumer still needs it informs that decision and does
not replace it. For a published record type, provide conversions in both
directions until readers and writers have moved, and stop offering the old
representation only on the same record and decision.

**Verification benefit (conditional field).** The property is the named fact,
for every value of the restricted type. The boundary is the parser or
constructor. It is checked once, against the old check's accepted inputs, and
consumers' proofs take the fact from the type rather than re-deriving it.
Where the type system is used, an attempt to build an unchecked value outside
the constructor is refused before any run. Where a module boundary is used, the
fact is as strong as that boundary. The composition obligations that remain are
that every construction path goes through the parser, and that consumers that
need facts outside the type still check them. No count of removed checks shows
a saving.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory only when a published
operation narrows its accepted input to the restricted value, or a published
representation loses states, and the operation or type had a defined outcome
for the excluded input, such as a validation error. The trigger is publication,
not the consumer inventory: the record is mandatory even when every known
caller is inside the change, has moved to the restricted value or none is
known, since the promise was published whoever currently uses it. Where the
operation or type was never published, or the excluded input already violated a
stated precondition, record that finding instead and leave the rest empty. A
raw form that stays offered exempts only the published elements it still
delivers; the narrowed operation's own dropped outcome is recorded all the
same. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that dropping the outcome does not pass for a
simplification.

- **Current promise:** the operation's published outcome for invalid input, as
  stated, or the states that the published representation can hold, and any
  observed behaviour consumers rely on beyond the statement, such as the
  message or the order in which errors are reported.
- **Proposed revision:** the narrowed operation's contract and the parser's,
  with the dropped outcome or the excluded states named.
- **Classification:** whether accepting and reporting on raw input, or holding
  the excluded states, is a required user outcome, an external compatibility
  constraint, an incidental choice or a proposed revision (DM C58), and the
  evidence. A still-published promise needs its contract owner's decision even
  if labelled an incidental choice. Only an evidenced never-published
  incidental choice, or an authorised revision, lets this branch proceed. A
  never-published outcome the operation was owed to deliver still needs its
  accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried consumer that passes raw input or
  builds the old representation, what it relies on, and whether calling the
  parser first meets that need; and any whose use the inventory cannot see, or
  the finding that none is known. An empty inventory does not make the record
  empty.
- **Authorising owner:** the party who owns the operation's or type's published
  contract, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep the raw operation as a parsing
  wrapper beside the narrowed one, for as long as the published outcome is
  offered; restrict only the internal consumers and leave the published form
  as it is; or leave the design as it is. Register these as alternatives
  before the revision is chosen.

## Result

**Contracts.** The parser or constructor either returns a value that satisfies
the fact or reports the failure that the old check reported. Consumers take the
restricted value and rely on the fact without checking it. For a variant per
state, each case carries exactly its own fields, and a consumer handles each
case. Where a published operation was narrowed, the requirement record names
the dropped outcome, who authorised it, and the raw operation's retirement
condition, which says when the form may be retired and not whether the record
is owed.

**Preserved obligations.** Preserve the set of accepted inputs, the failure
reported for each rejected input, every consumer's behaviour on valid inputs,
and every published outcome for invalid input, through the wrapper while it
exists.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Establish the fact | Moved from the old check and from consumers' copies into the parser or constructor, once | The parser and the old check agree on every input |
| Re-check or guard the fact downstream | Removed from each migrated consumer: no party still owes it | Each consumer's behaviour on valid inputs, before and after |
| Keep the fact true while the value exists | Introduced for the representation, discharged by the type system or the module boundary | An attempt to build or change an unchecked value outside the constructor is refused |
| Build values only through the parser | Introduced for every producer, including deserialisation and test fixtures | Review of each construction path |
| Report invalid input | Moved to the parser where the operation was never published. Where it was published, kept by the raw wrapper while it exists, and dropped from the narrowed operation, and from the wrapper when that is retired, on the owner's recorded authorisation, with no preservation credit, even when every known caller has moved or none is known | The requirement record and the owner's decision; the consumer inventory shows who must move, not whether a record is owed |
| Handle each state's fields | Moved from the implicit rule each reader applied into the case that carries them; each consumer handles every case | Exhaustiveness where the language checks it, otherwise review |

**Costs and failure modes.** Parsing and converting cost more code and time at
the boundary. A path that builds the value without the parser, such as
deserialisation, silently removes the guarantee. A fact that can go stale gives
consumers false confidence, which is worse than the re-check it replaced. A
restricted type that other components must adopt spreads through their
interfaces too.

## Check and recovery

Check **preservation** by comparing the parser with the old check over the same
inputs: both accept the same inputs and report the same failures. Map each
valid old record to its case and back. Then compare each migrated consumer's
behaviour on valid inputs before and after. These are proposed checks, not
results.

Check **improvement** by counting the re-checks and guards that remain among
the migrated consumers, which should be none, and by trying to build an
unchecked value outside the constructor. Falsifiers are a consumer that still
re-checks, a construction path that bypasses the parser, a fact that
changes after the value is built, and a published operation or representation
narrowed or retired with no requirement record because no consumer was known,
or because every known one had moved.

**Inverse/recovery.** While the raw operation exists, consumers move back to
it, and nothing else changes. Widening the internal consumers back to the raw
form restores their re-checks. After a published raw operation is retired,
restoring it is an interface change for consumers and follows the transition in
reverse, and offering the dropped outcome again is itself a recorded decision of
its contract owner.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | One function checks the value and uses it at once, or the conversion cost exceeds the removed checks |
| `alternative-to` | [State pre- and postconditions](entry-state-pre-and-postconditions.md) | The type system and module boundaries cannot restrict construction: state the fact as a precondition instead |
| `alternative-to` | [Assign each condition to its authority](entry-assign-obligation-to-its-authority.md) | The fact concerns external state that can change: the state's owner checks and acts in one step |
| `alternative-to` | Keep the raw operation as a parsing wrapper beside the narrowed one (unlinked) | A published operation promised an outcome for invalid input, whoever passes raw input now; the wrapper delivers it for as long as it is offered |
| `inverse-of` | Widen the representation back to the raw form (unlinked) | The restriction excluded input or states that consumers needed; an interface change once published |

## Evidence

**Origin.** Adapted from DM's C16 and C17 transformations, merged as the
synthesis's row EK5.8. The routing predicate, preconditions, near miss, cases
and field structure are our synthesis. They are not quotations or claims that
the cited authors endorsed this entry. No source code, diagram or long passage
is reproduced.

| Claim | Support and limits |
|---|---|
| Parsing into a restricted representation returns evidence in a value, so construction supplies the guarantee and downstream code needs no re-checks | DM C16 reports King 2019 (A). Both underlying surveys cite King (DM-A row 16; DM-B M2), so DM marks the strand **shared (correlated)**: it must not be cited as corroborated (DM §6.1) |
| Replacing flags and optional fields with a variant per state stops invalid combinations being built | DM C17 reports Minsky 2011 (A/R), whose example replaces a connection-state record with five optional fields. One survey only (DM-A row 17) |
| The two rows are one mechanism with two deliveries | Survey and synthesis inference, following the synthesis row EK5.8. King's advice to push the burden of proof upward is quoted by DM-A beside Minsky's example; the merge is not a claim either author makes |
| The move depends on the type system, and King names cases where it is impractical | DM C16 and C17; DM-A row 16 |
| The intrinsic-fact precondition: a value cannot guarantee that external state stays as it was | DM-B M2's stated limit, that an immutable value cannot guarantee a remote resource remains available, generalised here. The generalisation is new synthesis |
| The construction-path precondition, the published-input branch and its dropped outcome | New synthesis, applying DM C58's classification and the requirement-field pattern settled by `seed-contract-weakening-k142`. The branch is triggered by publication, not by the consumer inventory, as the guide's Conditional fields rule states, and a retained raw wrapper preserves only the outcomes it still delivers, not the narrowed operation's dropped one; no source is cited for that trigger |
| The routing answer, boundary effect and near miss | New synthesis |
| A domain value type is catalogued as a refactoring, driven by primitive obsession | Fowler's Replace Primitive with Object, aliases Replace Data Value with Object and Replace Type Code with Class (card; summary access): "We find many programmers are curiously reluctant to create their own fundamental types which are useful for their domain—such as money, coordinates, or ranges." (*Refactoring* 2nd ed. ch. 3). Schwentner's Replace Primitive with Value Object (full access): "Many systems excessively use primitive types to express value-like domain concepts."; "Make sure the class is both identity-less and immutable.", then validation and arithmetic move into it. Kerievsky's Replace Type Code with Class (online summary). Via the catalogue-moves register, CM-46 (A). Our reading: only the step that moves validation into the type is this entry's mechanism. The trigger is an unexpressed domain concept, not consumers re-checking a fact, so the names give no alias, and the identity-less, immutable value is [stop exposing a mutable representation](entry-stop-exposing-a-mutable-representation.md)'s value-object delivery |
| Consumers can move to the value type one at a time | Schwentner: "Stepwise use the new value class where sofar a primitive type was used." (Replace Primitive with Value Object; the source's spelling). Via the catalogue-moves register, CM-46 (A). Supports the Transition field |
| The same trigger is catalogued as a design smell | Suryanarayana, Samarthyam & Sharma's Missing Abstraction (*Refactoring for Software Design Smells* 3.1; summary access, the book not read): "This smell arises when clumps of data or encoded strings are used instead of creating a class or an interface." Via the catalogue-smells register, CS-36 (A). Consistent with the reading in the row on the domain value type, that the trigger is a concept with no type of its own, and no more. It supports no field: the sentence names no fact that consumers re-check and says nothing on whether they do, so it shows no clause of the route, and the smell's names give no alias |
| **Recorded, not adopted:** primitive obsession or a data clump as a signal, with what studies of those smells found | No signal of this entry names a clump or a primitive type, and adding one would widen the signals. Fowler's test for a clump, "A good test is to consider deleting one of the data values. If you did this, would the others make any sense?" (*Refactoring* 2nd ed. ch. 3), asks whether values belong together, not whether a fact about them is re-checked. The catalogue-smells register's CS-36 gives findings on the smells, here under its three kinds. *Agreement:* Hall, Zhang, Bowes & Sun 2014, on three systems: "generally agreement levels between tools, between tools and humans, and even between humans were poor." The record also reports a kappa of 0.05 between two tools on Data Clumps; that figure is not a quotation, and the register's table of agreement studies does not repeat it. *Measured effect:* "Data Clumps reduced faults in Apache and Eclipse but increased faults in ArgoUML" (the same study); Yamashita 2013 found Data Clump associated with fewer reported maintenance problems, as the register reports it (one project, six developers). *Judged intended:* the row below. Via CS-36, §4.2 and §4.4 (M for the two studies). Each finding is about the smell where a tool or a person reported it, and the record's Empty field says that it holds no evidence for the move. The findings are recorded with the refusal and are cited neither for nor against this entry's claims. The signals are unchanged |
| **Recorded, not adopted:** an encoding chosen for speed as a near miss | Arcelli Fontana, Dietrich, Walter, Yamashita & Zanoni 2016 list structures that a detector flags and that follow from a deliberate decision. One class is imposed by an optimisation: "An example is the use of integer bit flags to encode state." Via the catalogue-smells register, CS-36 and §4.3 (A: a meta-synthesis with no rates), which proposes its classes as near misses. A reader could take the route to hold for flags that encode state, which the second signal resembles. No clause of the route denies the case, and no well-formedness or preservation precondition does. The source gives one example, and no observation that tells such an encoding from another. So it is not adopted; the evidence register's disposition for CS-36 gives the test. **Where this entry is silent:** the class turns on the cost, in time or space, of the representation in use. This entry counts the cost of construction and conversion (the quality precondition, the baseline relation, the Forces and the Costs). It says that King names cases where the restriction is impractical, and not which. It states no run-time or space cost of a restricted type. The near miss and the costs are unchanged |
| **Recorded, not adopted:** a trust region's edge as the place where construction is restricted | Wirfs-Brock's tutorial notes (pp. 31 to 32; full access by the record): "Objects in the same trust region communicate collegially", and an object that receives a message from outside its region "may make initial checks, then only pass along known good requests to others." Via the catalogue-coordination register, CC-31 (A), which proposes the region's edge as where construction is restricted. Read against the route: an interior that relies on the edge's check is the route's consumer that depends on a fact without being able to see that it holds, and an edge that only checked requests cross is the construction-restriction precondition's module boundary. The sentences are consistent with that delivery, and no more. They do not say that a party outside the region can reach the interior only through the edge, which the precondition needs. The requests they speak of are "well-formed or timely" (the sentence that [assign each condition to its authority](entry-assign-obligation-to-its-authority.md) records), and by our reading only the first is a fact about the request that stays true, which the intrinsic-fact precondition asks. Nygard's Fail Fast would "move those validity checks into the domain objects or an application facade" (via the same register, CC-35; R), and the register infers that he and Wirfs-Brock agree where the facade is the edge (its §4.9). That sentence names neither a fact that consumers re-check nor restricted construction, and supports no field. No delivery, precondition, signal or alias is added |
| Construction can establish a condition before handing the result to consumers | Evans's [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), Factories, printed p. 18, and Gamma/Helm/Johnson/Vlissides's [Abstract Factory](https://www.informit.com/articles/article.aspx?p=1398599), Motivation and Consequences (fresh bounded reads; A), via catalogue-solutions CS-15. General-form consistency with the existing constructor's establishment duty only. Evans assigns complete aggregate construction and invariant enforcement to a factory; GoF selects related products through one family factory. Neither qualifies this entry's intrinsic lifetime fact, every construction path, downstream re-checks or accepted-input preservation. Aggregate validity at creation is not continued invariant custody, and family selection is not a restricted value representation. No factory alias, new delivery, guarantee, selection clause or efficacy claim is adopted |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.3 rows C16 and C17, §6.1 and its
criteria table. Also used: the underlying `docs/research/decomposition-moves-a.md`
rows 16 and 17 and its representation notes quoting King and describing
Minsky's example, and `docs/research/decomposition-moves-b.md` row M2. Access
here is survey-mediated, with no fresh read of King or Minsky. No primary text
is quoted beyond the surveys' short quotations.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-46 and
§1 (access and licences). Its access was full for Schwentner's web catalogue
and summary for Fowler's card, the chapter 3 excerpt and Kerievsky's online
entry. The quotations are the register's, which it checked against its saved
source texts. Schwentner's catalogue carries no licence and the books are
summarise-only, so nothing here adapts their wording. The register finds no
trade-off or inverse in any of the three.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-36,
§1, §4.2 to §4.4 and §9. Its access was summary for the design-smell book,
with no chapter read; the record does not say which of the register's summary
sources holds the sentence. By the smells register's record, access was full
for the chapter 3 excerpt of *Refactoring*, and for Arcelli Fontana et al.'s
paper, whose companion catalogue was not readable. Register §9 marks both
studies open. The quotations are the register's, which it checked against
its saved source texts. The kappa figure and Yamashita's finding are the
register's report, not quotations. The catalogues quoted are summarise-only,
and every source is briefly quoted and none adapted; the adaptable wording
that register §1 lists for this candidate, Jerzyk & Madeyski's and the
taxonomy steward's, is not used. The evidence register's catalogue-smells
block says how this record's false-positive findings and proposed near
misses were handled. The record's other sources, and what was not adopted,
are listed in its disposition for CS-36.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-31, the CC-35 record for Nygard's placement rule, §1 (access and
licences) and §4.9. By that register's record, access was full for
Wirfs-Brock's tutorial notes and summary for Nygard's first-edition extracts
and slides. The quotations are the register's, which it checked against its
saved source texts. Both sources are summarise-only, and nothing here adapts
their wording. The evidence register's disposition for CC-31 lists the rest.

The catalogue-solutions CS-15 contribution uses
`docs/research/catalogue-solutions-a.md`, §1–2, CS-15 and its §4.1/§4.3
referrals. Evans's complete Factories summary, printed p. 18 (PDF index 24),
and the CC BY 4.0 cover licence were read from the saved primary PDF. GoF's
publisher excerpt was read from Intent through Consequences; implementation,
code and linked book bodies are unmined here. GoF is summarise-only, with no
adaptation grant established. Fresh summaries only; no added quotation, code
or figure. Existing evidence retains its actual access and correlation limits.
The repository's
`docs/catalogue-evidence/solutions-construction-and-operations-k533.md`
records distinct construction/family contracts, unsupported fields and locator
mapping.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-representation-guarantees-k139`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted**. The author and the
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `caller-obligation`
answers `either`, because the predicate admits several consumers re-checking
one fact and a single consumer relying on it at a distance. The `requirement`
field is triggered on the published-input branch and is present, scoped to
that branch. The seat-booking near miss tests the intrinsic-fact
(well-formedness) condition. That is a different fact from the contrast, which
tests whether any consumer pays for the re-checks (quality). The evidence
register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `caller-obligation-merges-k208` merged the catalogue-moves register's
CM-46 as evidence, with no alias. No claim changed. An editorial change by
`smells-caller-obligation-k318` recorded the catalogue-smells register's CS-36
with no field supported: the design-smell authors' statement of the trigger,
consistent with a reading this entry already gives, and two proposals
recorded without being adopted, the smell as a signal, with what studies of
it found, and an encoding chosen for speed as a near miss. No alias, signal,
near miss, route or relation was added. No claim changed. An editorial
change by `coordination-receiver-and-trust-edge-k368` recorded the
catalogue-coordination register's CC-31 with no field supported: a trust
region's edge, consistent with the module-boundary delivery and no more, and
Nygard's placement of validity checks. No alias, signal, precondition, route
or relation was added. No claim changed.

Editorial evidence by `solutions-construction-and-operations-k533` merges
CS-15's construction consistency only. Substantive revision 1, seed admission
and untested exposure remain: no mechanism, predicate, necessary answer,
preservation, check, alias, relation or application result changes. The external
delivery record maps the earlier and current source locators.

Substantive revision 2 is material: the `requirement` field is keyed on
publication, not on the consumer inventory, and holds even when every known
caller is inside the change or has moved or none is known; a raw form that stays
offered exempts only the published elements it still delivers. Its
Classification states that a still-published promise needs its contract owner's
decision whatever its label, and that only an evidenced never-published
incidental choice or an authorised revision lets the branch proceed. The
introduction, the route's authority sentence, the Authority precondition,
Application step 6, the Transition's end condition, Affected consumers,
Alternatives, Contracts, the obligation row, falsifiers, recovery, the
`alternative-to` condition for the wrapper, the evidence claim for the branch
and the first positive case agree. Route, question revision, aliases and
relations are unchanged, and no source support changes.

Substantive revision 3 is material (review
`publication-scoping-interface-elements-a-review-k561`, F1): the introduction
no longer says a raw form that stays offered keeps every promise. A retained
wrapper keeps only the outcomes it still delivers, and the narrowed operation's
own dropped outcome for the excluded input is recorded all the same, as the
field and the invalid-input obligation row already said. Route, question
revision, aliases and relations are unchanged, and no source support changes.

**Agent premise.** The human-era premise is that people forget which checks
have been made. DM-B states the agent-era version as a hypothesis: explicit
values may stop agents inventing undocumented preconditions. A type checker
also refuses an agent's unchecked construction before any run, which a
convention cannot do. Both are hypotheses for the trials. An agent that adds a
deserialiser or test fixture may bypass the constructor unless the
construction path is restricted, and that is a hypothesis too.

## Examples

**Invented positive case (parse at the boundary).** An invented survey-analysis
library reads a batch of responses and passes the list to five report
functions. Each report begins with "if the list is empty, raise", because the
averages divide by its length. The loader already rejects empty batches. The
loader is changed to return a `NonEmptyResponses` value, built only by the
loader's parser, and the reports take that type and drop their checks. None of the
reports is published, and the loader's rejection is unchanged, so no promise
changes. Were the reports published operations that accepted a possibly empty
batch, taking the restricted type would drop their outcome for an empty batch
whoever called them, and the requirement record would be owed. Test that the loader accepts and rejects the same batches as
before.

**Invented positive case (a variant per state).** An invented parcel-tracking
module stores each parcel as a status plus optional `courier`, `delivered_at`
and `failure_reason` fields. Every reader tests the status before reading a
field, and one report once read `delivered_at` for a failed parcel. The record
becomes one case per status, each carrying only its own fields. Readers handle
each case, and the language checks that none is missed. Map every valid old
record to its case and back.

**Invented contrast.** A command-line tool's `set_port(text)` parses a port
number and passes it straight to the socket call, and nothing else uses it. A
`Port` type would add a conversion and remove no re-check, because no
consumer downstream checks the number again. This tests the quality condition
rather than the near miss's intrinsic fact. Leave it as it is.
