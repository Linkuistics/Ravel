---
id: state-pre-and-postconditions
substantive-revision: 1
title: Give each operation a precondition and a postcondition (design by contract)
kind: enabling
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [design by contract, introduce contract]
conditional: [checkability, transition]
---

# State each operation's precondition and postcondition

Adapted from row D33 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK5.9. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

## Selection

**Entanglement.** An operation's callers cannot use its result without reading
its body. Nothing states what a caller must establish before the call or what
the operation guarantees afterwards. Each caller re-derives both from the
implementation, or guards against inputs that the operation would in fact
accept. A change to the body can silently break a caller that relied on a
behaviour nobody stated.

### Route: caller-obligation

**Choose when:** A named sequential operation has no stated precondition or
postcondition that its callers can rely on; callers read or re-derive its body,
or add defensive checks, to learn what they must establish and what they will
get; its actual behaviour on the inputs that callers use can be established;
and a precondition and postcondition can be stated that admit every input on
which a consumer relies and promise no more than that behaviour. Check
[the preconditions](#conditions), especially the sequential condition and the
no-narrowing condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The division of labour is Hoare's and Meyer's via CR D33. The
no-narrowing qualification is our synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several callers each repeat
the same defensive check, or each re-derive the same condition from the body
before calling, they duplicate a protocol, which gives `yes`. A single caller
that must read the body to use the result pays the cost without duplicating
anything, which can give `no`. The move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The caller still owes whatever the operation needed
from it, and the operation still delivers what it delivered. The move states
those obligations; it does not move them. Moving a condition from one party to
the other is a different move
([Assign each condition to its authority](entry-assign-obligation-to-its-authority.md)).
The current-unit regroup counter-move is not owed by this entry.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: callers read an operation's body, or its tests, to find
  out which inputs it accepts and what its result means.
- `caller-obligation`: several callers repeat the same check, such as "the list
  is non-empty", before calling an operation that nobody has said requires it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The operation is sequential: no other party changes the state it depends on while it runs, or between the caller establishing the precondition and the call | Well-formedness | Trace the state the operation reads and every party that can change it. If another party can, the interaction needs an environment assumption ([State what a component assumes of its environment](entry-state-environment-assumptions.md)) |
| The actual behaviour on the inputs that callers use is established | Well-formedness | Read the body and tests, and ask the owner which behaviour is intended. If intended behaviour is disputed, that is a missing decision to return, not a contract to write |
| The stated precondition admits every input on which some consumer relies, and the postcondition promises nothing the implementation does not deliver | Preservation | Check each caller's inputs against the precondition, and the implementation against the postcondition. A precondition that would exclude a relied-on input narrows the promise: that is a requirement change ([Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md)) |
| The postcondition states only what callers need | Quality | A postcondition that fixes incidental detail becomes a promise that callers rely on. State what callers use, and name deliberate freedom |
| Callers read the body or repeat checks to use the operation | Quality | Count those callers. An unsupported prediction makes this a probe candidate |
| Publishing the contract is authorised | Authority | A stated contract is a promise to consumers outside the change. The operation's owner decides it |

**Contraindications and alternatives.** If other parties can change the
operation's state while it runs, a precondition is not enough; state the
environment assumption instead
([State what a component assumes of its environment](entry-state-environment-assumptions.md)),
or use [rely and guarantee conditions for shared-state concurrency](entry-give-each-thread-a-rely-and-a-guarantee.md)
(CR D8). If the stated precondition would move a check from the operation to
its callers, or the other way, use
[Assign each condition to its authority](entry-assign-obligation-to-its-authority.md).
If a small private helper has one caller beside it, and its body is its
clearest statement, leave it.

**Near miss.** A job queue's `take()` returns the oldest job and requires the
queue to be non-empty. Its callers run on several workers, and each checks
`is_empty()` before calling. Writing "precondition: the queue is non-empty"
looks like this move. But another worker can take the last job between one
worker's check and its call, so no caller can establish the precondition that
the call relies on. The distinguishing fact is interference, which fails the
sequential (well-formedness) condition. State the environment assumption, or
make `take()` report an empty queue as an outcome.

**Forces.** A stated contract lets callers use a result without expanding the
body, and lets the body change behind it. The precondition divides the labour:
"The stronger the precondition, the heavier the burden on the client[,] and
the easier for the supplier" (Meyer, via CR-A). Partial correctness does not
cover termination or resource sufficiency, which need separate arguments.
Every stated postcondition is also a promise. (CR D33)

## Application

1. The designer establishes the operation's actual behaviour on the inputs its
   callers use, from the body, the tests and the owner's intent.
2. The designer writes the precondition as the condition that callers already
   meet, and the postcondition as what callers use of the result.
3. The designer checks every caller against the precondition and the
   implementation against the postcondition. A caller that falls outside the
   precondition, or a relied-on behaviour that the postcondition omits, stops
   the move for that condition.
4. The contract is published where callers read it, and checked where the
   language allows, as an assertion, a type or a test.
5. Callers' repeated checks that the preceding result already establishes are
   removed one at a time. Checks that the caller really needs stay.

**Transition (conditional field).** Consumers outside the change already rely on
the operation's observed behaviour. Publish the contract without changing that
behaviour. A new runtime check of the precondition reports violations before it
rejects them. Both the documented contract and the reporting check are
supported stopping states. The operation's owner enforces the precondition only
once the reports show that no consumer violates it. A consumer that does
violate it turns this branch into a requirement change, which the owner
decides.

**Verification benefit (conditional field).** The property is the operation's
postcondition, given its precondition, which is its partial correctness. The
boundary is the operation. A caller's proof uses the stated contract without
expanding the body, and a change to the body re-checks only the operation
against its contract. The composition obligations that remain are to establish
each call's precondition from the preceding result, and to argue termination
and resource sufficiency separately. No count of contracts shows a saving.

## Result

**Contracts.** The operation states what callers must establish and what it
guarantees when they do. Callers reason from that contract. Behaviour outside
the precondition is undefined by the contract, and that is safe only because no
consumer relies on it.

**Preserved obligations.** Preserve the operation's behaviour on every input
that a consumer uses, and every result that a consumer relies on.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Establish the operation's precondition before a call | Unchanged in each caller, and now stated | Each caller's discharge, by review, assertion or test |
| Deliver the postcondition when the precondition holds | Unchanged in the operation, and now stated | Tests or a proof of the operation against its contract |
| Keep the contract true as the body changes | Introduced for the operation's owner | Contract checks run on every change |
| Argue termination and resource sufficiency | Unchanged, as a separate argument | A named argument or test of each |
| Repeat a check that the preceding result already establishes | Removed from each such caller: no party still owes it | Each caller's behaviour before and after |

Callers' re-reading of the body is reasoning burden. It belongs in the
improvement check below, not in this table as a removed obligation.

**Costs and failure modes.** Writing and maintaining contracts costs effort. A
postcondition that states incidental detail over-specifies the operation. A
precondition written from the implementation, rather than from the callers,
can exclude an input that a caller relies on. A contract written for an
operation that other parties interfere with is false, however carefully it is
worded.

## Check and recovery

Check **preservation** by exercising the operation on every input class that
its callers use, before and after the contract is published, and by running
the precondition check in reporting mode. These are proposed checks, not
results.

Check **improvement** by counting the callers that read the body or repeat a
check to use the operation, which should fall, and by changing the body in a
way that keeps the contract and confirming that no caller needs to change.
Falsifiers are a caller that still needs the body to use the result, a
reported precondition violation from a real consumer, and a postcondition that
fails on an input inside the precondition.

**Inverse/recovery.** Before enforcement, withdrawing the contract changes no
behaviour. After enforcement, relaxing the precondition only widens what
callers may do and is safe. Tightening it again is a requirement change.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | A private helper with one nearby caller, whose body is its clearest contract |
| `enables` | [Assign each condition to its authority](entry-assign-obligation-to-its-authority.md) | Once the conditions are stated, a condition checked by the wrong party can be moved |
| `alternative-to` | [State what a component assumes of its environment](entry-state-environment-assumptions.md) | Other parties change the operation's state while it runs, so a precondition cannot be established |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | Stating the contract would narrow what callers rely on, or the current behaviour promises more than callers need |
| `alternative-to` | [Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md) | Interference over shared state rather than over a message protocol |
| `inverse-of` | Withdraw the stated contract (unlinked) | The contract proves wrong before enforcement; a contract change after publication |

## Evidence

**Origin.** Adapted from CR's D33 design choice. The routing predicate,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A precondition and postcondition let callers use a result without expanding the body; each precondition is established from the preceding result | CR D33 reports Hoare 1969 §§3.2–4 (T) via CR-B and Meyer 1992 (A) via CR-A. CR rates it High |
| The precondition divides the labour between client and supplier | CR-A §1.1 quotes Meyer 1992 (A) |
| Partial correctness does not establish termination or resource sufficiency | CR D33 and CR-B's design-choice row (T) |
| Agents may reduce the manual tedium; the implication and termination obligations remain | CR D33's agent premise, from CR-B. A hypothesis, not a documented result |
| The sequential and no-narrowing preconditions, the routing answer, the boundary effect and the near miss | New synthesis. The sequential condition follows CR-A §1.1's distinction between sequential and reactive components |
| Stating the contract is catalogued as a refactoring | Schwentner's Introduce Contract (full access): document the pre- and postconditions and invariants, give each condition a named predicate method, and "Expose the predicate method by giving it the same visibility as the changed method." Via the catalogue-moves register, CM-49 (A). Supports the mechanism. Our reading: the exposed predicate is how a caller checks the precondition it must establish |
| Few languages check a contract directly | Schwentner: "Unfortunately, most programming languages support only a poor man’s DbC with assertions." (Introduce Contract). Via the catalogue-moves register, CM-49 (A). It bears on how a stated contract is checked, not on whether it is stated |
| **Recorded, not adopted:** an assertion inside an operation | Fowler's Introduce Assertion (card; summary access). Via the catalogue-moves register, CM-49 (A). Our reading: an assertion checks an assumption at one point in the code and states no operation's contract to its callers, so it gives no alias and supports no claim here |
| Maintaining contracts can repeat specification across a call hierarchy | Dordowsky 2015, §6.4, through catalogue-coordination CC-46 (R: one small avionics C case): "higher level functions partially repeat and aggregate" lower-level specifications. Consistent with the existing Costs' maintenance effort, and no more; no measured maintenance saving or application of this entry follows |
| **Recorded, not adopted:** concentrate algorithms and formal specifications in leaves and review simple callers; flatten calls or share specification predicates; expose internal state through a ghost variable | CC-46, DOR15 §5 and §6.4; [official paper](https://arxiv.org/pdf/1508.03894), scoped re-read. Leaf placement is a proposed design change, not an executed result. Neither it nor specification reuse is this entry's contract-stating mechanism. The ghost-state case supplies no universal exposure requirement. Our reading: the route requires an absent usable sequential contract, not formal proof at every level; Application/Result already permit review or tests and retain each caller's discharge. No contraindication, alias, route or assurance exemption is added |
| Stated operation guarantees reduce the need to infer behaviour from implementation | Catalogue-solutions CS-18: Evans’s [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), printed pp. 20 and 22, and [C++ Core Guidelines I.5](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#ri-pre) (bounded primary reads; A). General-form consistency evidence only for the existing contract-stating mechanism. Intent-revealing names do not state a complete contract; an assertion in a body need not expose it. Sequentiality, old-input acceptance, actual postcondition truth, authority, termination and resource sufficiency remain unqualified. No selection, enforcement, alias or check changes |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.2 row D33. Also used: the
underlying `docs/research/compositional-reasoning-b.md` design-choice row on
Hoare 1969, and `docs/research/compositional-reasoning-a.md` §1.1 on Meyer 1992
and Abadi & Lamport. Access here is survey-mediated, with no fresh read of
Hoare or Meyer. No primary text is quoted beyond the surveys' short quotations.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-49 and
§1 (access and licences). Its access was full for Schwentner's web catalogue,
which carries no licence, and summary for Fowler's card. The quotations are
the register's, which it checked against its saved source texts; nothing here
adapts either wording.

The editorial CC-46 merge used `docs/research/catalogue-coordination-a.md`
§3.7, §5.3 and §8.1. The register read DOR15 in full; this session re-read
§5, §6.4 and the concluding study limits in the official arXiv PDF (printed
pp.32–33, 36, 39–40). The short quotation is the register's checked quotation,
mapped to CC-46. This is an ACSL/Frama-C study, not SPARK. The proposal was not
evaluated, and the original study left proof obligations unresolved. This
correlated re-read adds no efficacy, tool-version or certification claim.

**Kind.** CR's source classification is re-conception. This entry classifies
the actual transformation as `enabling`: it changes no responsibility,
representation or algorithm, and it records the contract that separate
checking and later moves rely on (catalogue spec, Move kinds).

The editorial `solutions-interface-and-retrieval-k534` contribution is mapped
in `docs/catalogue-evidence/solutions-interface-and-retrieval-k534.md` in the Grove repository.
For catalogue-solutions CS-18, the saved primary DDD Reference’s complete printed pp. 20–22 and 24 summaries and cover licence were re-read; the public PDF was opened. CPP I.4/I.5/I.13/I.23 were read from the saved primary text. Only pp. 20/22 and I.5 contribute here. CC BY 4.0 for the Reference; CPP’s MIT-style grant; fresh summaries only, with no examples, code or diagrams reproduced. Other fields and AG1’s format lead remain in the external record.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-protocol-contracts-k138`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. `caller-obligation` answers `either`, because the
predicate admits repeated caller checks and a single caller that must read the
body. The job-queue near miss tests the sequential (well-formedness)
condition. That is a different fact from the contrast, which tests whether any
caller pays for the missing contract (quality). The evidence register holds the
record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change
by `seed-interface-specification-styles-k172` linked the now-admitted
give-each-thread-a-rely-and-a-guarantee entry (CR D8) in the contraindication and in
Relations; no claim changed. An editorial change by `caller-obligation-merges-k208`
merged the catalogue-moves register's CM-49: one alias for an established name
and the catalogues' evidence. No claim changed.
An editorial change by `coordination-leaf-complexity-k385` added CC-46's limited
maintenance-cost evidence and recorded the unadopted assurance/structure
proposals. No design field or claim changed; revision 1 and its original
admission/admitter remain current.

An editorial change by `solutions-interface-and-retrieval-k534` adds the
solutions register’s scoped consistency evidence only. Substantive revision
1, its original admission and untested exposure remain. No semantic field,
alias, route, relation, obligation, check or example changes; the external
record maps old/new locators and unsupported contracts.

**Agent premise.** The human-era premise is that writing and maintaining
contracts is tedious, so they are written only where the cost is paid back. An
agent may draft contracts and their checks cheaply. CR-B records that the
implication and termination obligations remain whoever writes them. An agent
drafting a contract from the implementation may also state what the code does
rather than what callers need, which over-specifies it. Both are hypotheses for
the trials.

## Examples

**Invented positive case.** A signal-processing library's `resample(samples,
rate)` works only when the samples' timestamps strictly increase, and returns
one value per grid point between the first and last timestamps. Nothing says
so. Four callers sort their samples first, and two of them read the body to
learn what an empty input returns. State the precondition, "at least two
samples, timestamps strictly increasing", and the postcondition, "one value per
grid point, linearly interpolated". Three callers produce their samples from a
recorder whose postcondition already orders them, so they drop their sort. The
fourth keeps its sort, because its input comes from a merge.

**Invented contrast.** A formatting helper `pad(text, width)` has one caller in
the same file, and its body is three lines. Stating its contract separately
adds a second statement to keep true and removes no caller work. This tests the
quality condition rather than the near miss's interference. Leave it as it is.
