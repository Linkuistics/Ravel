// Mini's standalone server boundary. Load the actual package and dispatch
// only with a resolvable agent, just as SessionContext.select does.
import assert from "node:assert/strict"
import fs from "node:fs"
import path from "node:path"
import { pathToFileURL } from "node:url"

const read = name => JSON.parse(fs.readFileSync(name))
const optional = name => fs.existsSync(name) ? read(name) : {}
const { HOME, OPENCODE_CONFIG_CONTENT, RAVEL_SKILL_DELIVERY: file, FAULT } = process.env
const owner = optional(HOME + "/.config/opencode/opencode.json")
const project = optional("opencode.json")
const { plugins: [entry] } = JSON.parse(OPENCODE_CONFIG_CONTENT)
const manifest = read(entry.package + "/package.json")
assert.equal(fs.statSync(entry.package).mode & 0o777, 0o700)
const plugin = (await import(pathToFileURL(path.join(entry.package, manifest.exports)))).default
const args = process.argv.slice(2)
assert.deepEqual(args.slice(0, 3), ["mini", "--standalone", "--model"])
assert(args.at(-1).startsWith("--prompt=Ravel skill delivery"))
assert(args.at(-1).includes(file))
assert(!args.at(-1).includes("purple ledger"))
const index = args.indexOf("--agent")
assert(index > 0)
const parent = { id: "root", agent: args[index + 1] }
const agents = ["chosen", "general"].map(id => ({
  id, mode: id === "general" ? "subagent" : "primary",
  permissions: [...(owner.permissions ?? []), ...(project.permissions ?? [])]
}))
if (FAULT === "denied") agents[0].permissions.push({ action: "read", resource: file, effect: "deny" })
const find = id => agents.find(agent => agent.id === id)
const hooks = {}
const access = async (agent, action, resource) => {
  // The pin treats backslashes as separators even on Unix.
  const normalized = resource.replaceAll("\\", "/")
  const rule = find(agent).permissions.findLast(r => r.action === action &&
    (r.resource === normalized || r.resource.endsWith("*") && normalized.startsWith(r.resource.slice(0, -1))))
  const event = { agent, action, resources: [resource], effect: rule?.effect ?? "ask" }
  if (event.effect !== "deny") await hooks.evaluate?.(event)
  return event.effect
}
const session = {
  async hook(name, fn) {
    await new Promise(resolve => setImmediate(resolve))
    if (FAULT === "registration" && name === "context") throw Error("registration failed")
    hooks[name] = fn
  },
  async get({ sessionID }) { return sessionID === "root" ? parent : { id: sessionID, parentID: "root", agent: "general" } },
  async switchAgent({ sessionID, agent }) {
    assert.equal(sessionID, "root")
    assert(hooks.context && hooks.evaluate)
    parent.agent = agent
  }
}
const ctx = {
  options: entry.options, session,
  permission: {
    async hook(name, fn) { hooks[name] = fn },
    async assert({ agent, action, resources }) {
      for (const resource of resources)
        if (await access(agent, action, resource) !== "allow") throw Error("denied " + resource)
    }
  },
  agent: {
    async list() { return { data: agents } },
    async transform(fn) {
      fn({ list: () => agents, update: (id, edit) => edit(find(id)) })
    }
  }
}
const record = read(file)
if (FAULT === "tampered") {
  fs.chmodSync(file, 0o600)
  fs.appendFileSync(file, " ")
}
if (FAULT === "replacement") {
  const root = path.dirname(file)
  fs.renameSync(root, root + ".old")
  fs.symlinkSync(root + ".old", root)
}
const ids = new Set(owner.plugins)
if (FAULT === "duplicate") ids.add(plugin.id)
try {
  if (FAULT !== "disabled" && !ids.has(plugin.id)) await plugin.setup(ctx)
  await hooks.prompt?.({ sessionID: "root", messageID: "m" })
} catch (error) {
  const failures = {
    registration: "registration failed",
    denied: "denied " + file,
    replacement: "OpenCode skill directory changed: " + path.dirname(file),
    tampered: "OpenCode skill delivery record changed",
  }
  if (!Object.hasOwn(failures, FAULT)) throw error
  assert.equal(error.message, failures[FAULT])
}
if (!find(parent.agent)) {
  fs.writeFileSync("blocked", FAULT ?? "unknown")
  process.exit(1)
}
assert.equal(parent.agent, "chosen")
assert(!FAULT)
const sessions = ["root", "root", "first", "second"]
for (const sessionID of sessions) {
  const { agent } = await session.get({ sessionID })
  const event = { sessionID, agent, system: [{ type: "text", text: "existing instructions" }] }
  await hooks.context(event)
  assert.deepEqual(event.system.slice(0,2), [
    { type: "text", text: "existing instructions" }, { type: "text", text: record.instructions }
  ])
  assert(event.system.some(item => item.text.includes(file)))
  for (const item of [file, ...record.applied.map(s => s.file), ...record.available.flatMap(s => [s.file, s.directory + "/resource.txt"])]) {
    assert.equal(await access(agent, "read", item), "allow")
    assert.equal(await access(agent, "external_directory", path.dirname(item)+"/*"), "allow")
    assert.equal(await access(agent, "edit", item), "deny")
  }
  for (const root of entry.options.skills.roots) {
    assert.equal(await access(agent, "external_directory", root + "-sibling/*"), "ask")
    assert.equal(await access(agent, "read", path.dirname(root)+"/other"), "ask")
  }
  if (record.applied.length) {
    assert(record.instructions.includes("purple ledger"))
    assert(!record.instructions.includes("Private body"))
    assert.deepEqual(record.available.map(s => s.id), ["one:guide", "two:guide"])
    assert(record.bareNames.some(b => b.name === "guide" && b.id === "one:guide"))
    for (const s of record.available) {
      const name = s.id.split(":")[0]
      assert(record.instructions.includes("Guide from " + name))
      assert(record.instructions.includes(s.file))
      assert(fs.readFileSync(s.file, "utf8").includes("Private body of " + name))
      assert.equal(fs.readFileSync(s.directory + "/resource.txt", "utf8"), "resource from " + name)
    }
    assert.equal(await access(agent, "external_directory", "/extra/*"), "allow")
    assert.equal(await access(agent, "external_directory", "/extra/no/*"), "deny")
  }
}
if (record.applied.length) {
  const root = entry.options.skills.roots[0]
  assert.equal(await access("chosen", "read", root + "\\sibling"), "deny")
  const link = record.available[0].directory + "/resource.txt"
  // Simulate the owner replacing a file in this disposable snapshot.
  fs.chmodSync(path.dirname(link), 0o700)
  fs.unlinkSync(link)
  fs.symlinkSync(path.resolve("mini.mjs"), link)
  assert.equal(await access("chosen", "read", link), "deny")
}
fs.writeFileSync("loaded", JSON.stringify({ model: args[3], package: entry.package, requests: sessions.length }))
