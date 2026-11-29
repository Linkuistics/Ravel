---
id: open-the-implementation
substantive-revision: 1
title: Open the implementation (a second interface that controls the strategy)
kind: re-conception
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [open implementation, strategy control interface]
conditional: [transition]
---

# Open the implementation

Adapted from row C47 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK5.5. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

A supplier keeps its primary interface, which says what it computes, and adds a
second, smaller interface through which a client chooses how: which of several
supported strategies, layouts or policies the supplier uses for that client.
Every strategy keeps the primary contract, and the current strategy stays the
default, so a client that never touches the second interface sees no change.

## Selection

**Entanglement.** A supplier hides an implementation strategy that suits some
of its clients' workloads and not others, such as a cache's eviction policy, a
collection's layout or a scheduler's batching. The clients it does not suit
cannot change it, so they work around it. Some reimplement the part they need.
Others depend on observed behaviour that the contract does not state, such as
the order in which work is done or a size at which it becomes slow. Changing
the strategy then breaks clients that were never meant to know about it, and
each client's workaround has to be understood with the supplier's internals.

### Route: caller-obligation

**Choose when:** Named clients reimplement part of a supplier, or depend on its
unstated behaviour, because its hidden strategy does not suit their workload;
the need concerns how the supplier computes (time, space, locality, order of
internal work), not what it computes; several strategies can each keep the
primary contract; and the clients that would use the control can tell which
strategy suits them. Check [the preconditions](#conditions), especially the
same-contract condition and the informed-client condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The workaround behaviour and the second interface are Kiczales's via DM
C47 and DM-A's notes on the limits of hiding. The informed-client condition
generalises the limit recorded in DM's row.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several clients each
reimplement the same part or each code around the same hidden behaviour, they
duplicate the supplier's work, which gives `yes`. A single client that depends
on an unstated behaviour pays the cost without duplicating anything, which can
give `no`. The move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the choice of strategy from its implementation.
Before, the supplier owns both: it picks the strategy and implements it, and
clients work around the choice without owning it. Afterwards, a client that
uses the second interface owns the choice for its own use, and the supplier
owns each strategy, the default and the primary contract under every strategy.
A responsibility under one owner is separated across two, so the current-unit
regroup alternative is owed (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: a client contains its own copy of part of a supplier,
  such as a side cache in front of a cache or a hand-rolled index beside a
  collection, and the reason given is performance or resource use rather than
  a missing result.
- `caller-obligation`: a client's correctness or speed depends on behaviour the
  supplier's contract does not state, such as the order of internal work or the
  size at which it slows, and a change to the supplier's internals broke it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The clients' need concerns how the supplier computes, not what: the same results, obtained with different time, space, order of internal work or locality | Well-formedness | Read each workaround and state what it obtains that the supplier does not provide. If it obtains a different result, the supplier lacks an operation or a promise, and this move does not apply |
| Several strategies can each keep the whole primary contract | Well-formedness | Write the contract that every strategy must meet and check each proposed strategy against it. A strategy that changes results is a different operation, not a strategy |
| The default is the current strategy, so a client that does not use the second interface sees the same behaviour as before | Preservation | Compare the supplier's behaviour without any strategy choice, before and after, including the unstated behaviour that clients were found to rely on |
| The clients that would choose can tell which strategy suits them | Quality | Name the workload fact each client would choose by. DM records the risk that clients choose "uninformed or wrong"; where they cannot tell, keep the choice with the supplier. An unsupported prediction makes this a probe candidate |
| Clients pay for the hidden strategy: reimplementations, workarounds, or breakage when the internals change | Quality | Count the workarounds and the incidents. If no client codes around the strategy, the second interface adds a promise and removes no work |
| Publishing the second interface is authorised | Authority | The second interface is a new published promise: every offered strategy must then be kept. The supplier's owner decides which strategies are offered and for how long |

**Contraindications and alternatives.** If the clients cannot tell which
strategy suits them, a second interface lets them choose "uninformed or wrong"
(DM's row), and the supplier keeps the choice: leave the design as it is, or
regroup the one client whose workload differs with the supplier. If a single
client needs the other strategy, regroup that client's use with the supplier
rather than publish a control. If clients depend on one stable characteristic,
such as a bound on time, publish that characteristic in the contract instead of
the strategy that produces it (Lampson's "Don't hide power", via DM-A). If the
workaround obtains a different result, add the missing operation instead.

**Near miss.** Several clients of a date-formatting library post-process its
output with their own code, which looks like coding around a hidden strategy.
But each client produces a format the library does not offer. The need is a
different result, not a different way of computing the same one, so the
same-contract condition fails. Add the missing format as an operation; a
second interface over the library's internals would not supply it.

**Forces.** Clients whose workloads differ get the behaviour they need without
reimplementing the supplier, and the strategy they rely on becomes a stated
promise rather than an accident. The supplier must keep every offered strategy
correct and supported, and clients that choose must know their own workload.
Complete hiding is "not generally possible" (Kiczales, via DM-A), but opening a
control widens what the supplier must keep. (DM C47)

## Application

1. The designer lists the clients that work around the supplier, what each
   workaround obtains, and the behaviour each relies on that the contract does
   not state.
2. The designer confirms that each need is a different way of obtaining the
   same results, and names the strategies that would meet the needs.
3. The supplier states the primary contract that every strategy must meet, and
   checks each strategy against it.
4. The supplier adds the second interface, with the current strategy as the
   default. The control is as small as the needs: a choice among named
   strategies, not access to internals.
5. Clients move one at a time: each selects its strategy and removes its
   workaround.
6. Clients that do not choose stay on the default and are not changed.

**Transition (conditional field).** The supplier is published, and clients
outside the change rely on its current behaviour, including behaviour its
contract does not state. Add the second interface beside the primary one, with
the current strategy as the default, so that every existing client stays
correct without change. Both the supplier without the control and the supplier
with it are supported stopping states. Each client that had a workaround
migrates when its owner chooses a strategy, and keeps the workaround until then.
Nothing is retired, so no requirement record is needed. Withdrawing an offered
strategy later is a contract change for the clients that chose it.

## Result

**Contracts.** The primary interface keeps its contract under every strategy.
The second interface offers named strategies and the default. A client that
chooses a strategy owns that choice and receives the primary contract's results
with the characteristics the strategy states. The supplier owns each strategy's
correctness and keeps the offered strategies until it retires one by a recorded
contract change.

**Preserved obligations.** Preserve the primary contract under every strategy,
and the default behaviour, including relied-on unstated behaviour, for every
client that does not choose.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Choose the strategy | Moved from the supplier to each client that uses the second interface; unchanged for the supplier's default | Review of each client's choice against its stated workload fact |
| Meet the primary contract | Unchanged in meaning; now discharged by the supplier under every offered strategy | The primary contract's tests, run against each strategy |
| Keep each offered strategy supported | Introduced for the supplier | The supplier's list of offered strategies and their stated characteristics |
| Reimplement or code around the strategy | Removed from each migrated client: no party still owes it | Each migrated client's behaviour and cost, before and after |
| Know the workload well enough to choose | Introduced for each client that chooses | The workload fact named in the client's choice |

**Costs and failure modes.** The supplier implements and tests several
strategies instead of one, and cannot later change or remove one without a
contract change. Clients can choose badly and get worse behaviour than the
default. A control that exposes internals rather than named strategies turns
the supplier's implementation into a published contract, which is the coupling
the move meant to remove.

## Check and recovery

Check **preservation** by running the primary contract's tests against every
offered strategy, and by comparing the default's behaviour before and after for
the clients that do not choose, including the unstated behaviour that clients
were found to rely on. These are proposed checks, not results.

Check **improvement** by counting the workarounds that remain among the
migrated clients, which should be none, and by measuring the characteristic
each client chose for under its strategy and under its old workaround.
Falsifiers are a strategy whose results differ from the contract's, a client
that is worse off with its choice than with the default, and a client that
again depends on a strategy's unstated behaviour.

**Inverse/recovery.** Before any client depends on the second interface,
removing it restores the baseline. A client that chose badly returns to the
default. Once clients depend on a strategy, withdrawing it is a contract change
for them and follows the transition in reverse.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No client codes around the strategy, or the clients cannot tell which strategy suits them |
| `alternative-to` regroup | Regroup the client whose workload needs another strategy with the supplier (unlinked) | Where one current client, or a few under one owner, needs the other strategy, put that use and the supplier under one owner, who picks the strategy internally; compare with a published control |
| `alternative-to` | Publish the characteristic clients rely on as part of the contract (unlinked) | Clients need one stable characteristic, such as a time bound, not a choice among strategies (Lampson's "Don't hide power", via DM-A) |
| `inverse-of` | Remove the second interface and fix the strategy (unlinked) | Clients chose badly, or the offered strategies cost more than the workarounds; a contract change once clients depend on it |

## Evidence

**Origin.** Adapted from DM's C47 transformation. The routing predicate,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Complete hiding is not generally possible, and clients respond by reimplementing or by "coding 'between the lines'" | DM-A's notes on the limits of hiding quote Kiczales 1992 (A/R). DM lists this among the limits of hiding a decision (DM C1). One survey only |
| A second interface that controls the implementation strategy lets clients tune it | DM C47 reports Kiczales 1992 and Kiczales et al. 1997 (A/R). One survey only (DM-A row 42), and no measured result |
| Clients may choose "uninformed or wrong" | DM C47's and DM-A row 42's cost cell. The cell does not say which cited work the quoted phrase comes from, so it is attributed to DM's row here, not to a named author |
| Publishing a relied-on characteristic instead of a strategy | Lampson 1983 via DM-A ("Don't hide power … desirable ones should not be hidden", R/A). The use as an alternative is new synthesis |
| A client offered a control may know less than the supplier's designer about how to set it | Ousterhout, on configuration parameters: "the user has even less knowledge to set those than the designer did."; his remedy is to minimise such parameters (the record cites his CS 190 notes and the SE Radio 520 interview for the source as a whole; summary access, the book not read). Via the catalogue-forces register, CF-40 (A: classroom experience). Supports the informed-client precondition and the contraindication that leaves the choice with the supplier. Our reading, for which cases: a configuration parameter that selects how the supplier computes is a control of the kind this entry publishes, and the observation bears on the informed-client condition: a user who knows less than the designer cannot name the fact to choose by. The source states it of users in general and prefers fewer parameters. This entry keeps it a condition on the named clients that would choose, so a client that can name the workload fact it chooses by still meets it. A parameter that changes what the supplier computes fails the same-contract condition instead |
| The same-contract and informed-client conditions, the separation of the choice and the regroup alternative | New synthesis |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.6 row C47 and §8.1 row C1. Also used:
the underlying `docs/research/decomposition-moves-a.md`, row 42, its notes on
the limits of hiding quoting Kiczales 1992, Hyrum's law and Lampson 1983, and
its interfaces paragraph citing Kiczales et al. 1997. Access here is
survey-mediated, with no fresh read of Kiczales or Lampson. No primary text is
quoted beyond the survey's short quotations.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-40
and §1 (access and licences). The register proposes the configuration-parameter
observation for
[assign each condition to its authority](entry-assign-obligation-to-its-authority.md),
where it is recorded and not adopted: the sentence names no participant with
authority over what a correct setting depends on. Access was summary:
Ousterhout's CS 190 notes and SE Radio 520 interview, with the book not read. The quotation is the register's, which it
checked against its saved source text. The source is summarise-only, and
nothing here adapts its wording. The criterion's name, pull complexity down,
gave no alias. It judges where a choice should sit and preserves nothing, so
this entry's preservation precondition stays its own.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-interface-granularity-k140`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. `caller-obligation` answers `either`, because the
predicate admits several clients each reimplementing the supplier and a single
client depending on unstated behaviour. The Boundary effect separates the
strategy choice, and the typed regroup alternative is present. No branch drops
a published promise, so no requirement field is declared. The date-formatting
near miss tests the same-contract (well-formedness) condition. That is a
different fact from the contrast, which tests whether any client pays for the
hidden strategy (quality). The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `forces-caller-obligation-k266` merged the configuration-parameter
strand of the catalogue-forces register's CF-40 as evidence for the
informed-client precondition and its contraindication, with no alias. No claim
changed.

**Agent premise.** The human-era premise is that a client's author cannot
change the supplier, and codes around it at some cost in effort. An agent can
read a supplier's implementation cheaply and may depend on its unstated
behaviour more readily, which would make a stated strategy choice more
valuable. It could also recognise its workload and choose a strategy better,
or worse, than a person. All of these are hypotheses for the trials. The
same-contract condition is semantic, and it does not change with who writes
the client.

## Examples

**Invented positive case.** An invented caching library evicts the least
recently used item. Three services that scan large tables through it each keep
their own side cache, because a scan flushes everything else from the shared
one. The library adds a second interface that selects a scan-resistant policy,
keeps least-recently-used as the default, and runs its contract tests against
both policies. The three services select the scan-resistant policy one at a
time and delete their side caches. Other clients choose nothing and see no
change.

**Invented contrast.** A report module sorts its rows with a library's
general-purpose sort. It is the sort's only client, the input is small, and
nothing in the module depends on how the sort works. A second interface to
choose the sort's algorithm would add a published promise and remove no
workaround. This tests the quality condition rather than the near miss's
same-contract fact. Leave it as it is.
