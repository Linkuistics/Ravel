-- The starter route table: a kind maps to one command, exactly.
--
-- Each route is a command route. It names the program and its whole argument
-- vector, so this configuration needs no harness entry in settings.json.
-- `ravel.prompt` marks the place of the caller's prompt. A kind that `kinds`
-- does not list refuses as `kind_not_routed`, and the remedy names the kind.

--- One harness and model at `effort`, with the prompt as its last argument.
local function agent(effort)
  local model = "your-model"
  return {
    program = "my-agent-wrapper",
    args = { "--model", model, "--effort", effort, ravel.prompt },
    provider = "your-provider",
    model = model,
    effort = effort,
  }
end

return {
  contract = 1,
  version = "ravel/examples/static 1",
  kinds = {
    question = agent("low"),
    bugfix = agent("medium"),
    feature = agent("high"),
    migration = agent("xhigh"),
    architecture = agent("xhigh"),
  },
}
