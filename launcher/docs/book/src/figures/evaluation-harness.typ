// A harness run during evaluation and the later managed launch — UML sequence.
// The labels follow the menu example of chapter 4: ravel.decide asks the fake
// adviser, and the final fake sends the chosen name.
#import "_sequence.typ": *
#import "_draw.typ": render

#let parts = (
  part("caller", [caller]),
  part("cli", [Ravel CLI], kind: "ravel"),
  part("worker", [Lua worker], kind: "ravel"),
  part("run", [advisor \ harness run]),
  part("managed", [fake-agent \ (managed process)]),
)
#let rows = (
  msg("caller", "cli", [start-session \-\-kind review]),
  msg("cli", "worker", [Evaluate configuration script], create: true),
  msg("worker", "cli", [Host call for ravel.decide: harness advisor, model judge, question and menu]),
  msg("cli", "cli", [Find ./bin/adviser. Check the run budget]),
  msg("cli", "run", [Start in a new POSIX session with its own result channel and RAVEL_CONFIG_RUN. Standard input: question, menu, answer format and caller task], create: true),
  msg("run", "run", [Write the JSON choice short on standard output. Exit]),
  msg("cli", "cli", [Complete run group cleanup]),
  destroy("run"),
  msg("cli", "worker", [Return the run as a map], dashed: true),
  msg("worker", "worker", [Check the answer. Take the route short]),
  msg("worker", "cli", [Command route: fake-agent with short and the prompt], dashed: true),
  msg("cli", "cli", [Check route and reap worker]),
  destroy("worker"),
  msg("cli", "managed", [Launch fake-agent with short and the prompt], create: true),
  msg("managed", "cli", [end-session short through the session result channel], role: "result"),
  msg("cli", "caller", [After cleanup: short on standard output], role: "result"),
)
#render(sequence([Harness run during evaluation — UML sequence], parts, rows, (
  [Blue: Ravel processes. Grey: external participants. Green: the session result.],
  [The adapter claude-code builds the arguments of the run. The adviser also saves the question.],
  [An X ends the pictured lifetime after cleanup or reap.],
  [The run's answer goes to the configuration script. The managed process is a later launch.],
  [The adviser sends no end-session result. Only the final fake sends one.],
  [With \-\-json, the notice follows the supervision attempt. Without it, a text notice precedes the launch.],
  [ravel.run_harness uses the same path. The script then reads the map itself.],
  [In skill-review, one fake OpenCode program serves both calls. The decision run gets no skills.],
  [Only the review launch gets the private plugin and agent. Its delivery record holds the recovery rule, the description of the database guide and the prompt hook.],
), max-label: 130))
