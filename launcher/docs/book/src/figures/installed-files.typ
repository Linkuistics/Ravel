// Installed files — UML deployment view. The only editable
// source of this figure: the enclosures with what they hold and
// the key. Nothing here has a coordinate: _deployment.typ measures the text and
// places every box, and the drawing is _draw.typ's.
#import "_deployment.typ": *
#import "_draw.typ": render

#let tree = node("host", [Host],
  dir("prefix", [PREFIX (the ravel keg)], flow: "col", gap: 26,
    dir("bin", [bin], flow: "row", gap: 30,
      artifact("front", "ravel", [ravel \ Ravel CLI with the Lua \ and Rhai engines and \ the linked runner], limit: 200),
      artifact("grove", "external", [grove \ grove-llm], limit: 200),
    ),
    dir("libexec", [libexec], flow: "row", gap: 30,
      artifact("policy", "external", [ravel-policy/ \ Rhai modules that choose \ a command for a Grove task], limit: 200),
      artifact("payload", "external", [skill-sources/ID/ \ Source payload, \ one for each of seven IDs], limit: 200),
    ),
    dir("share", [share/ravel],
      artifact("record", "external", [installation.json \ Homebrew only], limit: 200),
      artifact("examples", "external", [examples/ \ static, sample and llm \ in .lua and .rhai], limit: 200),
      artifact("alias", "external", [skills/ID \ Link to the payload], limit: 200),
      artifact("notices", "external", [notices/ \ REVISION, licences, \ THIRD-PARTY-NOTICES.md, \ grove.md, grove-llm.md], limit: 200),
    ),
  ),
  dir("shared", [Shared Homebrew prefix], flow: "row", gap: 30,
    artifact("shared-bin", "external", [bin/ravel, bin/grove, \ bin/grove-llm \ Links to the keg], limit: 200),
    artifact("shared-skills", "external", [share/ravel/skills/ID \ Link to the keg link], limit: 200),
  ),
)

#render(deployment([Installed files — UML deployment view], tree, (), (
  [Blue: the executable. Grey: other files. Outlines group directories.],
  [The Ravel CLI starts the same bin/ravel as its Lua or Rhai worker and checks its identity.],
  [The worker is a process role, not another installed executable.],
  [ID is one of communication, design, engineering, looper, process, requirements and research.],
  [Each skill link resolves through the keg link to its payload. Homebrew links no file inside a payload.],
  [The owner copies and edits the examples. Installed execution needs no separate language runtime.],
  [Release archives have the PREFIX tree without installation.json, with README.md and LICENSE at their root.],
)))
