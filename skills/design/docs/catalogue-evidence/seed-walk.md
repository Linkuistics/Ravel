# Seed walk: signal to entry

**A usability check of the catalogue's navigation, not evidence for any
entry.** The case is **invented** for this walk and is not drawn from any
trial system. Its "observations" are stipulated. Recorded by
`catalogue-structure-k125` and repaired by `catalogue-structure-k134` against
catalogue input digest `fa5fc504487fc96c`; card names are cursors bound to that
digest and go stale when the inputs change, which is intended.

## The invented case

A proposed design for a car-park billing service, written from its brief; no
implementation exists. The comparison design has two units: a **charging**
unit, whose one procedure reads the entry and exit times, reads the wall clock
to decide whether a grace period applies, looks up the tariff table, calls the
payment gateway and writes a receipt; and a **receipt-delivery** unit that
sends the receipt. Checking a tariff rule in this design needs a gateway
sandbox and frozen time. Callers of the service do not sequence its internal
steps.

Declared before any read: R = 8, F = 2, N = 2; general work of one local
regroup contract; two judgement attempts (the scope challenge and one
comparative judgement); the declared extent is one separating mechanism
family with one nominated regroup. No campaign gap is carried in.

**Correction (`example-attempt-funding-k193`).** This walk read guide step 4
as charging a judgement attempt for the scope challenge. As since clarified,
the challenge is general work, and attempts fund one possible submission for
each member plus the closing refresh: three for {S, G}. With the two declared
here, step 8 returns **capacity-incomplete** before S's full read, so step 9
illustrates navigation only. The walk is otherwise kept as recorded.

## The walk

| Step | Resource read | Charge | What the reader learned or decided |
|---|---|---|---|
| 1 | `lookup.md` (deliberately requested: the walk starts from a signal) | R1 | The signal stream's start cursor |
| 2 | Signal card `card-9584d37f9324b5e1.md` | R2 | A `caller-obligation` signal: callers repeat delivery sequencing. Does not match — callers here sequence nothing. Follow next |
| 3 | Signal card `card-74a13a12d62ebc98.md` | R3 | A `logic-effects` signal about acquisition changes forcing rule changes. Partial match. Follow next |
| 4 | Signal card `card-bb5fcdf42cb2139c.md` | R4 | "testing a calculation needs a live database, network, real clock or extensive effect mocks". Matches the tariff-check staging. Its primary link is the kind start, not an entry |
| 5 | Kind-start (decision) card `kind-logic-effects.md` | R5 | Question `logic-effects` rev 1: can the decision be expressed as values executed under a separate freshness/failure contract? Stipulated evidence: the charge depends only on entry/exit times, the grace rule and the tariff table; payment capture has its own failure contract. Answer **yes**, recorded with that evidence. Classification: "checking a tariff rule requires a gateway sandbox and frozen time because the calculation reads the clock and calls the gateway inline" |
| 6 | Yes-stream card `card-4812d3976bdc7e13.md` | R6 | One result: `separate-calculation-from-effects` rev 3, with its exact `logic-effects` predicate, Boundary effect, typed `regroup` relation and the fallback. The effect separates calculation and execution owners, so the family owes a current-unit regroup |
| 7 | No read: close the owed family (guide step 3) | — | Mechanism **S**: separate calculation from effects. Baseline units: charging and receipt-delivery; shared protocol: charge-then-deliver ordering and failure handling. Nominated regroup **G**: one owner for charging and receipt delivery, instantiating the entry's `regroup` relation (orchestration/publication grouping); no catalogue entry, so G needs a local contract. No known conflict with a required promise. Searched: that one pairing. Unsearched: groupings involving the tariff table's owner, recorded as unsearched, not as irrelevant or infeasible. No existing implementation, so no I/C/W delivery reservations are owed. Owed set closed: {S, G} |
| 8 | No read: fund the family (guide step 4) | — | Registered 0 + unfilled reservations 2 ≤ N = 2. Allocated: F1 for S's entry, F2 for the full read of G's local contract once written, the one unit of general work for writing it, one attempt for the scope challenge and one for the comparative judgement. Family funded; qualification may start |
| 9 | Register S (N1, filling its reservation), then read `entry-separate-calculation-from-effects.md` in full | F1 | Preconditions: values expressible — satisfied (stipulated); snapshot age — satisfied, the inputs are recorded times; shell preserves order and failures — **unknown**, the gateway's retry path is untraced. A preservation unknown prevents applicability: enabling work is to trace normal, partial-failure and retry paths. Near miss (last-seat reservation) does not apply: no shared state decides and acts. The entry's **check** is reached: preservation by identical-snapshot comparison through successful and failing external paths; improvement by the same tariff-change scenario before and after |

The walk stops here, by its charter: it has reached a real entry and its
check. The funded work that remains is G's local contract, its registration
and full read, the scope challenge and the comparative judgement.

## Result returned to the process

- Baseline: the unchanged design, available.
- Owed set, closed at step 7: {S, G}, with the nomination rationale and the
  searched and unsearched groupings above.
- Registered: S (N1) — not yet applicable; preservation precondition unknown;
  enabling work named.
- Reserved and funded but unread: G (one N reservation, F2, one unit of
  general work, both judgement attempts). **Required comparison
  incomplete**; no choice is available from this record.
- Spent: R6 of 8, F1 of 2, N 1 registered + 1 reserved of 2. Unread: the rest
  of the signal stream and every other kind.

This is a valid bounded result, not success.

**The existing-system contrast.** Had the service already existed, S and G
would each owe modification, bounded-component replacement and whole-system
replacement: six routes against N = 2. Step 8 would then return
**capacity-incomplete** before any member was qualified, and step 9's full
read would not happen under these allowances.

## Usability observations

- The route reached a real entry and its check in six routing reads and one
  full read, with the counter-move obligation visible on the card before the
  full read. Closing and funding the family added two recording steps and no
  reads.
- The signal stream is ordered by kind then text, with no kind filter. With the
  full seed it will be long; a reader starting from a signal pays R per signal
  until a match. Worth measuring in trials rather than changing now (the
  catalogue contract rejects a menu page).
- Ten of twelve kinds have only empty streams until the `seed-*` leaves land;
  the empty cards correctly carry the fallback text.
