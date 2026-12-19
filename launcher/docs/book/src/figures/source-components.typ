// Source responsibilities — C4 component view. The only editable source of this
// figure: entities, the boundary, relations and the key. Positions are placed by
// hand; sizes come from _c4.typ, which returns the layout, and the drawing from
// _draw.typ.
#import "_c4.typ": *
#import "_draw.typ": render

#let ents = (
  ent("front", "ravel", [Request checks and final outcome], [«component»], cx: 130, top: 0, w: 260,
    tech: [Rust: crates/ravel/src \ Reader thread and host runtime],
    desc: [Checks the request, the configuration script and its route. Controls host calls. Captures and delivers skills (crates/ravel/src/skills). Decides the final outcome.]),
  ent("lua", "ravel", [Lua worker], [«container»], cx: 740, cy-of: "front", w: 250,
    tech: [Separate process: same bin/ravel],
    desc: [crates/ravel/src/lua_worker \ Evaluates a Lua entry and requests host capabilities.]),
  ent("rhai", "ravel", [Rhai worker], [«container»], cx: 740, top: 300, w: 250,
    tech: [Separate process: same bin/ravel],
    desc: [crates/ravel/src/rhai_worker \ Evaluates a Rhai entry during the 2.x transition.]),
  ent("runner", "ravel", [runner], [«component»], cx: 130, top: 560, w: 260,
    tech: [Rust: crates/keyed-launch],
    desc: [Linked library code. Supervises harness runs and the final managed job inside the Ravel CLI.]),
  ent("harness", "external", [evaluation harness], [«external_system»], cx: 740, cy-of: "runner", w: 250,
    desc: [Program from settings. Returns data to the configuration script. Own result channel.]),
  ent("managed", "external", [final managed process], [«external_system»], cx: 740, top: 900, w: 250,
    desc: [Program that configuration script selects]),
)

#let bounds = (boundary("native", [Ravel CLI — one Rust process \ (bin/ravel)], ("front", "runner"), tag: [Container]),)

#let rels = (
  rel("front", "lua", [Evaluates a Lua entry], tech: [skills captured after worker cleanup], w: 170, dx: 10),
  rel("front", "rhai", [Or evaluates a Rhai entry], tech: [skills captured before the worker starts],
    out: ("right", 60), into: "left", seg: 2, side: "above", w: 170),
  rel("front", "runner", [Uses for each job], tech: [Rust library interface], w: 110),
  rel("runner", "harness", [Supervises harness run], tech: [during evaluation], w: 170, dx: 10),
  rel("runner", "managed", [Launches after evaluation], tech: [selected program and arguments], out: "bottom", into: "left", seg: 1, side: "above", w: 170),
)

#render(c4([Source responsibilities — C4 component view], ents, bounds, rels, (
  [Blue: Ravel code or process. Grey: external programs.],
  [Dashed outline: components inside the Ravel CLI, not a sandbox.],
  [C4 components here are internal code. None of them is a program that Ravel supports on its own.],
  [The runner has no separate process or installed executable.],
  [Arrows name use or supervision, not a complete chronology.],
  [One worker evaluates each entry: the Lua worker, or the Rhai worker for a Rhai entry.],
  [Lua: skill capture follows worker cleanup. Rhai: skill capture precedes the worker.],
  [Before managed launch: the worker ends. Ravel reaps it and removes its private directory.],
  [Every host call ends first. Each harness run completes its required cleanup.],
  [Harness-run data returns to the configuration script. It cannot complete the final session.],
  [The worker never receives the session-result context.],
  [Two Rust packages: crates/ravel and crates/keyed-launch.],
  [The Ravel CLI and either worker are separate processes of the same installed executable.],
)))
