-- A selection that a model makes. A kind that the starter table lists takes
-- its route directly, with no model call. For any other kind, Claude Code
-- chooses one route of the starter table by its description.
--
-- It needs a harness entry with an adapter and a budget in settings.json:
--
--     { "harnesses": { "claude": { "program": "claude", "adapter": "claude-code" } },
--       "budgets": { "harnessRuns": 1 } }
--
-- The harness signs in with your own Claude Code sign-in, and Ravel holds no
-- credential. The default budget is 0 runs. Without the setting, the decision
-- runs no harness and takes its fallback. Copy `static.lua` beside this file,
-- because the `require` below loads it from the directory of this file.
--
-- The model reads the names and the descriptions of the menu, never a route.
-- Its answer only picks a name, so it never reaches a program or an argument.

local starter = require "static"

--- When each route of the starter table fits. The model reads these texts.
local WHEN = {
  question = "A question to answer, with no change to any file.",
  bugfix = "A fix of a defect whose cause is known or easy to find.",
  feature = "New behaviour with a clear scope.",
  migration = "A change of a dependency, a format or an interface across many files.",
  architecture = "A design decision, or a task with an unclear scope.",
}

local choose = {}
for kind, route in pairs(starter.kinds) do
  choose[kind] = { route = route, when = WHEN[kind] }
end

return {
  contract = 1,
  version = "llm-triage-1",
  kinds = starter.kinds,
  otherwise = ravel.decide {
    ask = { harness = "claude", provider = "anthropic", model = "haiku", effort = "low" },
    choose = choose,
    question = "Which kind of work does this request describe?",
    -- The model also reads the caller's kind, such as "triage".
    sees = { "kind" },
    -- A failed run, an invalid answer or no budget takes this entry.
    fallback = "feature",
    timeoutMs = 20000,
  },
}
