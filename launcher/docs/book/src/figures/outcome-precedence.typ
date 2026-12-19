// How the outcome is chosen when failures and signals combine — UML activity.
// The only editable source of this figure: the flow from the end of supervision
// to the exit status, top to bottom, in the order of `run` and `settle` in
// crates/ravel/src/run.rs, each decision with its exit beside it, and the key. Nothing here has a coordinate: _activity.typ measures the text and
// places the nodes, and the drawing is _draw.typ's.
#import "_activity.typ": *
#import "_draw.typ": render

#let nodes = (
  initial("start"),
  action("cleanup", [Restore the entry mask, remove the result \ channel and restore standard output], limit: 300),
  action("signals", [Take the first available signal source: \ early Ravel CLI latch, runner outcome, \ late runner latch, another Ravel CLI \ latch read, then the look(true) snapshot], limit: 360),
  action("job-dir", [Clean up the job directory. \ Add any signal-state reports]),
  action("report", [If a signal overrides an original failure, \ report that failure. Then report every cleanup \ error and a process group that survives], limit: 340),
  decision("skills", [Skill resolution cancelled?],
    right: branch([[cancelled skill resolution]],
      outcome("skill-cancelled", [Keeps its own refusal \ skill_resolution_cancelled])),
    down: branch([[otherwise]])),
  decision("signal", [Signal found?],
    right: branch([[signal found]],
      outcome("cancelled", [Cancelled \ 129: HUP \ 130: INT \ 143: TERM], note: [Ravel returns no result \ to the caller. Cleanup \ failures stay as reports.])),
    down: branch([[no signal]])),
  decision("failure", [Original failure?],
    right: branch([[original failure]],
      outcome("original", [Original failure \ keeps its own exit status])),
    down: branch([[no failure]])),
  decision("cleanup-error", [Cleanup step failed?],
    right: branch([[cleanup error]],
      outcome("cleanup-failed", [5: first cleanup error])),
    down: branch([[no cleanup error]])),
  decision("group", [Process group survived?],
    right: branch([[group survived]],
      outcome("group-survived", [5: process group survived])),
    down: branch([[group absent]])),
  action("write", [Write the result and flush]),
  decision("written", [Write and flush succeed?],
    right: branch([[write or flush fails]],
      outcome("write-failed", [5: result write failed])),
    down: branch([[succeed]],
      outcome("succeeded", [0: Ravel returns the result unchanged]))),
)

#render(activity([How the outcome is chosen — UML activity], nodes, (
  [Blue: steps. Grey: outcomes. A diamond is a decision.],
  [The label in square brackets is the guard of a flow.],
  [Ravel attempts every cleanup step before it chooses an outcome.],
  [Signal sources have priority, not an order of arrival.],
  [The look(true) snapshot uses the Ravel CLI latch, then an eligible queued signal.],
  [The decisions run in order of priority: the first that applies gives the outcome.],
  [Cancellation wins over every outcome except a cancelled skill resolution.],
  [An original failure keeps its own status when cancellation does not apply.],
  [The write happens only when every earlier decision passes.],
)))
