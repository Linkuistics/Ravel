---
name: taking-a-measurement
description: Take a measurement with a suite, a script or a sweep whose subjects stay frozen during the run. Use before you start such a run, and before you report a measured result or compare two runs.
harnesses: [any]
---

<!-- Provenance: these rules come from Grove's common skill, `grove`: the
     section "The provenance of a measurement" of its references/execute.md.
     They moved here with their Grove words made general. -->

# Taking a measurement

This skill lets a session report a number that describes what it meant to
measure. Read it before you prepare a run of a suite, a script or a sweep. Read
it also before you report a measured result, and before you compare two runs.

The `checking-a-repository-wide-claim` skill is about the *pattern you
searched for*. This skill is about the *run*, and a run fails more quietly.
Nothing errors, and every command exits 0. But the run returns a number that
describes something other than what you meant to measure. **A suite, a script,
a sweep is an instrument, and an instrument you adjust mid-reading has not
read anything.**

**Finish every edit, then measure.** A script rewritten under the shell that
runs it is undefined, not merely untidy. So is an input rewritten under the loop
that reads it. *The edit looked harmless* is not the test. You cannot tell a
harmless edit from a load-bearing one, except by the reading that you no longer
have. To restart a run two minutes in costs less than the run that you have to
discard.

**Digest every subject before and after, and say which files those were.** A
digest is a hash of a file's content. A run's subjects are everything that it
*reads*, not only what it executes. They include the manifest that it takes its
work from, the notes that it takes its exclusions from and the fixtures that it
compares against. Freezing is the point of the digest. A run whose subject moved
under it does not measure the thing that it reports on, however small the move.

<!-- tc: depart synonym-rotation because the pinned rule statement says "launched", and the agreed description says "start" -->
**One measurement, one writer.** When two runs append to one output, they
produce a reading that is self-contradictory, not merely incomplete. The
contradiction is visible only if you read the whole of it. Also, **never infer
that a background job has finished from the return of the thing that launched
it**. A launcher returns when the launch succeeded, and that says nothing about
the work.

<!-- tc: depart synonym-rotation because the pinned rule statement says "confirm", and the rest of the file says "check" -->
**Confirm a re-run item by item, not by matching totals.** Two runs can agree on
a total and still disagree about which item did what. Compare the per-item
record. Where there is no per-item record, the re-run confirms nothing.
