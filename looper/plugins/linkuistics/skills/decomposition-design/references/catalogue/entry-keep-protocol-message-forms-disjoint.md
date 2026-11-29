---
id: keep-protocol-message-forms-disjoint
substantive-revision: 4
title: Keep protocols' message forms disjoint
kind: re-conception
entanglements: [implicit-composition, joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [disjoint encryption, disjoint message forms, protocol independence]
conditional: [transition, checkability, requirement]
---

# Keep protocols' message forms disjoint

Adapted from row D18 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository). The
synthesis carries it as row EK7.5. The cases below are invented; they are
neither executions nor results. Selection comes first: read the route for your
tag, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

Several security protocols run over the same key material, and each has been
analysed alone. Their composition has not: an attacker can take a message one
protocol produces and present it to another, which accepts it because both use
the same encrypted or signed forms under the same key. The move gives each
protocol message forms that no other protocol produces or accepts under the
shared key. Then "If two protocols have disjoint encryption, then the first
protocol is independent of the second" (CR-A §5.1, citing Guttman & Thayer
2000). The theorem is directional: the primary protocol's guarantees do not
depend on the secondary's presence (Guttman & Thayer 2000, Proposition 7.2).
This entry's side condition, that no protocol produces or accepts another's
forms under the shared key, holds whichever protocol is taken as primary, so
each protocol's own analysis holds in the composition. What remains is a
syntactic side condition checked at composition; a protocol that fails it is
redesigned (CR D18).

The failure mode it addresses is common: "Out of 30 protocols from
literature, we find that 23 are vulnerable to multi-protocol attacks", some
only in three-protocol combinations, so "it is not sufficient to check for
2-protocol attacks only" (CR-A §2.3, citing Cremers 2006). The surveys do not
say how many of those attacks disjoint forms would have prevented.

Carried state is outside this entry's scope, and that is an authoring limit,
not a limit of the theorem. The primary treats it directly: it models the
client state that an authentication protocol leaves for a re-authentication
protocol as a message between them, and applies the theorem to a corrected
re-authentication protocol that shares the first protocol's ticket (Guttman &
Thayer 2000, §8). Its definitions permit such shared tickets under stated
conditions, which this entry's stricter no-shared-form side condition does
not; the paper's result "applies even if the protocols share public key
certificates and secret key 'tickets'". That one worked case does not make
every resumption or renegotiation safe. Separately proved TLS protocols had
each omitted renegotiation, resumption or both, and the triple-handshake
attack used their combination (CR-A §2.3, citing Bhargavan et al. 2014).
Bringing carried state under the theorem needs that state modelled as
messages in both protocols' analyses and the paper's own conditions checked;
this entry does not supply that modelling. The surveyed evidence concerns
cryptographic protocols; applying the move to other message protocols that
share a channel is our synthesis.

## Selection

**Entanglement.** An invented smart-lock product runs a pairing protocol and a
firmware-update protocol, both signed with the device's key. Each was analysed
alone and found sound. Nobody has analysed them together, and a signed pairing
challenge has the same shape as a signed update manifest header.

### Route: implicit-composition

**Choose when:** Several protocols share key material or a channel, each has
been specified or analysed alone, and how they may interfere is stated
nowhere; the protocols can be given message forms that are distinguishable
under the shared key; and no protocol depends on state another protocol
leaves behind. Check [the preconditions](#conditions), especially the
no-carried-state condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move and its side condition are CR D18 (Guttman & Thayer 2000, via
CR-A §5.1 and §5.5). The multi-protocol failure mode is Cremers 2006 (CR-A
§2.3). The no-carried-state condition is this entry's scope, our synthesis;
it is not a condition of the theorem (Guttman & Thayer 2000, §8).

**Routing answer:** no.
**Question revision:** 2.
**Routing rationale:** the `implicit-composition` question asks whether the
required composition needs a shared mutable state owner. The move applies when
it does not: the composition's rule is a syntactic side condition on message
forms, checked once, and no party holds state for the composition. Where one
protocol continues from state another leaves, as resumption continues from a
handshake, that state has an owner and a place in the composition that this
entry does not model. The theorem can reach it once the state is modelled as
messages (Guttman & Thayer 2000, §8), but that is outside this entry's scope,
so such a composition is outside this route rather than refuted by it.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: joint-verification

**Choose when:** The named property is that each protocol keeps its security
guarantees when the protocols run together over shared key material; checking
it today means analysing the protocols jointly, including combinations of
three or more; and each protocol's message forms can be made disjoint from
the others' under the shared key. Check [the preconditions](#conditions) and
the [verification benefit](#verification-benefit).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence),
verification claim. Independence under disjoint encryption is Guttman &
Thayer's theorem (CR D18); the need for joint checking beyond pairs is
Cremers 2006 (CR-A §2.3).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the
named property depends on interference between state owners. It does: the
state owners are the protocols' sessions, each holding its own run's state
under the shared key, and an attacker who replays one protocol's message into
another protocol's session is the interference. The move removes that path.
Because the side condition holds with either protocol taken as primary, the
directional theorem makes each protocol's separate analysis hold in the
composition. State one protocol leaves for another is outside this entry's
scope; its analysis stays a joint obligation here, although the primary shows
it can be brought under the theorem by modelling it as messages.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The protocols are already separate units with
separate analyses; the move changes each protocol's message representation so
that their separation holds under the shared key. Each protocol keeps the
responsibility for accepting its own messages that it already held; no unit's
responsibility is split between owners, and the joint analysis it makes
unnecessary is an assurance activity, not a unit of the design. The
current-unit regroup counter-move is not owed; joint analysis of the unchanged
protocols is the alternative in Relations.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `implicit-composition`: several protocols use the same key, and no document
  says why a message from one cannot be accepted by another.
- `joint-verification`: each protocol has its own analysis, and none covers
  the protocols running together.
- `joint-verification`: adding a protocol that uses an existing key would
  reopen every other protocol's analysis.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every message each protocol produces or accepts under the shared key is listed | Well-formedness | Write each protocol's encrypted and signed forms. An unlisted form is an unchecked path |
| Each protocol's forms can be made distinguishable from every other protocol's under the shared key | Well-formedness | Give each protocol a distinguishing form, such as a protocol tag inside the protected part, and check the side condition over all pairs. A protocol that fails it is redesigned (CR D18) |
| No protocol relies on state another leaves behind (this entry's scope, not a condition of the theorem) | Well-formedness | List each protocol's inputs from earlier sessions, such as resumed or renegotiated state. Where one exists, the composition is outside this entry: state that state's owner, and either analyse the composition jointly or model the state as messages in both analyses and check the theorem's own conditions (Guttman & Thayer 2000, §8). The triple-handshake attack used such a combination unanalysed (CR-A §2.3) |
| Each protocol's own guarantees are preserved by the changed forms | Preservation | Re-run each protocol's separate analysis on its changed forms |
| Changing message forms that deployed peers use is authorised | Authority | Name the owner of the published protocol, and for each form the protocol accepts or produces under the shared key today, whether it was published, from the protocol's own statement rather than from the peer inventory. Where any such form will stop being accepted or produced, the owner decides and the [requirement change record](#requirement-change) is completed first, even when every known peer has upgraded or none is known, since the promise was published whoever currently speaks the form. A form never published needs only that finding |

**Contraindications and alternatives.** If one protocol continues from state
another leaves, this entry does not cover the composition: state the carried
state's owner, and analyse that composition jointly, with checks beyond pairs
of protocols (the joint analysis in Relations), or model the carried state as
messages and apply the theorem under the primary's own conditions. If the protocols need not share key material, give each its own key,
which removes the shared forms altogether (the separate-keys alternative in
Relations). If a protocol's forms cannot be changed, because peers cannot be
upgraded, keep the joint analysis.

**Near miss.** An invented payment terminal runs a handshake protocol and a
session-resumption protocol under one key. A designer proposes tagging each
protocol's messages so their forms are disjoint. It looks like the
entanglement: two protocols share a key and were analysed alone. But
resumption continues from the handshake's session state, so the composition's
security depends on how that carried state is modelled, not only on which
messages each protocol accepts. The distinguishing fact is the
no-carried-state condition, this entry's scope: tagging the messages leaves
the carried state's composition unanalysed here. That is not evidence that
disjoint forms fail for resumption, nor that resumption is safe; the primary
brings a comparable re-authentication case under the theorem only after
modelling the state as a message (Guttman & Thayer 2000, §8).

**Forces.** Disjoint forms turn a joint analysis of every combination into one
syntactic check and a separate analysis per protocol (CR D18, a removal by
theorem). The costs are redesigning any protocol that fails the check,
changing forms that deployed peers use, and, within this entry's scope, a
joint obligation wherever a protocol carries state to another.

## Application

1. List the protocols that share each key, and every form each produces or
   accepts under it.
2. Check the side condition: no form of one protocol is produced or accepted
   by another under the shared key.
3. Where it fails, give the protocols distinguishing forms, or separate keys.
4. Re-run each protocol's separate analysis on its changed forms.
5. List each protocol's inputs from earlier sessions of another; for any, state
   the owner and analyse that composition jointly.
6. Record the side condition as a check that every new protocol on the key
   must pass.
7. Where an old form was published, keep accepting it where the protocol
   published its acceptance, and keep producing it where the protocol
   published its production or peers rely on receiving it, until its owner has
   recorded the decision to stop that direction. Acceptance and production are
   separate published elements, and stopping either drops it, whoever has
   upgraded. Where the form was never published, no record is owed.

**Transition (conditional field).** Deployed peers speak today's forms. Accept
both forms, and produce an old form where the protocol published its production
or peers rely on receiving it, for a stated period while new peers send only
the disjoint forms. For a published form the period's lapse does not end
either direction; the owner's decision does. The end condition says when the
owner may stop accepting or producing the old forms: once the owner's decision
is recorded under the [requirement change](#requirement-change) for each
published form and each direction, and the last peer that uses them has
upgraded or been retired, or the owner has decided that remaining peers lose
them. Stopping to accept, or to produce, a published form drops that element
even when every peer has upgraded or none is known; the upgrade says only that
the owner may now retire it, never whether a record is owed. A form never
published is retired on the peers' upgrade alone.
While both are accepted, the old forms' joint exposure remains and is part of
the analysis.

<a id="verification-benefit"></a>
**Verification benefit (conditional field).** The property is that each
protocol keeps its security guarantees in the composition. Under disjoint
encryption, the primary protocol is independent of the secondary, so its
separate analysis holds (Guttman & Thayer 2000, Proposition 7.2, T, via CR
D18); the side condition here holds with each protocol taken as primary. The
obligations left for composition are the side condition itself, checked over
every protocol on the key, the theorem's own modelling assumptions, and any
state one protocol leaves for another, which this entry leaves to a joint
argument. A published old form kept accepted or produced is not disjoint, so
this benefit holds for the protocols only once each such form is retired by
its owner's decision, or the old form is taken into the side condition. No measurement of the saving exists for this invented case.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on the retirement
branch: the protocol's published statement promises that today's message forms
are accepted (or produced), and the move stops accepting or producing one. It
is mandatory even when every known peer has upgraded or none is known, since
the promise was published whoever currently speaks the form. Where a form was
never published, record that finding for that form and leave the rest empty.
Acceptance and production of a form are separate published elements, so a form
that stays accepted exempts only its acceptance, and a form still produced
exempts only its production. A protocol that keeps accepting a published old
request form but switches every response to the new form has dropped the old
response form's production, and the record says so. This branch is
our synthesis; the surveyed sources do not discuss deployed peers. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that a retired interface does not pass for a
simplification.

- **Current promise:** the forms the protocol publishes as accepted, and those
  it publishes as produced, under the shared key, each direction its own
  element, and what each guarantees to the peer. A form that peers rely on
  receiving without the protocol's having published it is an owed
  never-published outcome.
- **Proposed revision:** only the disjoint forms are accepted and produced,
  after a stated date, with each old form's acceptance and its production
  named as dropped, each on its own.
- **Classification:** whether acceptance, and production, of each old form is
  a required user outcome, an external compatibility constraint, an incidental choice or a
  proposed revision (DM C58), with the evidence. Any still-published form
  needs its owner's decision even if labelled incidental; only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each known peer that sends, accepts or receives the
  old forms, and whether it can use the disjoint forms instead; or the finding that none
  is known, which does not retract the promise.
- **Authorising owner:** the party who owns the published protocol, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** accept each form published as
  accepted, and produce each form published as produced, indefinitely (a form
  kept in one direction exempts only that direction) and keep their joint
  analysis; separate keys for new protocols only; or leave the design as it is.

## Result

**Contracts.** Each protocol produces and accepts only its own forms under
the shared key, and its separate analysis covers its guarantees. The side
condition is stated and checked for every protocol on the key. Any state one
protocol leaves for another has a stated owner and a joint argument. This
describes the state after the old forms are retired; while a published old
form stays accepted or produced, the old forms' joint exposure is part of the
analysis and that form is outside the independence claim.

**Preserved obligations.** Preserve each protocol's own guarantees, and
acceptance and production of each published form of today's forms while it is
accepted or produced. A published form that stops being accepted, or stops
being produced, is not preserved in that direction; it is dropped, as the last
row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Show that no protocol accepts another's messages | Removed from the joint analysis; the side condition discharges it | The side condition over every pair of protocols on the key |
| Each protocol's guarantees | Kept; each protocol's separate analysis | Each analysis re-run on the changed forms |
| Security of state carried between protocols | Kept as a joint obligation; its owner and a joint argument | The carried-state list and its analysis |
| Acceptance and production of today's published forms by peers | Each kept while that direction continues; keeping one direction does not keep the other. Where a published form stops being accepted, or stops being produced where the protocol published its production or peers rely on it, dropped on the owner's recorded authorisation with no preservation credit, whether or not a known peer remains, including after every peer has upgraded. A form never published drops nothing, and the record says so; an outcome peers rely on receiving without publication needs its accounting and the owner's approval for a drop | The protocol's published statement; the peer inventory; the requirement record where a form's acceptance or production was dropped |

**Costs and failure modes.** Redesign of a protocol that fails the check;
changed forms for deployed peers; a joint obligation left wherever state is
carried between protocols. The entry does not cover a composition in which
one protocol's security depends on another's state; that is its scope, not a
demonstrated failure of disjoint forms. The move fails where peers cannot
move to the new forms. Stopping to accept, or to produce, a published form drops that element even
where every peer has upgraded or none is known.

## Check and recovery

Check **preservation** by re-running each protocol's separate analysis on its
changed forms, and by exchanging messages with an old-form peer during the
transition. These are proposed checks, not results.

Check **improvement** with one recorded change: add a protocol on the same key.
Does it need only its own analysis and the side condition? Falsifiers include
an existing protocol's analysis that had to be reopened, a form accepted by
two protocols, a carried state found after the change, and a published old
form no longer accepted, or no longer produced, with no requirement record
because every known peer had upgraded or none was known.

**Inverse/recovery.** Keep accepting the old forms and return to the joint
analysis of the unchanged protocols. A published form already dropped returns
only by a new decision of its owner.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Analyse the protocols' composition jointly, beyond pairs (unlinked) | The forms cannot change, or one protocol carries state to another; checking only pairs misses three-protocol attacks (CR-A §2.3, citing Cremers 2006) |
| `alternative-to` | Give each protocol its own key (unlinked) | The protocols need not share key material; no shared forms remain |
| `inverse-of` | Accept the old forms again (unlinked) | Deployed peers could not move to the disjoint forms |
| `alternative-to` | Baseline: leave as is | One protocol uses the key, or the joint analysis already covers every combination |

## Evidence

**Origin.** Adapted from the combined research's D18 design choice. The
routing predicates, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| If two protocols have disjoint encryption, the first is independent of the second; a syntactic side condition checked at composition; a failing protocol was redesigned | CR D18; CR-A §5.1 and §5.5: Guttman & Thayer 2000 (T). One survey's corpus for the primary (CR-A); CR records the row unchanged |
| The theorem is directional; its definitions admit shared tickets; carried client state modelled as a message, with the theorem applied to a corrected re-authentication protocol | Guttman & Thayer 2000, abstract, §6 (which calls never sharing a ciphertext the simplest but "unnecessarily restrictive" form of the condition), Definitions 6.1 and 6.3, Proposition 7.2 and §8, read directly for these points only. A bounded check of those passages, not a re-proof; one worked case, which does not establish that resumption in general is safe |
| 23 of 30 protocols vulnerable to multi-protocol attacks; checking pairs is not enough | CR-A §2.3 and CR §8.2: Cremers 2006 (M) |
| TLS proofs each omitted renegotiation or resumption, and an attack used their combination | CR-A §2.3: Bhargavan et al. 2014 (R) |
| Disjointness is realised by a distinguishing value inside the protected part: "One way to arrange for this is to give each protocol some distinguishing value, such as a number; that number may then be included as part of each plaintext before encipherment" | Guttman & Thayer 2000, read in full by the catalogue-coordination register (CC-45), from the author's copy (T for the theorem it serves; the realisation is the authors' suggestion). Evidence for the second precondition's enabling work and for Application step 3 |
| Separate keys are the other realisation, at a cost: "Another way to achieve disjoint encryption is to ensure that different protocols never use the same key, although this may be expensive or difficult to arrange" | Guttman & Thayer 2000, as the catalogue-coordination register's CC-45 record quotes it. Evidence for the separate-keys alternative in Relations and the contraindications. Revision 2 had listed that alternative as new synthesis. The source's cost is recorded here and is not added to the alternative's condition, which names when it applies and not what it costs |
| A protocol pair that fails the condition is attacked, and the corrected protocol meets it: in the original Neuman–Stubblebine pair "the corresponding multiprotocol strand space does not have disjoint inbound encryption. Indeed, the penetrator can use a session of the re-authentication protocol to complete a responder strand in a bundle with no initiator" | Guttman & Thayer 2000, as the catalogue-coordination register's CC-45 record quotes it. The statement that the corrected version satisfies the condition is the register's paraphrase (T, one published case). Evidence for the first row's redesign of a failing protocol. By this merge's reading it is the re-authentication case of the carried-state paragraph above (§8); the record gives no section. The register proposes it as a counterexample for the Examples. It is not adopted there, because this entry's cases are invented |
| Stopping to accept, or to produce, a published old form drops that element whoever has upgraded, each direction is its own element, and the end condition says only when the owner may retire it | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's transition; no source quoted, no efficacy claim |
| The routing answers, the no-carried-state scope, the near miss, the transition and the retirement branch | New synthesis. The no-carried-state condition is an authoring scope, narrower than the theorem, which reaches carried state once it is modelled as messages (§8) |
| The move applies to message protocols other than cryptographic ones | New synthesis; not in the surveyed sources |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/compositional-reasoning.md` §10.2 row D18 and §8.2;
`docs/research/compositional-reasoning-a.md` §2.3's protocol-composition
item, §5.1's separate-protocols item and §5.5's row D18. Access is
survey-mediated for the mechanism and the attack reports. For revision 2, the
primary (Guttman & Thayer 2000) was read directly for its abstract, §6's
statement of the condition, Definitions 6.1 and 6.3, Proposition 7.2 and §8
only; the quotation of its
abstract is from the primary, and the other short quotations are the surveys'
quotations of their sources.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-45, with the register's §1 and §5.3. That register read Guttman & Thayer 2000
in full, from the author's copy; the MITRE copy was blocked. The source is
summarise-only. Wherever an evidence row above names the register, its quotations
are the register's checked quotations of that primary. The record's proposals
that were not adopted, and the reasons, are in the evidence register's
disposition for CC-45.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author of revision 1: the commissioned seed session
`seed-stated-composition-rules-k155`. Author and admitter of revision 2: the
integration session `seed-stated-composition-rules-k160`, acting under the
repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — the review
`seed-stated-composition-rules-k159` read revision 1, and revision 2 was
authored and admitted by one session, so admission supplies no independent
support. Rationale: the full entry was read against the entry form;
`implicit-composition` answers `no` because a syntactic side condition states
the composition without a state owner; `joint-verification` answers `yes`
because the protocols interfere through the shared key's forms; the
session-resumption near miss tests the no-carried-state scope condition, and
the separate-key contrast tests the `joint-verification` routing fact. The
evidence register holds the record.

**Revision record.** Substantive revision 2. Revision 1 said the move fails
where one protocol carries state to another and read the theorem as symmetric.
Revision 2 keeps no-carried-state as this entry's scope, withdraws the failure
claim against the primary's §8, and states the theorem's direction; the
routing answers are unchanged. Revision 1 had no recorded application, so no
exposure is carried. Consumers identify this text by its enclosing VCS commit
or export digest.
An editorial change by `coordination-verification-upgrades-k359` merged the
catalogue-coordination register's CC-45 as an evidence upgrade. Three evidence
rows were added from the register's full read of the primary, for the two
realisations and for the Neuman–Stubblebine case. The separate-keys
alternative's support moved from new synthesis to the source. The source's cost
for separate keys, and the case as an example, are recorded as not adopted. No
alias, signal, precondition, contraindication, route or relation was added. No
claim changed.
Substantive revision 3 is material: the `requirement` field is keyed on
publication and not on whether any external peer uses the old forms, with the
Classification repaired so a still-published form needs its owner's decision
whatever its label. The Authority precondition, a new Application step 7, the
Transition's end condition, the obligation row, costs, falsifiers and recovery
agree. Route, question revision, aliases and relations are unchanged, and no
source support changes. Revision 2 had no recorded application, so no
exposure is carried.

Substantive revision 4 is material (review
`publication-scoping-compat-forms-review-k560`, F3): acceptance and production
of a published old form are separate published elements. A form that stays
accepted no longer exempts its production, and the requirement field, Current
promise, Proposed revision, Classification, Alternatives, Application step 7,
Transition, Preserved obligations, the obligation row, costs, falsifiers,
evidence claim and positive case carry both directions. Route, question
revision, aliases and relations are unchanged, and no source support changes.
Revision 3 had no recorded application, so no exposure is carried.

**Agent premise.** The side condition is syntactic, so an agent can check it
mechanically over every protocol on a key, as a tool would. The theorem and
the multi-protocol attacks are properties of the protocols and do not change
with who designs them (CR D18: "Unchanged"). Whether an agent finds the
carried-state compositions that fall outside this entry's scope is a
hypothesis for the trials.

## Examples

**Invented positive case.** In the invented smart-lock product, each protocol
puts its own tag inside the signed part of every message, and the lock
accepts a signed message only with the tag of the protocol that is running.
The side condition is checked over both protocols, each protocol's analysis is
re-run with the tag, and neither carries state to the other. Locks in the
field accept both forms until the next forced update. Ceasing to accept the
old signed forms afterwards, even once every lock has updated or none is
known, drops a published acceptance, so the owner's recorded decision comes
first. The same holds for an old signed form the lock produces, such as a
status reply the app reads: switching every reply to the tagged form while
still accepting the old requests drops the published production, and its
record comes first too.

**Invented contrast.** An invented building-access system runs a badge
protocol and a visitor-pass protocol, each with its own key, and a designer
proposes tagging their messages so the forms are disjoint. No key is shared,
so no message of one can be accepted by the other, and the property does not
depend on interference between them. The failing fact is the
`joint-verification` routing fact: the protocols already compose, and the
baseline stands.
