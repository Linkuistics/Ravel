import { createHash } from "node:crypto"
import { readFileSync, realpathSync, statSync } from "node:fs"
import { dirname } from "node:path"
import { registerEvents } from "./events.mjs"

// OpenCode 2.5.1 resolves the last matching rule. Add defaults before
// existing permissions and narrow edits even under a blanket allow.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config/plugin/agent.ts#L63-L104
export default {
  id: "ravel.directories",
  async setup(ctx) {
    const { permissions, skills } = ctx.options
    const defaults = [...permissions]
    const restrictions = []
    for (const root of skills?.roots ?? []) {
      defaults.push({ action: "external_directory", resource: root + "/*", effect: "allow" })
      for (const resource of [root, root + "/*"]) {
        defaults.push({ action: "read", resource, effect: "allow" })
        restrictions.push({ action: "edit", resource, effect: "deny" })
      }
    }
    await ctx.agent.transform(editor => {
      for (const agent of editor.list()) {
        editor.update(agent.id, current => {
          current.permissions.unshift(...defaults)
          current.permissions.push(...restrictions)
        })
      }
    })
    if (skills) await register(ctx, skills)
  },
}

function inside(root, file) {
  return file === root || file.startsWith(root + "/")
}

async function register(ctx, { roots, agent: pending, digest }) {
  const file = process.env.RAVEL_SKILL_DELIVERY
  function checkRoots() {
    for (const root of roots) {
      if (realpathSync.native(root) !== root || !statSync(root).isDirectory())
        throw Error("OpenCode skill directory changed: " + root)
    }
  }
  function checkRecord() {
    checkRoots()
    if (!roots.includes(dirname(file)) || realpathSync.native(file) !== file)
      throw Error("OpenCode cannot identify the Ravel delivery record")
    const bytes = readFileSync(file)
    if (createHash("sha256").update(bytes).digest("hex") !== digest)
      throw Error("OpenCode skill delivery record changed")
    return bytes
  }
  const record = JSON.parse(checkRecord())
  const files = [file, ...record.applied.map(s => s.file), ...record.available.map(s => s.file)]
  const directories = [...new Set(files.map(name => dirname(name) + "/*"))]

  // The core checks owner and managed denials before this hook. Never
  // convert an ask or denial to an allow, including for a replaced link.
  // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/permission.ts#L248-L274
  // Match possible grants as broadly as OpenCode, then check the real
  // Unix path as supplied. A backslash can be part of a sibling's name.
  // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/util/wildcard.ts
  const key = name => process.platform === "darwin" ? name.toUpperCase() : name
  const keys = roots.map(key)
  await ctx.permission.hook("evaluate", event => {
    if (!["read", "edit", "external_directory"].includes(event.action)) return
    for (const resource of event.resources) {
      const target = event.action === "external_directory" && resource.endsWith("/*")
        ? dirname(resource) : resource
      const normalized = key(target.replaceAll("\\", "/"))
      const root = roots[keys.findIndex(prefix => inside(prefix, normalized))]
      if (!root) continue
      try {
        if (event.action !== "edit" && realpathSync.native(root) === root &&
            inside(root, realpathSync.native(target))) continue
      } catch {
        // An absent or unreadable target cannot establish the boundary.
      }
      event.effect = "deny"
      event.message = "Ravel permits only reads inside the retained skill directories"
    }
  })

  async function checkReads(sessionID, agent) {
    checkRoots()
    await ctx.permission.assert({ sessionID, agent, action: "external_directory", resources: directories })
    await ctx.permission.assert({ sessionID, agent, action: "read", resources: files })
  }

  // Each request, including a child or the first after compaction, builds
  // new system text. Do not put the caller's task into that shared text.
  // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/session.ts
  const events = await registerEvents(ctx, file, checkRecord)
  await ctx.session.hook("context", async event => {
    const { sessionID, agent, system } = event
    await checkReads(sessionID, agent)
    const start = system.length
    system.push({ type: "text", text: record.instructions },
                { type: "text", text: "Ravel delivery record: " + JSON.stringify(file) })
    await events.deliver(event)
    // Claude Agent has already copied the system parts. Append only Ravel's additions.
    // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/provider/claude-agent/instructions.ts#L20-L35
    if (event.model.providerID === "claude-agent") {
      const prior = event.options.claudeCodeInstructions
      if (typeof prior !== "string") throw Error("OpenCode cannot supply Claude Agent instructions")
      const added = system.slice(start).map(part => part.text)
      event.options.claudeCodeInstructions = prior ? [prior, ...added].join("\n\n") : added.join("\n\n")
    }
  })

  // Mini sets the requested agent before each prompt. An unknown ID
  // stops primary work. Release it to the configured default (listed
  // first) only from the final registration, before prompt admission.
  // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/session/context.ts#L173-L175
  // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/agent.ts#L53-L70
  await ctx.session.hook("prompt", async ({ sessionID, messageID }) => {
    const session = await ctx.session.get({ sessionID })
    events.prompt(sessionID, messageID)
    if (session.agent !== pending) return
    const { data } = await ctx.agent.list()
    const primary = data.find(agent => !agent.hidden && agent.mode !== "subagent")
    if (!primary || data.some(agent => agent.id === pending))
      throw Error("OpenCode cannot establish the Ravel startup agent")
    await checkReads(sessionID, primary.id)
    await ctx.session.switchAgent({ sessionID, agent: primary.id })
  })
}
