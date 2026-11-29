---
id: state-the-compatibility-promise
substantive-revision: 9
title: State what consumers may rely on across versions, and for how long (introduce version identifier, tighten evolution strategy)
kind: requirement
entanglements: [missing-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [introduce version identifier, apply semantic API versioning, make version explicit in messages, provide compatibility metadata, tighten evolution strategy]
conditional: [requirement, transition, checkability]
---

# State the compatibility promise: what consumers may rely on, under which version, and for how long

Adapted from candidate CM-90 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
the *Interface Refactoring Catalog*'s Introduce Version Identifier and Tighten
Evolution Strategy, and OORP's Distinguish Public from Published Interface, in
full. The first is CC BY-ND 4.0, so this entry summarises it in its own words
and quotes only the register's quotations; OORP is CC BY-SA, and its wording
is quoted, not adapted. The cases below are invented. They are not executions
or results. Selection comes first: read the route, its preconditions and the
near miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules that this entry answers to.

A provider's consumers, released on their own schedules, need to know which
of its changes can break them. Where nobody has decided that, every change is
a guess about what some consumer relies on. The move decides it and states
it, as one promise with up to three parts. Its **scope** names the elements
consumers may rely on and, for each, which changes keep them working and
which break them. Its **version** says how a consumer names the promise it
relies on, where the promise lets a later version differ: an identifier that
requests, messages or records carry. Its **lifetime** says for how long
consumers may rely on what is covered: for as long as the interface exists,
or, where versions differ, a period of service for every version, with the
notice before a version ends. The promise is **permanent** where every
covered element is kept compatible for as long as the interface exists, so
no version is needed. It is **versioned** where a change that breaks
compatibility goes out as a new version beside the old one.

The entry carries a provider of which no part of such a promise is yet
stated or served, and the move then states the whole of it. Where a promise
is already stated in whole, nothing is missing. Where one is stated or
served in part, the entry returns no match: its application drafts a whole
promise, and it has no rule for a part that is already there.
[Nothing stated, a whole promise and a promise in part](#nothing-stated)
says which providers are which.

This is a **requirement** move. It proposes a promise the provider has not
made, which its owner must take on, and it can leave outside that promise an
element the provider already offers. The entry earns no preservation credit
for an element it leaves out. Its [requirement change](#requirement-change)
record states what must be decided first.

## Selection

**Entanglement.** An invented tide-prediction service answers requests from
harbour authorities' systems and from sailing apps, each built and released
by its own organisation. The service has one unversioned endpoint and has
never said which of its responses may change. Last season a renamed field
broke two apps. Since then the team holds every change until it has emailed
every partner it knows of, a caution that it has promised to nobody, and the
partners still cannot tell from anything the service states whether its next
release will break them, or for how long their current integration will keep
working.

### Route: missing-decision

**Choose when:** A provider's interface or format, whether operations,
messages or stored records, has consumers outside the change that build
against it and release apart from it; no part of a promise about what they
may rely on as the provider changes is yet stated or served, which is to say
that nothing that the provider has published or agreed with a consumer
commits it to keep any element compatible, to serve the interface or a
version of it for a period, to give notice of a change, or to send a change
that breaks consumers out in a stated way, that no request, message or
record of any element carries a version identifier, and that no element is
served in an older and a newer form at once; the consumers or the provider
bear a named harm that a stated promise would remove, such as changes held
back, consumers broken, or consumers who cannot plan; the proposed promise
states, for each element it covers, which changes keep consumers working and
which break them, and a release can be checked against it; on the versioned
branch, each request, message or record can carry the version its consumer
expects; each element that the provider offers or that a consumer outside
the change is observed to use is covered by the promise or named in the
requirement record as an exclusion that the owner authorises; a request
without a version receives at the change what it received before; on the
versioned branch, a request without a version is either pinned to one
version, under that version's promise, or follows later versions, in which
case the covered elements are named in the record as an exclusion, for the
consumers that send none, that the owner authorises; and the provider's
owner takes on the promise and its upkeep. Check
[the preconditions](#conditions), especially the missing-promise, coverage
and authority conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-condition (clients unclear about what to expect, with no
lifetime or support guarantee), the move between stated evolution strategies,
the version identifier placed per element, the upkeep that grows with the
lifetime and the stated inverse are the *Interface Refactoring Catalog*'s,
via the register (CM-90). The coverage, checkable-promise, no-version and
authority conditions, the permanent and versioned branches, and the reading
of the missing-promise clause as no part of a promise yet stated or served,
with its refusal of a promise stated or served in part, are our synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `missing-decision` question asks whether the
missing decision concerns composition between parties. A compatibility
promise decides which of the provider's releases work with which of its
consumers' builds, parties released apart, so it concerns their composition,
and the route requires consumers outside the change. Where every consumer
changes with the provider in one step, nothing needs promising across
versions; the missing decision there, if any, is a local rule of one
operation, such as what it returns on an input nobody specified, and an
explicit contract for that operation answers it ([state each operation's
precondition and postcondition](entry-state-pre-and-postconditions.md)). The
answer does not tell the move from its inverse, which relaxes a promise
already stated; the route's missing-promise clause does, since the
vocabulary's `missing-decision` key excludes a known but costly decision.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The provider owns the interface before and after,
and each consumer keeps its own use of it. The move states a promise and, on
the versioned branch, adds a version that requests or records carry. No
responsibility leaves its current owner, and nothing now under one owner is
separated, so the current-unit regroup counter-move is not owed. Beginning to
serve two versions at once, and moving an old version's handling out of the
provider's core, are later moves with their own boundary effects (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag, and every condition applies to it,
except the version condition, which applies only to the versioned branch.

**Signals:**

- `missing-decision`: consumers outside the change ask, before each of the
  provider's releases, whether it will break them, and the provider can
  answer only from the release's diff, not from anything it has promised.
- `missing-decision`: a change to the provider is held back, or breaks a
  consumer, because nobody had decided whether the element it touched was
  something consumers may rely on.
- `missing-decision`: a plan to retire an old form of the interface cannot
  state a window, because no lifetime was ever promised, or cannot tell its
  old and new forms apart, because requests carry no version.

A signal indicates the kind and not this move. The third signal's
observations can hold of a provider that states a scope and no lifetime, or
that already serves an old and a new form. The kind is still
`missing-decision` there, and this entry returns no match, by the first
precondition below.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| No part of a promise is yet stated or served. Nothing that the provider has published or agreed with a consumer commits it to keep any element compatible, to serve the interface or a version of it for a period, to give notice of a change, or to send a change that breaks consumers out in a stated way. No request, message or record of any element carries a version identifier, and no element is served in an older and a newer form at once | Well-formedness | Read what the provider has published about compatibility and support and what it has agreed with its consumers, and enter it on the requirement record's Current promise line. Ask of each statement whether a consumer can tell from it something that the provider will keep, serve or do in one of those four respects. Notice is read by what is promised and not by when it comes: a commitment to tell consumers of a change, before it is made or after, is one of the four. A notice that the provider gives without having committed to give one commits it to nothing. A right to change anything at will, of the whole interface or of named elements, commits the provider to nothing. Neither does an assurance that commits it in none of the four, such as one that calls the interface stable and names no element's rule, no period, no notice and no way for a breaking change to go out, or a period whose end has passed and under which nothing is still owed. Each still goes on the record: a right to change at will settles who bore an element's change before the move, and the others show what was read. Then read the interface: every element's requests, messages and records for a version identifier, which fails the condition on one element as on all, and the provider for an element that it serves in two forms. Where it cannot be told whether a statement commits the provider, or whether a token names a version, the condition is unknown, which prevents applicability as a failure does. Where the condition fails, return no match from this entry, in either of two cases. Where consumers can already tell what they may rely on, under which version and for how long, nothing is missing, and changing that promise for its cost is its owner's requirement decision; see the near miss. In every other case a promise is stated or served in part. This entry does not complete one, and no entry of this catalogue takes that provider. No work that this entry can name establishes the condition for it: what is stated or served can be undone only by withdrawing it, which takes from consumers something that they were given, under its owner's own record, and this entry proposes no such change. [Nothing stated, a whole promise and a promise in part](#nothing-stated) gives examples; see the first two contraindications |
| The consumers are outside the change: they build against the interface and release apart from the provider | Well-formedness | Name the consumers, or their kinds where they are unknown, and how each is released. Where every consumer changes with the provider in one step, change them together; see the contrast |
| The consumers or the provider bear a named harm that a stated promise would remove: changes held back, consumers broken, or consumers who cannot plan an upgrade | Quality | Name the harm, where it occurred and how the proposed promise removes it. An unsupported prediction makes this a probe candidate |
| For each element the promise covers, it states which changes keep consumers working and which break them, and a release can be checked against that statement | Well-formedness | Write the rule per element, as a compatibility rule or a numbering scheme whose parts say which changes break; record each covered element's current form and behaviour as the check a release must pass. The branch says what becomes of a change that breaks: it goes out as a new version on the versioned branch, and is not made in place on the permanent branch. A promise that says only that the interface is stable names nothing a release can be checked against |
| On the versioned branch, each request, message or record can carry the version its consumer expects, and the provider can read it | Well-formedness | Decide where the identifier sits for each versioned element, as the source advises: an address, a message field, a header or a record's header. A format with no place for it needs a new form first, under [expand, migrate, contract](entry-expand-migrate-contract.md), carried to its end, so that one form is served when this entry is read again |
| Each element that the provider offers or that a consumer outside the change is observed to use is covered by the promise or named in the requirement record as an exclusion that the owner authorises, whether a consumer is observed to use it or none is known to; and a request without a version receives what it receives today. On the versioned branch, a request without a version is pinned to one version and covered by that version's promise, or, where it follows later versions, the covered elements are named in the record as an exclusion, for the consumers that send no version, that the owner authorises | Preservation | List the elements that the interface delivers, from its documentation, its schema and recorded responses, and inventory consumers by their observed use, element by element, not by the documentation alone: consumers rely on behaviour that was never promised (see [Evidence](#evidence)). An element that a consumer is observed to use is an offered element wherever this entry says one, whether or not it is documented. An unknown consumer set does not block the promise; it keeps every element in doubt inside the promise or in the requirement record. For each element, covered or excluded, enter its before-duty on the record's Before-duty line, from the provider's requirements and from what it has published or agreed with its consumers; the [obligations](#exclusions) for it turn on that line. Where that evidence was read and neither says, enter undecided. Where it was not read, or does not let the values be told apart, enter unknown, which gives no disposition; the Before-duty line says what follows. A default that follows the newest version changes what those consumers receive at each new version even where they read only covered elements, which [contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md) also records; pinning the default excludes nothing |
| The upkeep of the promise is counted: the versions served at once, each for its lifetime, and the release check | Quality | Count the versions the lifetime implies and the work each costs. The source's warning is that this cost grows as lifetimes are extended, and that the provider should not over-commit (see [Evidence](#evidence)). On the versioned branch, start with the shortest lifetime that the consumers' plans need. The permanent branch has none to shorten |
| The provider's owner takes on the promise, its lifetime and its exclusions, and names who keeps it | Authority | Complete the [requirement change](#requirement-change) record and obtain the decision. A design session cannot commit the provider to serve a version, or decide what the promise leaves out. Without the decision, leave the design as it is |

<a id="nothing-stated"></a>
**Nothing stated, a whole promise and a promise in part.** The
missing-promise condition sorts every provider into one of three, and the
entry carries the first alone.

| What the provider states and serves | Missing-promise condition | Return |
|---|---|---|
| Nothing that commits it, on one form with no version identifier | Holds | This entry's case, where the route's other clauses hold. The designer chooses the branch |
| A whole promise: consumers can tell what they may rely on, under which version where versions differ, and for how long | Fails | No match. Nothing is missing, and changing the promise for its cost is its owner's requirement decision. The first contraindication, and the near miss |
| Part of a promise: anything else | Fails | No match, and no entry of this catalogue takes the provider. The second contraindication |

A statement commits the provider where a consumer can tell from it something
that the provider will keep, serve or do, in one of the four respects that
the condition names. The first row takes a provider that has published and
agreed nothing, and also one that has published only a right to change
anything at will, an assurance that commits it in none of the four respects,
or a period of support whose end has passed and under which nothing is still
owed. A right to change at will is no promise: it tells consumers that
nothing is kept, which is the absence that this entry answers, and it
settles only who bore a change before the move. A promise of something else,
such as a level of availability with no term, is in none of the four
respects and fails nothing. A level of availability promised for a stated
term is a commitment to serve the interface for a period, and fails the
condition.

A statement is read by what it commits the provider to, and not by its name
or by what it leaves out. A list of the changes already made commits the
provider to nothing. A commitment to publish each change that breaks
consumers, before it is made or after, is a commitment to give notice of a
change, and it fails the condition: the condition does not ask when the
notice comes. An assurance that names no element's rule and no period fails
it too, where it promises notice or says how a breaking change goes out. A
notice that the provider gives without having committed to give one, as the
tide service's emails to its partners are, commits it to nothing.

The third row takes every provider between the other two. Examples are a
scope with no lifetime; a lifetime with no scope, whether for as long as the
interface exists, until a stated end or for each version; a commitment to
give notice of a change, before it or after it, with a period of service or
with none; a statement that a change
which breaks consumers goes out as a new version, or that the interface
follows a numbering scheme that says so; a commitment agreed with one
consumer; a version identifier on every element or on one, with nothing else
stated; and an older and a newer form served at once, whether or not
anything names them. Nothing turns on telling the second row from the
third, since both return no match.

The refusal of the third row is a limit of this entry and no judgement of
what such a provider states. The entry's application drafts a whole promise:
a scope, a branch and, on the versioned branch, an identifier and each
version's lifetime. It has no rule for keeping a part that is already stated
or served beside the parts that it drafts, and it changes or withdraws no
commitment that a provider has made.

**Contraindications and alternatives.**

- **A promise is already stated in whole, and the question is its cost.**
  Consumers want a longer lifetime or a wider scope, or the provider a
  shorter lifetime. Nothing is missing: changing a stated promise for its
  cost is its owner's requirement decision. Shortening it is the source's
  Relax Evolution Strategy, which the catalogue records as not
  [weakening an over-specified promise](entry-weaken-an-over-specified-promise.md)
  (a lifetime forces no coordination between parts), and no entry makes that
  decision. The near miss is this case.
- **A promise is stated or served in part.** The provider names the elements
  that it keeps and no lifetime, promises notice of a change, has said that a
  breaking change goes out as a new version, or carries a version in its
  paths with nothing else stated. Something is still missing, and this entry
  does not supply it: its application drafts a whole promise, and it has no
  rule for a part that is already there. Return no match. No entry of
  this catalogue takes the provider. What to state beside what is already
  stated is its owner's requirement decision, as changing a whole promise
  is.
- **Every consumer changes with the provider.** Change the provider and its
  consumers together. A promise across versions would add upkeep and remove
  nothing. The contrast is this case.
- **What is missing is one operation's contract, in one version.** Where
  callers cannot tell what an operation requires or returns, [state its
  precondition and postcondition](entry-state-pre-and-postconditions.md); where
  other parties change its state while it runs, [state what it assumes of its
  environment](entry-state-environment-assumptions.md). This entry says what
  stays compatible across releases, not what a call does.
- **An old form must go now.** Where consumers must leave an old form within a
  window, use [expand, migrate, contract](entry-expand-migrate-contract.md) or
  [deprecate with enforcement](entry-deprecate-with-enforcement.md); where some
  consumers will never move and the owner accepts carrying their forms,
  [contain compatibility at a
  boundary](entry-contain-compatibility-at-a-boundary.md). Each needs a stated
  promise to work against, so this entry can come first, where nothing is
  yet stated and the new form is not yet served (see Relations).
- **The owner will not take on a promise, or will not leave an offered
  element outside it.** State the promise over every offered element, leave
  out none, pin a request without a version to one version, and start with a
  short lifetime; or leave the design as it is. The short lifetime is a
  lifetime per version, and the permanent branch has none to shorten.

**Near miss.** An invented transit-timetable interface is versioned in its
path and promises each version twelve months of service after its successor
ships. App developers, whose app-store reviews are slow, ask for twenty-four,
and a designer proposes to tighten the evolution strategy to match. The
consumers are outside the change and release apart; a harm is named, since
some apps cannot finish an upgrade inside twelve months, and the longer
lifetime would remove it; the promise already says, per element, which
changes break consumers and so need a new version, and releases are checked
against it; versions are told apart in the path, which names each one
served, and the unversioned path is stated as pinned to version 1 under its
promise; the stated promise already covers every element that the interface
offers or an app is observed to use, so the extension leaves out none and
changes nothing a request receives; the upkeep is counted; and the owner is
ready to take on the longer lifetime and has named its keeper. But a promise
is already stated in whole, its scope, its version and its lifetime, and the
developers know what they can expect: they are asking for a better one. The
distinguishing fact is the missing-promise (well-formedness) condition, the
only clause the proposal fails. It is the vocabulary's known but costly
decision. The owner decides the extension as a requirement change on the
stated promise, on its cost to consumers and to the provider; no entry
changes the design.

**Forces.** A stated promise lets the provider change what it does not cover,
and lets consumers plan against a date instead of a guess. The source's cost
is the other side: "Operational and capital expenditure … increases as
lifetime guarantees are extended." (via the register, CM-90), so the owner
must "find a balance between conflicting concerns" rather than over-commit.
A promise is kept only by discipline. The source says of a lifetime guarantee
that it "is not an architectural construct but a documentation element", and
OORP that marking an interface is "purely a matter of convention and
discipline" (both via the register, CM-90). By our reading, consumers still
rely on what the promise leaves out, and a version identifier invites more
versions than the lifetime was counted for.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory at the change that
publishes the promise, since a promise is a commitment its owner takes on,
and an element the provider offers but the promise leaves out is published
whether or not any known consumer uses it. Also mandatory at each recovery
change that withdraws, narrows or shortens the promise once published,
including letting a pinned default follow later versions (see
the [recovery](#inverse-recovery)). Each branch's record describes that
branch's own change, not the forward one. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that neither a new
commitment nor an exclusion passes for a simplification.

- **Current promise:** forward, what the provider has published or agreed
  about compatibility and support, none of which commits it in the four
  respects of the missing-promise condition: nothing at all, or such
  statements as an assurance that commits it in none of them, a period whose
  end has passed and under which nothing is still owed, a list of the
  changes already made, or a right to change anything at will; and the
  observed behaviour consumers rely on beyond it. In a recovery, the stated
  promise, or the part of it that is withdrawn.
- **Proposed revision:** forward, the promise: its scope, and the rule per
  covered element; its branch, permanent or versioned; on the versioned
  branch, where the identifier sits, what a request without a version
  receives now and at each later version, and whether the per-version promise
  covers it; each version's lifetime, with the notice before it ends; and the
  keeper. Where the provider had published a right to change at will, the
  promise replaces it for the covered elements, which is part of what the
  owner takes on. Each offered element that the move leaves out is named as
  an exclusion. It is still delivered after the change, but a later change may
  alter it in place or stop delivering it. Where a request without a version
  follows later versions, the covered elements are named as an exclusion for
  the consumers that send no version: each receives today's behaviour at the
  change, and the next version's, which may break it, when that version
  becomes the default. In a recovery, the narrower, shorter or withdrawn
  promise, with each version, element or period of service named as dropped
  for the consumers relying on it.
- **Classification:** the commitment added forward is a proposed revision
  that the owner takes on. Each exclusion, forward, and each drop in a
  recovery is a required user outcome, an external compatibility constraint,
  an incidental choice or a proposed revision, with the evidence. Any
  still-published element needs its contract owner's decision, even if
  labelled incidental. Only an evidenced never-published incidental choice, or
  an authorised revision, lets it proceed. An owed never-published outcome
  still needs its accounting and its owner's approval for a drop.
- **Before-duty:** forward, for each element that the provider offers or
  that a consumer is observed to use, covered or excluded, who bore a change
  that breaks its consumers before the move, with the evidence, as one of
  four. One entry serves every element that one statement settles. *The
  provider*, where a requirement puts the element's preservation on it, as a
  required user outcome or an external compatibility constraint, which for
  an exclusion is the Classification line's finding. *Its consumers*, where
  no requirement does and something that the provider has published or
  agreed with them already leaves its change to them, such as a right to
  change it at will. *Undecided*, where the provider's requirements and
  everything that it has published or agreed were read and neither says:
  nothing had decided it, whether or not its consumers coped with earlier
  changes, under no rule that left those changes to them. *Unknown*, where
  that evidence was not read, or does not let the first three be told apart.
  Unknown is no fourth before-state. It says that the before-state is not
  established, so the [obligations](#exclusions) give it no disposition.
  What follows differs by what is missing. Where the provider's requirements
  were not read, the Classification line cannot be completed with its
  evidence for an exclusion, the record is incomplete, and the exclusion
  does not proceed, by the authority precondition. Where they were read and
  hold none for the element, and what was published or agreed cannot be told
  to leave its change to consumers, the record can be completed. The
  behaviour verdict of the application is then undetermined for an
  exclusion, and for a covered element the improvement check counts nothing,
  until that is settled; the campaign's process says what follows an
  undetermined verdict. The owner's authorisation of an exclusion does not
  supply the evidence: it settles what the provider owes after the move, and
  not who owed what before it. An exclusion is a drop from
  what consumers may rely on where this line gives the provider or
  undecided, and none where it gives its consumers. The
  [obligations](#exclusions) for an element turn on this line. In a
  recovery, the published promise put each dropped version, element or
  period on the provider.
- **Affected consumers:** each consumer by observed use, which elements it
  uses and whether each is inside the promise; consumers who send no version;
  and consumers the inventory cannot see. The finding that no consumer uses
  an excluded element retracts neither its record nor, where it is a drop,
  its drop.
- **Authorising owner:** the party who owns the provider's published
  interface, and the recorded decision. The move stays a proposal until that
  decision exists.
- **Alternatives that keep the current promise:** forward, leave the design
  as it is, handling each change one at a time; a promise that covers every
  offered element and pins a request without a version to one version,
  excluding nothing; or a shorter first lifetime over that same scope and
  default, excluding nothing, which is open on the versioned branch alone,
  since the permanent branch has no lifetime to shorten. In a recovery, keep
  the published promise, its whole scope and each version's lifetime, as it
  stands. Narrowing it only for elements no consumer is known to use is not
  such an alternative: publication, not the inventory, made the commitment,
  so that narrowing is another revision under this record, with its own
  dropped elements. Register these as alternatives before the revision is
  chosen.

## Application

1. The designer names the interface, its consumers outside the change, and
   the harm a stated promise would remove. The consumers are inventoried by
   their observed use, element by element. The designer reads what the
   provider has published or agreed and what the interface serves, confirms
   that no part of a promise is yet stated or served, and enters what was
   found on the record's Current promise line.
2. The designer drafts the promise's scope: the elements it covers and, for
   each, which changes keep consumers working and which break them.
   Every element in observed use is inside the scope, or listed for the
   requirement record as an exclusion, as is every other offered element
   left out. For each element, covered or excluded, the designer records its
   before-duty, as one of the four values of the record's Before-duty line.
3. The designer chooses the branch, permanent or versioned. On the permanent
   branch, a change that would break a covered element is not made in place.
   On the versioned branch, the designer places the identifier for each
   versioned element, fixes what a request without a version receives,
   pinned to one version or following later versions, and states each
   version's lifetime and the notice before it ends. A following default is
   listed for the requirement record as an exclusion for the consumers that
   send no version.
4. The designer counts the upkeep, completes the requirement change record
   and registers the alternatives. The provider's owner decides, and names the
   promise's keeper.
5. The promise is published where consumers read it, and a release check is
   added that compares each release with the covered elements' recorded forms
   and behaviour. On the versioned branch, the identifier is introduced with
   one version, which is today's behaviour, and requests without a version
   still receive it. Recorded requests are replayed with and without a
   version. The move stops here.
6. Later, on the versioned branch, a change that breaks a covered element
   goes out as a new version beside the old one, under [expand, migrate,
   contract](entry-expand-migrate-contract.md) or [contain compatibility at a
   boundary](entry-contain-compatibility-at-a-boundary.md), and a version is
   retired at the end of its lifetime with its own requirement record. Those
   are later moves, not this one.

**Transition (conditional field).** Consumers outside the change already use
the interface, some through elements nobody documented. Two stopping states
are supported, each operable. In the first, the promise is published and
checked on every release, with no version identifier: the permanent branch's
final state, or the versioned branch before its identifier lands. In the
second, the identifier is in place with one version, today's behaviour, and
requests without a version receive it. In both, every consumer receives what
it received before. The requirement record is due before the promise is
published, and the transition is complete when the promise and its release
check are in place. A promise published without a release check is kept only
by discipline, and the improvement check below does not credit it. The
temporary owner of the transition is the provider's owner, and the promise's
keeper owns it after.

## Result

**Contracts.** The provider guarantees each covered element under its stated
rule, and on the versioned branch serves each version for its stated lifetime
to the consumers that name it. A request without a version receives what the
promise says it receives: under a pinned default, one version, which that
version's promise covers; under a following default, the newest version, with
no promise that a later version keeps it working. Consumers may rely on the
covered elements, as received under a version they name or a pinned default,
or under any request on the permanent branch, for the stated period. On the
versioned branch they plan against each version's stated end, and against
the notice before it. An element outside the promise may change in place,
and so may what a following default returns; the requirement record names
each exclusion, its before-duty, and who authorised it.

<a id="exclusions"></a>
**Preserved obligations.** Preserve every consumer's behaviour at the change:
each request, with or without a version, receives what it received before.
The promise constrains later releases; it changes no response now. The
move's **exclusions** are each offered element that it leaves out of the
promise and, under a following default, the covered elements as a request
without a version receives them. Who owed what for an element before the
move is a fact of the provider and not of the move. Three rows below, for a
change made in place to a covered element and the two for an exclusion,
therefore turn on the requirement record's Before-duty line, which gives the
provider, its consumers, undecided or unknown, whatever the record
classifies an exclusion as. Where the line gives unknown, a row gives no
disposition, since the process's accounting makes a verdict that rests on
unknown ownership undetermined. The record may enter the larger cost for
such an exclusion, a drop and a duty introduced for its consumers, as a
budget that is labelled as one. A budget is no disposition, and it does not
establish who owed what. No row holds the provider's judgement, change by
change, of
whether a consumer relies on what a change touches. Where a provider made
that judgement, it was the provider's way of not breaking consumers, whether
or not anything obliged it to. The rows account for the duty, and the burden
of the judgement is the improvement check's to count.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep each release within the promise for every covered element | Introduced for the provider, discharged by the promise's keeper. Where a requirement already put a covered element's preservation on the provider, that requirement is unchanged, and the promise adds its rule, its lifetime and its check | The release check, comparing each release with the covered elements' recorded forms and behaviour, per version served on the versioned branch |
| Serve each version for its stated lifetime, and give the stated notice before it ends | Introduced for the provider, on the versioned branch | The versions served, against their dates |
| Tell which version a request or record expects | Introduced for the provider, on the versioned branch | Replayed requests with a version, without one and with an unknown one |
| Name the version a consumer relies on | Introduced, on the versioned branch, for each consumer that wants the per-version promise; a consumer that names none receives what the promise gives a request without a version, which a pinned default covers and a following default does not | The consumers' requests |
| Serve today's behaviour to every consumer | Unchanged at the change; now stated for the covered elements | Recorded requests replayed before and after |
| Adapt, at a release, to a change made in place that breaks a covered element, as received under a version the consumer names or a pinned default, or in any request on the permanent branch | By the Before-duty line. *Its consumers:* removed. No party still owes it, since the provider does not make such a change in place, for as long as the interface exists on the permanent branch and within each version's stated lifetime on the versioned branch (the first two rows). *Undecided*, or *the provider:* no obligation arises. No rule put it on the consumers before the move, and no such change is made after it. *Unknown:* no disposition. Credited in none: the provider's introduced obligations are what rule the change out, and on the versioned branch the next row is owed in its place | The record's Before-duty line for each covered element, with the evidence, and the inventory's uses of it |
| Move to a later version by the stated end of the version that a consumer names or is pinned to | Introduced, on the versioned branch, for each consumer that names a version or is pinned to one, whatever the Before-duty line gives: no version, and so no such move, existed before. It falls due under the later moves of Application step 6, and not at this change. A consumer that sends no version under a following default is not within this row; the two rows for an exclusion hold what it owes | The versions served and their stated ends, against the consumers' requests |
| Keep an exclusion as its consumers found it | By the Before-duty line. *The provider:* dropped, on the owner's recorded authorisation of the requirement's revision. *Undecided:* recorded as dropped, on the owner's recorded authorisation. No party is shown to have owed it, so the accounting has no owner before the move to name. The element was published with nothing that left its change to its consumers, and this entry records its exclusion as the [guide](guide.md) has a published outcome recorded that a move lets the provider stop delivering; the move settles that the provider does not owe it. That the guide's rule is not applied where consumers were already told that the element may change is this entry's reading and not the guide's text. *Its consumers:* no obligation arises. The provider owed none before the move, by what it had published or agreed, and owes none after, so nothing is dropped. *Unknown:* no disposition. Whether a duty is dropped is not established; the Before-duty line says what follows. No preservation credit in any of the four. The exclusion is still delivered until a later change or, under a following default, until the next version becomes the default | The requirement record: each exclusion with its before-duty, the evidence for it, and its classification |
| Cope with a change to an exclusion | By the Before-duty line. *The provider:* introduced for each consumer that relies on the exclusion. *Undecided:* introduced for each such consumer. No rule had put the change on them, and the promise, by excluding it, does. *Its consumers:* unchanged. The same consumers owed it before the move and owe it after. *Unknown:* no disposition. Counted in each of the first three, and credited in none | The inventory's uses of each exclusion, with its before-duty |

**Costs and failure modes.** Every version served costs operation and
upkeep, and the cost grows with the lifetime. A promise without a release
check drifts from what releases do. A scope drawn from the documentation
rather than observed use leaves out an element consumers rely on, and a later
change breaks them with the promise's apparent consent. A lifetime promised
beyond what the provider can serve is broken later, at a higher cost in
trust. Versions multiply where each change is shipped as a new one.

**Verification benefit (conditional field).** The property is that each
release keeps every covered element compatible under its stated rule, and on
the versioned branch keeps each version served for its lifetime. The boundary
is the provider and its stated promise: a release is checked against the
covered elements' recorded forms and behaviour, not against each consumer's
build. Each consumer checks its own use against the promise. The benefit is
scoped by element and, on the versioned branch, by version selection: it
holds for covered elements as received under a version the consumer names or
a pinned default, and on the permanent branch for covered elements in any
request. The composition obligations that remain are that each consumer uses
only covered elements, or copes with changes to the rest; on the versioned
branch, that each names a version or relies on a pinned default, or copes
with a following default's changes; and
that the promise covers what consumers need, which the inventory and the
requirement record establish, not the release check. A consumer that relies
on an element outside the promise, or reads a covered element through a
following default, is outside this benefit. No count of promised elements
shows a saving.

## Check and recovery

Check **preservation** by replaying each consumer's recorded requests before
and after the promise is published and the identifier introduced, with and
without a version, and by checking that each element the provider offers,
and each element in the inventory, is either inside the promise or named in
the requirement record as an exclusion that the owner authorises. A consumer
that receives something different after the change, and an element, offered
or in observed use, that is neither covered nor recorded, falsify
preservation. An exclusion whose Before-duty line gives unknown neither
falsifies preservation nor supports it: the behaviour verdict is undetermined
for that element, since whether the move drops a duty is not established.
These are proposed checks, not results.

Check **improvement** with the next real or stated changes to the interface.
The permitted boundary is the covered elements, as received under a version
the consumer names or a pinned default, or in any request on the permanent
branch. Each change is classified from the
promise alone as compatible, released without consulting consumers;
breaking, released as a new version or held; or outside the promise. Where
the provider had judged each change case by case, by asking who relies on
what it touches, that judgement is the burden which the classification
replaces for the covered elements, and this check counts it; the obligations
table credits nothing for it. Where consumers bore a covered element's change
before the move, this check also counts the changes that they no longer meet
at a release, beside the provider's new upkeep; where the Before-duty line
gives unknown for a covered element, nothing is counted for it. On the
versioned branch, count as a cost each consumer's move to a later version by
its version's stated end. Count
the changes that could not be classified, the consumers that rely on
elements outside the promise and the consumers that send no version under a
following default, rather than crediting the move with them. Falsifiers
include a change to a covered element that the promise does not classify; a
release that breaks a covered element within a version; a consumer broken by
a change the release check passed, on a covered element it received within
that boundary; and a version withdrawn before its
stated end. A consumer broken by a change to an element the requirement
record names as an exclusion, or by a following default's move to a new
version where the record names that exclusion, is a recorded cost, not a
falsifier.
Either stopping state, with the release check in place, is supported.

<a id="inverse-recovery"></a>
**Inverse/recovery.** Before the promise is published, withdrawing the draft
changes nothing. Once it is published, consumers plan against it, so
withdrawing it, narrowing its scope, shortening a lifetime or letting a
pinned default follow later versions drops a published promise and needs
that branch's requirement record, due before the change that makes it. That
is the source's stated opposite, Relax Evolution Strategy. The catalogue
records it as not [weakening an over-specified
promise](entry-weaken-an-over-specified-promise.md)'s case, since a lifetime
forces no coordination between parts, and no entry makes that decision. The
source warns that reducing a guarantee for the current version may not be
feasible without contractual or trust issues (register, CM-65). Removing the
version identifier while one version is served changes no response, but a
consumer that names a version must be served as before, so it is a narrowing
of the promise's form, recorded like the others.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Every consumer changes with the provider, no named harm would be removed by a stated promise, or the owner will not take on a promise |
| `alternative-to` | [State each operation's precondition and postcondition](entry-state-pre-and-postconditions.md) | The missing decision is what one operation requires and returns, in one version, not what stays compatible across releases |
| `enables` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | The versioned branch is in place, so an old and a new form can be told apart at the interface, and a stated lifetime gives the contract step its removal condition |
| `enables` | [Contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md) | The version a consumer names is how the boundary tells which form it expects, and a stated lifetime bounds its bounded branch |
| `creates-need-for` | [Deprecate with enforcement](entry-deprecate-with-enforcement.md) | A version reaches the end of its stated lifetime with consumers still on it who will not move on their own |
| `inverse-of` | Relax the evolution strategy (unlinked) | The source's stated opposite: the owner withdraws, narrows or shortens the published promise, or lets a pinned default follow later versions. A requirement change under this entry's recovery record; not weakening's case, since a lifetime forces no coordination between parts |

## Evidence

**Origin.** Adapted from the *Interface Refactoring Catalog*'s Tighten
Evolution Strategy and Introduce Version Identifier, with OORP's Distinguish
Public from Published Interface, via the catalogue-moves register's CM-90.
The routing predicate, preconditions, near miss, cases, application steps,
transition, obligations and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced, and the sources' wording is not
adapted.

| Claim | Support and limits |
|---|---|
| The before-condition is consumers who cannot tell what to expect, from a provider that has promised no lifetime or support | Tighten Evolution Strategy: "Clients are not clear enough about what they can expect from the provider." and "the provider has not given any lifetime or support guarantees." Via the catalogue-moves register, CM-90 (A: the authors' sample applications and writers' workshops). Supports the entanglement, the missing-promise condition and the route, where no lifetime or support guarantee is given. The source has no provider that states some parts of a promise and not others, and this entry refuses one; the row below on what the entry carries says what is ours |
| The move goes from a weaker stated evolution strategy to a stronger one | The register's summary of Tighten Evolution Strategy: it moves between evolution patterns, for example from Aggressive Obsolescence to a Limited Lifetime Guarantee. No quotation is recorded. Supports the lifetime part and the alias. The register's Kinds line says that the tightening direction changes a published promise (CM-90); that is the register's reading. It does not say which parts that promise states or what the weaker pattern commits its provider to, and the pattern texts were not read. Where a promise was already stated, in whole or in part, moving to a stronger one is not this route's case but that of the first two contraindications. That a strategy was published does not decide it: one that commits the provider to nothing leaves this route open, and one that commits it to anything fails the missing-promise condition |
| A lifetime guarantee is a stated promise, not a structure | Tighten Evolution Strategy: "The life cycle guarantee that is targeted is not an architectural construct but a documentation element." Via the register, CM-90 (A). Supports the Boundary effect, and, by our reading, the release check and keeper this entry introduces so that the promise is kept |
| A version identifier, placed per element, lets consumers choose a version where several are served | Introduce Version Identifier. Before: "All clients invoke operations exposed by a single, unversioned endpoint." Step: "Decide where to place the Version Identifier for each API element to be versioned." After: "Once a Version Identifier has been introduced, clients can choose which version of an endpoint they want to work with (assuming that multiple versions are supported, as described in the Two in Production pattern)." Via the register, CM-90 (A). Supports the versioned branch and its version condition. By our reading the identifier alone promises nothing: the source's after-condition holds only where several versions are served |
| The upkeep grows with the lifetime, and the provider should not over-commit | Tighten Evolution Strategy: "Operational and capital expenditure … increases as lifetime guarantees are extended." and "Do not over-commit but find a balance between conflicting concerns". Via the register, CM-90 (A; the ellipsis is the register's). Supports the upkeep condition and the Forces |
| Tightening and relaxing are a stated dual | "This refactoring is the opposite of Relax Evolution Strategy." Via the register, CM-90 and its §4 inverse table (A). Supports the unlinked `inverse-of` row. The catalogue-moves disposition of CM-65 records Relax Evolution Strategy as not weakening's case, so the row stays unlinked |
| Reducing a stated guarantee may not be feasible | Relax Evolution Strategy: "reducing these guarantees for the current version may not be feasible without risking contractual or trust issues". Via the register, CM-65 (A). Supports the recovery's requirement record |
| Which interfaces are promised stable is a convention the provider must keep | OORP, Distinguish Public from Published Interface: "Identifying an interface as ‘published’ is purely a matter of convention and discipline." (L833; the source marks the word with TeX quotation marks). Via the register, CM-90 (A). Supports the scope part, the release check and the Forces. OORP's "published" interface is unstable and visible only inside a subsystem, and its "public" one stable and system-wide (L806, via the register, CM-80), the reverse of this catalogue's usage, in which a published element is one offered outside the change |
| Consumers rely on behaviour that was never promised | ES §2.2: Google AIP-180 (A), as [contain compatibility at a boundary](entry-contain-compatibility-at-a-boundary.md) records; Hyrum's law (R), via DM-A §1.6, as [weakening](entry-weaken-an-over-specified-promise.md) records. Supports the coverage condition's observed-use inventory. Not a fresh read |
| An explicit identifier names the API form; it does not establish the rest of the promise | MAP [Version Identifier](https://api-patterns.org/patterns/evolution/VersionIdentifier), Context/Problem/Solution, via catalogue-evolution CE-12 (saved public primary summary re-read; A). Supports the existing per-element version placement in general form. It supplies neither this entry's no-existing-promise predicate nor its coverage, defaults, lifetime, release check or recovery. Named uses are source illustrations, not applications of this entry; full book consequences remain unread |
| A hierarchical label expresses change severity after compatibility is defined | MAP [Semantic Versioning](https://api-patterns.org/patterns/evolution/SemanticVersioning), Problem/Solution, via CE-13 (saved public primary summary re-read; A). Consistent with the existing per-element classification condition only. A number triplet does not establish source, wire or semantic compatibility, enforcement or preservation. No triplet requirement, alias, signal or selection field is added; full book consequences remain unread |
| A finite lifetime tells consumers when a supported form expires | MAP [Limited Lifetime Guarantee](https://api-patterns.org/patterns/evolution/LimitedLifetimeGuarantee), Context/Problem/Solution and Related Patterns, via CE-14 (saved public primary summary re-read; A). Supports the existing versioned branch's fixed support period and stated end in general form. Its expiry-based permission to break or discontinue supplies no local removal authority or consumer-migration evidence. No numeric duration is adopted. The source's historical ten-month example names Google AdWords, not Twitter as CE-14 says; the durable disposition records the discrepancy |
| Permanent support retains compatibility work rather than forcing consumer upgrades | MAP [Eternal Lifetime Guarantee](https://api-patterns.org/patterns/evolution/EternalLifetimeGuarantee), Problem/Solution, via CE-15 (saved public primary summary re-read; A). Consistent with the existing permanent branch's compatibility commitment only. The source promises no discontinuation of a published version; this entry's branch lasts while the interface exists. The stronger non-withdrawal promise is recorded, not adopted. No feasible indefinite upkeep, security handling, check or recovery is established by the summary; full book consequences remain unread |
| **Recorded, not adopted:** a best-effort preview with no compatibility commitment | MAP [Experimental Preview](https://api-patterns.org/patterns/evolution/ExperimentalPreview), Context/Problem/Solution and Related Patterns, via CE-16 (public primary summary; A). Explicitly discloses absent functionality, stability and longevity commitments. That does not supply the whole promise this entry drafts, and can coexist with a stable version or carry a version identifier, which fails this entry's missing-promise condition. A preview label cannot withdraw an existing commitment. No preview branch, alias, signal, duration or stabilisation contract is added |
| Compatibility classification and observed use need more than wire-shape agreement | Google [AIP-180](https://google.aip.dev/180#guidance), Guidance/Adding components/Semantic changes, via CE-17 (fresh primary read; A normative guidance). Supports the existing checkable per-element rule and observed-use inventory in general form: source, wire and semantic compatibility are distinct; additions and defaults can break consumers. Its protobuf/JSON and independently updating consumer scope is explicit, and its examples are indicative, not an exhaustive oracle. [AIP-181](https://google.aip.dev/181#interface-based-stability-levels) and [AIP-185](https://google.aip.dev/185#interface-based-versioning) distinguish call-time from upgrade compatibility and explicit selection. These are consistent with this entry's release/upgrade distinction and version placement only. Source-specific preview expiry, emergency exceptions, request rejection without a default and infrastructure choices are recorded, not adopted. No concrete inventory, release result, authority or whole-route predicate is supplied |
| An API that is not semantically versioned is catalogued as a microservice anti-pattern, with semantic versioning as its remedy | Taibi, Lenarduzzi & Pahl's API Versioning (the author version, Table 1.2, read in full): "APIs are not semantically versioned." Its remedy: "APIs need to be semantically versioned to allow services to know whether they are communicating with the right version of the service or whether they need to adapt their communication to a new contract." Via the catalogue-smells register, CS-80 (M: 27 interviews, in which harm is the interviewees' perception). The register gives 6 of 27 interviewees and a median harm of about 6 of 10, and reads the count as reports of the anti-pattern; neither figure is a quotation. Our reading: the first sentence is consistent with the Entanglement's unversioned endpoint and with the third signal's requests that carry no version, and no more. It does not say that nothing is stated about what consumers may rely on, that the consumers are released apart from the provider, or what harm they bear. The remedy is consistent with the versioned branch, and no more: the record does not define semantic versioning, and the sentence names no scope, lifetime or release check. As the row on the version identifier says, an identifier alone promises nothing |
| **Recorded, not adopted:** a path with no version as a signal, with what is known of its detection | No signal of this entry is an interface whose paths carry no version. The third signal asks for a retirement plan that cannot state a window, or for forms that cannot be told apart. The catalogue-smells register's CS-80 reports a detector that matches interface paths (Walker, Das & Cerny 2020), whose count equalled its authors' manual count on two benchmark systems (76 and 62). The figures are the register's report. Under the register's three kinds of evidence this is *agreement*, on whether a path carries a version, with a count that the detector's own authors made. By register §4.6 and §6, no owner judged instances of a microservice smell as intended or not, and no effect was measured. The rule can mislead both ways. A path that carries a version, with no scope or lifetime stated, still leaves consumers unable to tell what they may rely on, so the detector's silence does not show that a promise is stated. This entry returns no match for that provider, by the missing-promise condition and the second contraindication. A path with no version is not this entry's case where a promise is already stated, as a permanent one may be, or where every consumer changes with the provider, as in the contrast. Since revision 7 the absence of a version identifier is one limb of the missing-promise condition. That makes it a condition of this move and not a signal of the kind, which a provider with a version in its paths and nothing promised has as much. The register proposes the first case as a near miss, on the ground that a version in a path is not the promise that this entry requires. The detector observes the fact, a version in a path. No source read has a provider with one and nothing promised, and none says that stating a promise does not apply there: that this entry refuses the provider is its own limit, in the second contraindication and an invented example. So no near miss is adopted on these sources. The findings are recorded with the refusal and are cited neither for nor against this entry's claims. No signal is added |
| Several versions served at once are a cost of the versioned branch | Tighilt et al.'s No API Versioning (the author copy, §4.3.7, read in full). The register quotes one fragment, without its subject: "it slows down development and deployment and leads to having to maintain multiple versions of the same APIs." The record's heading, its Contributes-to line and register §8.2 read it as what versioning costs; that reading is the register's. Via the catalogue-smells register, CS-80 (M for the catalogue: 27 papers and 67 open-source systems, with no count per entry; the fragment comes with no case). On that reading its second clause is consistent with the cost of the versions served at once, as the upkeep precondition counts it and the Costs state it, and with the Forces' reading that a version identifier invites more versions, and no more. It says nothing of a lifetime, of the release check or of the permanent branch. The register proposes the cost as a force. The Forces already weigh the expenditure that grows with lifetime guarantees, from the *Interface Refactoring Catalog*, and nothing is added to them. **Recorded, not adopted:** the first clause as a cost. This entry counts the release check and has a breaking change wait for a new version or be held, with which a slowing is consistent, and no more. No field states a general slowing of development or deployment, and the fragment does not say against what the slowing is measured. Nor is the fragment adopted as a contraindication: it gives no case, and the record quotes no alternative. This entry does not apply, or leaves the design as it is, where a promise is already stated or served, in whole or in part; where every consumer changes with the provider, for which the third contraindication and the contrast give added upkeep as the reason; where no named harm would be removed; and where the owner will not take on a promise, or will not leave an offered element outside it. The fragment names none of these cases. The nearest field is the upkeep precondition, which has the cost counted before the owner decides; it is a quality condition, not a ground to leave. Nothing is added to the Forces, the Costs or the contraindications |
| The entry carries a provider of which no part of a promise is stated or served, and refuses one stated or served in part | New synthesis, and a limit of this entry that the repository owner decided at revision 7. No source read has a provider that states some parts of a promise and not others, and revisions 3 to 6 of this entry, which carried one, were this catalogue's synthesis throughout. Tighten Evolution Strategy's before-condition, quoted in the first row, is consistent with the carried case, and no more: it says that no lifetime or support guarantee is given, and does not say whether elements were named or requests carried a version. Introduce Version Identifier's before-state, the single unversioned endpoint quoted above, is consistent with the condition's limb on what is served, and no more: it does not say what its provider had stated. These are this entry's rules, and no source read has a case of any: that a right to change at will, an assurance that commits the provider in none of the four respects, and a period whose end has passed, with nothing still owed under it, commit it to nothing; that a level of availability with no term is in none of the four respects and one for a stated term is a period of service; that a commitment to tell consumers of a change, before it or after, is notice; that an identifier on one element fails the condition as one on every element does; that a statement of how a breaking change goes out is a stated part; and the Before-duty line, with the obligations that turn on it and the undetermined verdict where it gives unknown. The refusal is a limit of this entry's application, which drafts a whole promise, and is no judgement of what a provider states |
| The routing answer, the missing-promise, coverage, checkable-promise, no-version and authority conditions, the permanent and versioned branches, the pinned and following defaults and the exclusion a following default records, the Before-duty line, the requirement trigger on publication, the two stopping states, the verification benefit, the near miss, the cases and the obligations | New synthesis. The requirement branch applies the pattern settled by `seed-contract-weakening-k142`, as in `tighten-a-synchronisation` |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |
| A versioned message identifies the format its sender expects the receiver to interpret | Hohpe/Woolf's public [Format Indicator](https://www.enterpriseintegrationpatterns.com/patterns/messaging/FormatIndicator.html), reconsulted from the saved primary text for the solutions register's CS-42 (A). Its version-number alternative requires sender and receiver to agree on the indicator's meaning. Consistent in general form only with this entry's existing versioned-branch identifier condition and Application step 3. The foreign-key and embedded-schema alternatives retain their own mapping/schema agreements; they are not new branches here. An indicator supplies no compatibility scope, default behaviour, service lifetime, notice, authority, release check or transition guarantee, and an existing version identifier fails this entry's missing-promise condition. No full move or correlation/return-address protocol is adopted. |

The mechanism sources are advocacy-level (A): a catalogue's sample
applications and workshops, and a pattern book. No source read measures how
often a stated promise prevents a broken consumer, how long lifetimes should
be, or what the release check costs. The two anti-pattern catalogues cited
through the catalogue-smells register's CS-80 rest on interviews, and on a
study of 27 papers and 67 open-source systems that gives no count per entry
(M for each, by the register). Neither measures an effect of versioning or
of its absence.

**Distinctions.** [State each operation's precondition and
postcondition](entry-state-pre-and-postconditions.md) states what one
operation requires and returns in the current version, and its predicate
needs callers who read the body to use the result. It says nothing about what
may change across releases, so its first clause fails where callers know what
a call does but not whether the next release keeps it; where both are
missing, the two compose. [Expand, migrate,
contract](entry-expand-migrate-contract.md), [contain compatibility at a
boundary](entry-contain-compatibility-at-a-boundary.md) and [deprecate with
enforcement](entry-deprecate-with-enforcement.md) each start from a form that
must change or go, and each needs forms that can be told apart, a window or a
removal condition, which this entry supplies; their predicates ask about a
target that changes a form, which this entry does not. [Weaken an
over-specified promise](entry-weaken-an-over-specified-promise.md) drops a
property that forces coordination between parts; a compatibility promise
forces none, so its unlinked `inverse-of` row, restoring a stronger property,
is not this entry, and this entry is not linked there. [Tighten a
synchronisation](entry-tighten-a-synchronisation.md) shares only a word.

**Kinds considered.** The register's secondary kind is `transition-obstacle`:
a missing promise obstructs retiring an old form. That question asks whether
consumers must move to reach a target, and this entry moves none and has no
target form; the transition entries it enables carry that route, and a reader
there reaches this entry through their need for a stated promise.
`implicit-composition` was considered: its question, whether the composition
needs a shared mutable state owner, is not this move's fact. A reader who
classifies the case under either keeps that rationale and reaches this entry
by key or through the relations.

**What each source preserves.** The *Interface Refactoring Catalog* states
for Relax Evolution Strategy and its dual that "Both these actions do not
change the API structure, but its developmental qualities and support
properties." (via the register, CM-65). It guarantees the API's structure at
the change only. Introducing a version identifier changes the structure by
adding the identifier, and the catalogue states no invariant for it in the
register. OORP's marking changes no code. This entry's preservation claim,
that every request receives what it received before, is its own, and it
credits neither source with more. The catalogue-smells register's record for
CS-80 states no preserved property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-90, CM-65 (the Relax trade-off and
the dual's invariant), CM-80 (OORP's terms), §1 (access and licences) and §4
(inverse pairs). The register's access was full for the *Interface
Refactoring Catalog*'s entries and for OORP's Migration patterns. The
quotations are the register's, which it checked against its saved source
texts. The *Interface Refactoring Catalog* is CC BY-ND 4.0, so it is
summarised in our own words with short attributed quotations; OORP is CC
BY-SA, and its wording is quoted, not adapted. The pattern names Aggressive
Obsolescence, Limited Lifetime Guarantee and Two in Production are cited as
the register names them; their pattern texts were not read. The rows on
unpromised reliance are carried from two admitted entries' evidence, which
are survey-mediated.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-80,
its Scope and use, §1, §2.1, §4.6, §5.3, §6, §7, §8.2 and §9. Its access was
full for Taibi, Lenarduzzi & Pahl's author version, with the published
chapter not read, and for Tighilt et al.'s author copy. The quotations are
the register's, which it checked against its saved source texts; its §2.1
says that table cells of these two sources were matched with gaps, every
word in order. The counts of interviewees, of harm and of
the detector's matches are the register's report, not quotations. The
taxonomy's author version is CC BY-SA 4.0, and its wording is quoted, not
adapted; Tighilt et al.'s catalogue is summarise-only and is briefly quoted.
API Versioning and No API Versioning name the anti-pattern, an absence, so
neither gives an alias; apply semantic API versioning was already one, from
the *Interface Refactoring Catalog*. The record's other sources, and what
was not adopted, are listed in the evidence register's disposition for
CS-80.

The solutions merge uses `docs/research/catalogue-solutions-a.md` CS-42,
§§1–2 and the referring §4 rows. Access is the saved public Format Indicator
problem/solution and three implementation alternatives through the book referral;
the full EIP book remains unread. EIP licences specified core elements under
CC BY 4.0, not surrounding prose; this addition is a fresh attributed summary.
Other message/correlation and AG1 format strands receive comparison-only status
in the durable solutions-outcome-format-and-authority-k542 record. Repeated
referrals are correlated evidence, not application or independent support.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The source's sample applications remain source
evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
admission session `promises-compatibility-k258`. Author and admitter of
revision 2: `promises-compatibility-k261`, integrating review
`promises-compatibility-k260`. Author and admitter of revision 3:
`compatibility-promise-partial-statement-k337`. Author and admitter of
revision 4: `compatibility-promise-partial-statement-k339`, integrating
review `compatibility-promise-partial-statement-k338`. Author and admitter of
revision 5: `compatibility-promise-partial-statement-k341`, integrating
review `compatibility-promise-partial-statement-k340`. Author and admitter of
revision 6: `compatibility-promise-partial-statement-k344`, a producer cut
by the integration of review
`compatibility-promise-partial-statement-k342`. Author and admitter of
revision 7: `compatibility-promise-partial-statement-k347`, a producer cut
by the integration of review
`compatibility-promise-partial-statement-k345`, on the repository owner's
decision that the entry refuses every promise stated in part. Author and
admitter of revision 8: `compatibility-promise-partial-statement-k349`,
integrating review `compatibility-promise-partial-statement-k348`. All eight
act under the repository owner's commission for the catalogue's admission
leaves (`catalogue-breadth-k20`). Author and admitter of revision 9:
`publication-scoping-incidental-label-c-k554`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `missing-decision`
answers `yes`, because the predicate requires consumers outside the change,
whose builds compose with the provider's releases, and the missing decision
is which of them work together; where every consumer changes with the
provider the local-rule side holds, which
`state-pre-and-postconditions` serves. The missing-promise clause, from the
vocabulary's known-but-costly exclusion, tells the move from its inverse. It
holds where no part of a promise is yet stated or served: nothing that the
provider has published or agreed commits it, no element carries a version
identifier, and no element is served in two forms at once. The route and the
first precondition state it in the same terms. A promise stated in whole and
one stated or served in part both fail it. The first is its owner's cost
decision, and no entry takes the second, on the repository owner's decision
that the entry refuses every promise stated in part (revision 7, which
withdraws the reading part by part of revisions 3 to 6). Coverage is one
rule for each element, in the route, its precondition and the preservation
check (revision 5). The obligations for an exclusion turn on who bore its
change before the move, which the requirement record's Before-duty line
establishes (revision 7). The line takes in the covered elements, whose
consumers' duty to adapt at a release has a row, and where it gives unknown
no row gives a disposition (revision 8). A commitment to
tell consumers of a change, before it or after, is notice and fails the
missing-promise clause (revision 8). The
Boundary effect separates nothing, so no regroup is owed. `kind: requirement`
triggers the `requirement` field, which is present, triggered on
publication, and describes the forward branch, including a following
default's exclusion of the consumers that send no version, and each recovery branch
on its own terms, with alternatives that keep the published promise whole;
the `transition` field is triggered by consumers outside the change; the
`checkability` field by the claim that a release is checked against the
promise rather than against each consumer, scoped to covered elements as
received under a named version or a pinned default, or in any request on the
permanent branch. The timetable near
miss tests the missing-promise (well-formedness) condition, the only clause
its proposal fails; the parser contrast tests the consumers-outside
(well-formedness) condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text.
Editorial evidence contribution by `evolution-version-promises-k510`:
catalogue-evolution CE-12–15 and CE-17 support only the existing version,
classification, lifetime and observed-use fields in the scopes stated above;
CE-16's no-commitment preview is recorded without adoption. Semantic fields,
aliases, routes and admission remain as at revision 8, still untested. The
durable evidence record maps the earlier locator to this text, retaining the
owner's partial-promise refusal and the two accepted accounting defects from
review k350. These sources neither repair those defects nor validate the
entry. No known use or trial exposure is imported.
Substantive revision 2 scopes the promise's benefit by version selection as
well as by element: a request without a version is pinned to one version,
under its promise, or follows later versions, which the requirement record
names as a drop of continued compatibility for the consumers that send none,
as [contain compatibility at a
boundary](entry-contain-compatibility-at-a-boundary.md) accounts for such a
default; the route, the coverage precondition, a contraindication,
Application step 3, the requirement record, the Result, the obligations, the
verification benefit, the improvement check and its falsifiers and the
recovery carry it (review k260 F1). It also restates the recovery's
alternative as keeping the published promise whole, since narrowing it for
elements no consumer is known to use is another revision with its own drops
(F2). The near miss now states as facts of its proposal the pinned default,
the stated promise's coverage and the owner's authority, and the example's
release check compares values as well as the schema. An editorial change by
`smells-missing-decision-k319` merged the catalogue-smells register's CS-80
as evidence: the anti-pattern and its remedy as consistent with the
Entanglement, the third signal and the versioned branch and no more, and the
cost of maintaining several versions as consistent, on the register's
reading of a fragment, with the upkeep precondition's count, the Forces and
the Costs and no more. A path with no version as a signal, a general slowing
of development as a cost, and the fragment as a contraindication are
recorded without being adopted. No alias, signal, near miss, route or
relation was added. No claim changed. Substantive revision 3 settles what
the entry says of a promise stated in part. Revision 2's route joined the
three parts with or and its first precondition joined them with and, so an
interface that names a version and states no scope or lifetime had two
verdicts. Both now ask whether some part is not stated, with a version
missing only where what is stated lets a later version differ, and a table
gives each combination one verdict. A part already stated is kept:
withdrawing, narrowing or shortening it is a drop with its own record, and
changing it for its cost is the first contraindication's question. The
lifetime's definition takes in permanence, each observation of the third
signal has its own reason, and the requirement record, Application steps 1,
3 and 5, the Transition, the obligations and the recovery carry the stated
part. An example has a version stated and no scope or lifetime. The routing
answer, the kind, the Boundary effect, the relations and the aliases are
unchanged. Substantive revision 4 settles two cases that revision 3 left
open (review k338 F1 and F2). A lifetime stated as a fixed period, with an
end and no versions, is a stated lifetime and needs no version. With a scope
stated nothing is missing, which is a new row of the table. Where the scope
is the missing part, the move keeps the period, read as the permanent branch
with an end. Once the end has passed, nothing is stated. The application
proposes no fixed period itself, and a lifetime in any other form has no row.
A scope is stated though it names only some of the offered elements, so
where every part is stated an element outside it makes nothing missing, and
a wider scope is the first contraindication's question. The move adds to no
stated part. Where another part is missing, each offered element outside a
scope stated before the move is recorded as outside it and is not dropped by
this move, and a proposal that also changes a stated part is two changes, of
which this move carries one. The opening paragraph, the route's coverage
clause and its predicate origin, the coverage precondition, A promise stated
in part and its table, the first contraindication, the requirement record's
Proposed revision line, Application steps 2 and 3, the sentence before the
obligations table, two evidence rows and this admission record carry these.
Editorially, the Boundary effect says beginning to serve two versions; the
evidence rows for CS-80 say that it added nothing where they said that
fields were unchanged, and name the fixed period and every part; the row on
the move between evolution strategies states a limit; and the example of a
promise stated in part gives version 1 a date and states its own default.
The routing answer, the kind, the relations, the aliases, the signals, the
near miss, the contracts, the obligations table, the checks and the recovery
are unchanged. Substantive revision 5 repairs two clauses of the route
(review k340 F1 and F2). Coverage is one rule for each element that the
provider offers or that a consumer is observed to use: it is covered by the
promise or named in the requirement record, as outside a scope stated before
the move where one already leaves it out, and otherwise as a drop that the
owner authorises. Revision 4's route joined its arms with or, so that an
offered element that nobody uses could go unrecorded, and its coverage
precondition opened by requiring every element in observed use to be
covered, which the move's own treatment of a stated scope does not do. The
route, the coverage precondition, the Proposed revision line, the contracts,
the row for an offered element left out, the preservation check and the
improvement check's recorded costs carry the rule, and the near miss states
its coverage in the same terms. A lifetime already stated in a form other
than the three, such as changes in place after a period of notice, is
outside the entry: its result has no branch that keeps one, and revision 4
called such a lifetime stated and gave no return for it. The opening
paragraph, a new clause of the route with its own precondition, A promise
stated in part, a new contraindication, the first contraindication and three
evidence rows carry the limit. Editorially, the row on the move between
evolution strategies no longer takes a published strategy for a promise
stated in every part (F3); the advice to start with a short lifetime says,
in the upkeep precondition, the last contraindication and the record's
alternatives, that it holds where the move states a first lifetime per
version (F4); and two rows of the obligations table say unchanged where they
said retained, which is not one of the five dispositions (F5). The routing
answer, the kind, the Boundary effect, the relations, the aliases, the
signals, the Application's steps, the Transition, the verification benefit
and the recovery have the text they had; the new clauses change what some of
that text applies to. Substantive revision 6 settles, as one contract, what
the entry says of a promise stated in part (review k342 F1 to F3). Revisions
3 to 5 read each part as stated or unstated, and three reviews in a row each
found a provider between two rows of that table. The entry now says what a
stated part consists of: a scope that gives each element it names a rule; an
identifier that names each form served; and a lifetime that is for the
interface, in two forms, or a period of service for every version. Notice
before a version ends is not a part, and neither is what a request without a
version receives. A period with no notice is a stated lifetime, which the
move keeps and adds no notice to; the opening paragraph had put notice
inside a lifetime per version. What is stated lets a later version differ
where an identifier or a lifetime per version is stated, or where the
provider has said that a breaking change goes out as a new version. That
fact decides whether the version is a missing part, and with a lifetime
stated for the interface it settles the branch, which the designer chooses
only where nothing stated settles it. The lifetime-form clause is now the
carried-form clause, and it denies by default: the table lists every case
that the entry carries, and a provider that fits no row gets no match. It
refuses a lifetime for the interface beside anything that lets a later
version differ, which is the case of an identifier beside a permanent
promise or a fixed period; a lifetime in any other form, or two at once; a
default already stated as following later versions; and several forms served
with no identifier for each. The rule per element says which changes break
consumers, and the branch says what becomes of such a change, so the
checkable-promise clause no longer names a new version off the versioned
branch. In the obligations table, the provider's case-by-case judgement is
dropped with each element that the move drops, and the consumer's duty to
cope with its change is introduced, whatever the record classifies the drop
as; both are unchanged for an element outside a scope stated before the
move. The opening paragraph, the route's carried-form and checkable-promise
clauses and its predicate origin, the missing-promise, carried-form and
checkable-promise preconditions, A promise stated in part and its table, the
contraindications for a promise stated in every part and for a form that is
not carried, the near miss, the Proposed revision line, Application steps 2,
3 and 6, the contracts, the sentence before the obligations table and the
rows of that table for the provider's judgement, each version's lifetime, an
element left out and the consumer's duty to cope, the evidence rows that
name a changed clause, the example of a promise stated in part and this
admission record carry these. The routing answer and its rationale, the
kind, the Boundary effect, the signals, the coverage clause and its
precondition, the Transition, the verification benefit, the checks, the
recovery, the relations and the aliases have the text they had; the new
clause changes which providers that text applies to. Substantive revision 7
narrows the entry, on the repository owner's decision that it refuses every
promise stated in part, and repairs its obligation accounting (review k345
F2 and F1). Four reviews in a row had each found a provider that the route
admitted and the application could not carry, and each was a provider that
stated or served some part of a promise. The entry now carries a provider
of which no part is stated or served. The missing-promise clause says so in
two limbs. Nothing that the provider has published or agreed with a consumer
commits it to keep an element compatible, to a period of service, to notice
of a change or to a stated way for a breaking change to go out. No element
carries a version identifier or is served in an older and a newer form at
once. A right to change at will, an assurance that names no rule and no
period, and a period whose end has passed commit the provider to nothing and
are carried. A promise stated in whole and one stated or served in part both
fail the clause and return no match, and no entry of the catalogue takes the
second. Revision 7 withdraws what revisions 3 to 6 built for the cases
between: the table of sixteen rows, the carried-form clause and its
precondition, the definition of a stated part, the rule by which what is
stated settles the branch, the kept fixed period, the arm of the record for
an element outside a scope stated before the move, and the kept identifier,
lifetime and pinned default. A version in a path with nothing else stated,
which revisions 3 to 6 carried, now gets no match. In the obligations, the
move's exclusions are each offered element that it leaves out and, under a
following default, the covered elements as a request without a version
receives them. The requirement record has a Before-duty line that says who
bore each exclusion's change before the move: the provider, by a
requirement; its consumers, by something published or agreed; or unsettled.
The provider's duty to keep an exclusion and the consumer's duty to cope
with its change turn on that line, where revision 6 called the first dropped
and the second introduced for every element left out. The row for the
provider's case-by-case judgement is withdrawn as a reasoning burden, which
the improvement check counts, and the row for a following default is folded
into the two rows for an exclusion. The route, the preconditions, the
record, the Contracts and the checks name an element left out as an
exclusion, where they named it as dropped. The opening paragraphs, a clause
of the Entanglement, the route's missing-promise, coverage and no-version
clauses and its predicate origin, a paragraph after the signals, the
missing-promise, checkable-promise, version, coverage, upkeep and authority
preconditions, the section that replaces A promise stated in part, the
first, second, fifth and last contraindications, the near miss, the
requirement record, Application steps 1 to 3 and 5, the Transition, the
Contracts, the obligations, both checks, the recovery, the evidence rows
that named a changed clause, the admission record, the agent premise and
the examples carry these. The carried-form precondition and the example that
carried a promise stated in part are gone, and that example's provider is
now an example of a refusal. The routing answer and its rationale, the kind,
the Boundary effect, the three signals, the consumers-outside and harm
preconditions, the third and fourth contraindications, the Forces,
Application steps 4 and 6, the costs, the verification benefit, the
relations and the aliases have the text they had; the narrowed clause
changes which providers that text applies to. Substantive revision 8 repairs
three joins that review k348 found, and carries no promise stated in part.
The requirement record's Before-duty line had one value, unsettled, for an
element that nothing had decided and for one of which the evidence does not
say. The first is a before-state that reading the provider's requirements
and what it has published or agreed establishes, and is now undecided, with
the dispositions that unsettled had. The second is unknown: no row gives it
a disposition, the verdict that rests on it is undetermined, as the
process's accounting has it for unknown ownership, and a cost entered for it
is a budget (F1). The line now takes in the covered elements, and a new row
holds their consumers' duty to adapt at a release to a change made in place
that breaks one: removed where the consumers bore the change before the
move, and none where they did not. A second new row holds the move to a
later version by a version's stated end, introduced on the versioned branch
for each consumer that names a version or is pinned to one (F2). Where the
provider's requirements were not read, an exclusion's Classification cannot
be completed and the exclusion does not proceed; where only what was
published or agreed cannot be told, the behaviour verdict is undetermined
for it. A commitment to tell consumers of a change is notice
whether it comes before the change or after, so a commitment to publish each
breaking change fails the missing-promise condition, where the section on
nothing stated had said that a promise of a published list of changes fails
nothing; an assurance is carried where it commits the provider in none of
the four respects, a lapsed period where nothing is still owed under it, and
a level of availability where it has no term; a notice given with no
commitment to give one commits the provider to nothing (F3). The route's
Choose-when is as it was, and the section and the first precondition's cell
now agree with it. The missing-promise and coverage
preconditions' cells, the section Nothing stated, a whole promise and a
promise in part, the Current promise and Before-duty lines, Application step
2, the Contracts' last sentence, the paragraph before the obligations table,
its last four rows, both checks, the evidence row on what the entry carries,
the admission record and the positive example carry these. Every other
field has the text it had. Substantive revision 9, by
`publication-scoping-incidental-label-c-k554`, repairs the requirement
record's Classification line under the guide's Conditional fields rule: any
still-published element needs its contract owner's decision, even if labelled
incidental, so that only an evidenced never-published incidental choice or an
authorised revision lets an exclusion or a recovery's drop proceed, and an
owed never-published outcome still needs its accounting and its owner's
approval for a drop. The forward exclusions, the Before-duty line, the
Affected consumers line, the alternatives, the recovery, the obligations and
the examples already key on publication and were read whole and left; the
positive example's authorised incidental exclusion rests on the owner's
decision. No route, signal, alias, relation or quotation changed. Revision 8
had no recorded application, so no exposure is carried.
Consumers identify this text by its enclosing VCS commit or export digest.

An editorial change by `solutions-outcome-format-and-authority-k542` adds
only Format Indicator consistency evidence, its provenance and this locator
note. No material claim, route, alias, admission or trial exposure changes;
when it was made, substantive revision 8 remained current, and revision 9
above, made later, is the current one. The external evidence register's durable
solutions-outcome-format-and-authority-k542 record maps old/new source locators.

An editorial change by `publication-scoping-incidental-label-c-k574` integrating review `publication-scoping-incidental-label-c-k573` (F6) restates the
preceding note, which said substantive revision 8 remains, as what held when
that change was made, and names revision 9 as the current one. No claim,
field, route, alias, relation, obligation, check, example or admission
changes; substantive revision 9, `publication-scoping-incidental-label-c-k554`'s admission and untested exposure
remain. The external evidence register's mapping row records the locator.

**Agent premise.** The human-era premise is that consumers cannot read a
provider's intentions and plan only against what it states, and that keeping
old versions is costly labour. An agent can draft the inventory, the per-element
rule and the release check cheaply, and an agent consumer may rely on
whatever it observes at least as much as a human does (DM-A's hypothesis, as
weakening records), so the observed-use inventory matters more, not less.
Neither changes who decides: committing the provider to serve a version, and
leaving an element outside the promise, stay with the owner.
Both are hypotheses for the trials.

## Examples

**Invented positive case.** In the tide-prediction service above, nothing
published or agreed commits the service, its one endpoint carries no version,
and it serves one form. The
inventory of partners' requests finds every documented field in use, and one
undocumented field, a station's display name, that two apps parse. A timing
field added for debugging is used by nobody. The owner chooses the versioned
branch: the version sits in the path, version 1 is today's responses, and
requests with no version are pinned to version 1, under its promise, until it
ends, so the default excludes nothing, and what they receive after that is
decided in version 1's retirement record; each version
is served for eighteen months after its successor ships, with six months'
notice. The promise covers every documented field and the display name. The
debugging field is left out, and the requirement record names it as an
exclusion. The service's requirements and what it has published and agreed
were read, and neither says who bore any field's change, so the before-duty
of every field is undecided. The emails that the team sends before a change
are notice that it has committed to nobody. The debugging field is recorded
as a drop, classified as an incidental choice and authorised, and coping
with a change to it is introduced for any consumer that the inventory cannot
see. For the covered fields no duty of the partners' to adapt at a release
arises, and the move to a later version by their version's stated end is
introduced for them. A comparison with version 1's recorded responses, their
schema and values, runs on every release, and partners' recorded requests are replayed with and
without a version.
The next change, a new field, is released without an email round; the one
after, a change of height units, waits for version 2.

**Invented case of a promise served in part, which the entry refuses.** An
invented parcel-tracking interface carries a version in its paths, and
serves versions 1 and 2 to couriers' and retailers' systems, each released
by its own organisation. Nothing says which fields a version keeps, or for
how long a version is served. Last month a status code was renamed inside
version 2 and broke a courier's dispatch system, and a retailer cannot tell
whether version 1 will outlast its next release. The consumers are outside
the change and the harm is named, but the missing-promise condition fails:
requests carry a version identifier, and two forms are served at once. The
entry returns no match. Its application would introduce an identifier with
one version, and here there are two that it has no rule for keeping. No
entry of this catalogue takes the interface. What to state of each version's
fields and lifetime is its owner's requirement decision.

**Invented contrast.** An invented command-line tool's configuration parser is
used only by the tool's own commands, in the same repository, and every change
to it lands with its callers in one commit. The team proposes to version the
parser's interface and serve each version for a year. No change is held and no
caller can be broken by a release it did not share, so the promise would add
upkeep and remove nothing. This tests the consumers-outside-the-change
condition, not the near miss's missing promise. Leave the design as it is.
