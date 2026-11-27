-- A configuration script to copy and edit. It adds one choice to the starter
-- table: a `.ravel-choice` file in the caller's directory picks the `default`
-- route or the `careful` one. Copy `static.lua` beside this file, because the
-- `require` below loads it from the directory of this file.

local starter = require "static"

local CHOICE_FILE = ".ravel-choice"
local OFFERED = { default = true, careful = true }
local OFFERED_TEXT = "default, careful"

local function choice_refusal(file, code, message)
  return ravel.refuse {
    code = code,
    message = "the choice file " .. file .. " " .. message,
    remedy = "write names from " .. OFFERED_TEXT .. " in " .. file
      .. ", separated by whitespace, or delete it",
  }
end

--- The names in the choice file of `directory`, separated by whitespace, or
--- nil when there is no such file. A file that cannot be read, and a name that
--- this configuration does not offer, give nil and a refusal.
local function read_choice(directory)
  local file = ravel.path_resolve(directory, CHOICE_FILE)
  -- A read is a measured source, so Ravel lists it in the notice. A failed
  -- read raises a table with `code` and `message`, which `pcall` catches.
  local ok, read = pcall(ravel.read_text, file, 4096)
  if not ok then
    if read.code == "source_missing" then
      return nil
    end
    local why = "cannot be read: " .. read.message
    if read.code == "source_not_regular" then
      why = "is not a regular file"
    end
    return nil, choice_refusal(file, "choice_unreadable", why)
  end
  local names = {}
  for name in read.text:gmatch("%S+") do
    if not OFFERED[name] then
      return nil, choice_refusal(file, "choice_unoffered", "names " .. ravel.json_encode(name)
        .. ", which this policy does not offer; it offers " .. OFFERED_TEXT)
    end
    names[#names + 1] = name
  end
  return names
end

--- The route of a starter kind, after the choice file of the caller's
--- directory. The careful choice raises the effort of the starter route.
local function chosen(base)
  return function(request)
    local names, refusal = read_choice(request.cwd)
    if refusal then
      return refusal
    end
    names = names or { "default" }
    if #names ~= 1 then
      return ravel.refuse {
        code = "one_choice",
        message = "choose one arrangement",
        remedy = "write default or careful in .ravel-choice",
      }
    end
    if names[1] ~= "careful" then
      return base
    end
    -- The fields of this table replace the fields of the base route.
    return {
      base,
      effort = "high",
      args = { "--model", base.model, "--effort", "high", ravel.prompt },
      reason = "careful choice",
    }
  end
end

local kinds = {}
for kind, base in pairs(starter.kinds) do
  kinds[kind] = chosen(base)
end

return {
  contract = 1,
  version = "owner-choice-1",
  kinds = kinds,
}
