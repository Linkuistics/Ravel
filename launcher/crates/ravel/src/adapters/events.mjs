// OpenCode 2.5.1 server callbacks. The active session messages, unlike the
// provider transcript, retain identity, compaction status and synthetic input.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/schema/src/session-message.ts
import { execFile } from "node:child_process"
import { createHash, randomUUID } from "node:crypto"
import { constants, readFileSync, renameSync, writeFileSync } from "node:fs"
import { dirname, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const limit = 8 * 1024 * 1024
const directory = dirname(fileURLToPath(import.meta.url))

// A reload can occur between model steps. Keep a checkpoint in the private
// package, never in the immutable record or in the user's OpenCode history.
function checkpoint(sessionID) {
  const key = createHash("sha256").update(sessionID).digest("hex")
  const path = resolve(directory, key + ".json")
  let saved
  try {
    saved = JSON.parse(readFileSync(path, { flag: constants.O_RDONLY | constants.O_NOFOLLOW }))
  } catch (error) {
    if (error.code !== "ENOENT") throw Error("OpenCode cannot recover Ravel turn state", { cause: error })
  }
  const state = saved ?? { contexts: [], tools: [] }
  return {
    state,
    save() {
      const temp = path + "." + randomUUID()
      writeFileSync(temp, JSON.stringify(state), { flag: "wx", mode: 0o600 })
      renameSync(temp, path)
    }
  }
}

async function identity(session, sessionID) {
  const info = await session.get({ sessionID })
  const seen = new Set()
  let root = info
  while (root.parentID) {
    if (seen.has(root.id)) throw Error("OpenCode session ancestry is cyclic")
    seen.add(root.id)
    root = await session.get({ sessionID: root.parentID })
  }
  return {
    sessionId: root.id, delegateId: info.parentID ? sessionID : null,
    cwd: resolve(info.location.directory, info.subpath ?? "")
  }
}

function modelName(model) {
  return model ? model.providerID + "/" + model.id : null
}

function output(text, key) {
  if (!text) return
  try {
    const result = JSON.parse(text)
    if (typeof result?.[key] === "string" && Object.keys(result).length === 1) return result[key]
  } catch {
    // Malformed handler output adds nothing and cannot block.
  }
}

// A failed skill returns an empty success from the hook command. Losing
// the command itself is a delivery failure and must be visible to the job.
async function dispatch(options, file, agent, event, fields) {
  const timeout = options.timeouts[event]
  if (!timeout) return
  const input = { ...agent, ...fields }
  if (event === "reply" && Buffer.byteLength(JSON.stringify(input)) > limit) input.texts = null
  const args = ["skills", "hook", "--delivery", file, "--adapter", "opencode", "--event", event]
  const text = await new Promise((accept, reject) => {
    const child = execFile(options.executable, args, { timeout, maxBuffer: limit }, (error, stdout) => {
      if (error) reject(Error("OpenCode lost the Ravel hook command for " + event, { cause: error }))
      else accept(stdout)
    })
    child.stdin.on("error", reject)
    child.stdin.end(JSON.stringify(input))
  })
  return output(text, event === "question" || event === "reply" ? "block" : "context")
}

function visible(turn, message) {
  for (const part of message.content) {
    if (part.type !== "text" || !part.text) continue
    turn.reply = part.text
    turn.bytes += Buffer.byteLength(JSON.stringify(part.text)) + 1
    if (turn.bytes > limit) turn.texts = null
    turn.texts?.push(part.text)
  }
}

function openTurn(id, uncertain = false) {
  return { id, afterBlock: uncertain, texts: uncertain ? null : [], bytes: 0 }
}

// Promotion, not the prompt notification, admits input. A queue entry can
// still be cancelled. A promoted steer keeps the current text boundary.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/session/inbox.ts
async function capture(agent, messages, pending) {
  const { state, run, child } = agent
  const last = messages.findLastIndex(m => m.id === state.cursor)
  let fresh = messages.slice(last + 1)
  const summary = messages.findLast(m => m.type === "compaction" && m.status === "completed")
  if (!state.started) {
    state.started = true
    const resumed = summary || messages.some(m => m.type === "assistant" || m.type === "idle")
    if (child) await run("delegate-start")
    else await run("session-start", { source: resumed ? "resume" : "startup" })
    if (resumed) {
      const first = messages.findIndex(m => m.type === "user" && pending?.has(m.id))
      if (first < 0) {
        state.turn = openTurn(null, true)
        state.cursor = messages.at(-1)?.id
        fresh = []
      } else fresh = messages.slice(first)
    }
  } else if (summary && summary.id !== state.summary) {
    state.contexts = state.contexts.filter(c => c.due)
    state.tools = state.tools.filter(c => !c.done)
    await run("session-start", { source: "compact" })
  } else if (state.cursor && last < 0) {
    state.contexts = []
    state.tools = []
    state.turn = null
    await run("session-start", { source: "clear" })
  }
  state.summary = summary?.id
  for (const message of fresh) {
    state.cursor = message.id
    if (message.type === "idle" && message.outcome !== "succeeded") state.turn = null
    if (message.type === "user") {
      pending?.delete(message.id)
      state.turn ??= openTurn(message.id)
      if (!child) await run("prompt")
    }
    if (message.type === "assistant" && !message.error && state.turn) {
      visible(state.turn, message)
      state.model = modelName(message.model)
    }
    if (message.type === "synthetic" && message.id === state.turn?.correction)
      state.turn.delivered = true
  }
}

// Save the allowance and new boundary before delivery. The protocol makes
// a retry with the same synthetic ID idempotent.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/protocol/src/groups/session.ts#L459-L490
async function correct(session, sessionID, turn) {
  await session.synthetic({ sessionID, id: turn.correction, text: turn.reason })
  turn.delivered = true
}

async function finish(session, event, agent) {
  const { sessionID, background } = event
  const { state, run, child, save } = agent
  const turn = state.turn
  if (!turn?.reply || background.some(job => job.sessionID === sessionID)) return
  const fields = { reply: turn.reply, texts: turn.texts, afterBlock: turn.afterBlock }
  const reason = await run(child ? "delegate-reply" : "reply", fields)
  if (!child) {
    // A handler can run for seconds. Recheck admission before committing
    // the verdict. Pending inbox items alone do not invalidate it.
    const data = await session.context({ sessionID })
    // Mini can switch agents while queuing a prompt. Those settings do
    // not admit work. Only a change beyond settings invalidates the check.
    // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/schema/src/session-message.ts#L46-L74
    const last = data.findLastIndex(message => message.id === state.cursor)
    const settings = ["agent-switched", "model-switched", "location-switched"]
    if (last < 0 || data.slice(last + 1).some(message => !settings.includes(message.type))) return
  }
  if (!child && reason && !turn.afterBlock) {
    state.turn = { ...openTurn(turn.id), afterBlock: true, reason, correction: "msg_" + randomUUID() }
    save()
    await correct(session, sessionID, state.turn)
  } else {
    state.turn = null
  }
}

// A patch result names each actual destination, including a move. A
// failed operation with no such evidence cannot establish a write.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/tool/plugin/patch.ts#L280-L324
function destinations(call, event) {
  if (event.status !== "completed") return []
  const files = event.result.metadata?.files
  if (Array.isArray(files)) return files.filter(f => f.status !== "deleted").map(f => f.file)
  return call.tool === "patch" ? [] : [event.input?.path ?? call.path]
}

// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/tool.ts
async function registerTools(ctx, withAgent, enabled) {
  const writes = tool => enabled["after-write"] && ["write", "edit", "patch"].includes(tool)
  await ctx.tool.hook("execute.before", async event => {
    const { tool, messageID, id, input } = event
    if (!writes(tool) && !(enabled.question && tool === "question")) return
    const reason = await withAgent(event, async agent => {
      const calls = agent.state.tools
      const previous = calls.find(c => c.id === id && c.messageID === messageID)
      if (previous) return previous.reason
      const call = { id, messageID, tool, path: input?.path, cwd: agent.cwd, done: tool === "question" }
      if (tool === "question") call.reason = await agent.run("question", { questions: input.questions })
      calls.push(call)
      return call.reason
    })
    // Denying the form is a successful check. A retry must still be possible.
    if (reason) throw Error(reason)
  })
  if (!enabled["after-write"]) return
  await ctx.tool.hook("execute.after", event => {
    if (!writes(event.tool)) return
    return withAgent(event, async agent => {
      const call = agent.state.tools.find(c => c.id === event.id && c.messageID === event.messageID)
      if (!call || call.tool !== event.tool)
        throw Error("OpenCode missing Ravel execute.before for " + event.tool)
      if (call.done) return
      call.done = true
      const paths = destinations(call, event).map(path => resolve(call.cwd, path))
      if (paths.length) await agent.run("after-write", { cwd: call.cwd, paths })
    })
  })
}

// Claude Code keeps its running turn while OpenCode returns tool results. It
// defers system changes, but accepts new text alongside the results. Replay
// that text at the same boundary in the request, never in session history.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/provider/claude-agent/claude/sessions.ts#L401-L408
function deliverContexts(event, contexts) {
  const { messages, system } = event
  const claude = event.model.providerID === "claude-agent"
  const insertions = []
  const lastTool = claude ? messages.findLastIndex(m => m.role === "tool") : -1
  for (const context of contexts) {
    if (context.due && lastTool >= 0 && (context.name === "after-write" || context.name === "prompt")) {
      const result = messages[lastTool].content.find(p => p.type === "tool-result")
      if (!result?.id) throw Error("OpenCode cannot identify the Claude Agent tool result")
      context.anchor = { id: result.id, offset: messages.length - lastTool }
    }
    if (claude && context.anchor) {
      const { id, offset } = context.anchor
      const index = messages.findLastIndex(m => m.role === "tool" && m.content.some(p => p.id === id))
      if (index < 0 || index + offset > messages.length)
        throw Error("OpenCode lost the Claude Agent context boundary")
      insertions.push({ at: index + offset, text: context.text })
    } else {
      system.push({ type: "text", text: context.text })
    }
    context.due = false
  }
  for (const { at, text } of insertions.reverse()) {
    messages.splice(at, 0, { role: "user", content: [{ type: "text", text: "Ravel hook context:\n" + text }] })
  }
}

export async function registerEvents(ctx, file, checkRecord) {
  const { session, options: { skills } } = ctx
  if (typeof session.context !== "function") throw Error("OpenCode cannot read Ravel event history")
  const sessions = new Map()
  const prompts = new Map()
  const enabled = skills.timeouts
  function withAgent(event, action) {
    const { sessionID } = event
    if (!sessions.has(sessionID)) sessions.set(sessionID, { ...checkpoint(sessionID), pending: Promise.resolve() })
    const entry = sessions.get(sessionID)
    const { state, save } = entry
    // Serialize each agent's events independently. A broken bridge keeps
    // its queue rejected, so a later context cannot bypass the failure.
    entry.pending = entry.pending.then(async () => {
      const base = await identity(session, sessionID)
      if (event.model) state.model = modelName(event.model)
      async function run(name, fields = {}) {
        if (!enabled[name]) return
        checkRecord()
        const text = await dispatch(skills, file, { ...base, model: state.model }, name, fields)
        if (name === "reply" || name === "question") return text
        if (text) state.contexts.push({ name, text, due: true })
      }
      try {
        return await action({ state, save, run, child: !!base.delegateId, cwd: base.cwd })
      } finally {
        save()
      }
    })
    return entry.pending
  }

  async function observe(event, agent) {
    // The Promise adapter unwraps a response with a single data field.
    // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/adapter.ts#L185-L204
    const messages = await session.context({ sessionID: event.sessionID })
    await capture(agent, messages, prompts.get(event.sessionID))
    const { turn } = agent.state
    if (turn?.correction && !turn.delivered) await correct(session, event.sessionID, turn)
  }

  if (enabled.question || enabled["after-write"]) await registerTools(ctx, withAgent, enabled)
  await session.hook("compaction", event => withAgent(event, agent => observe(event, agent)))
  // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/session.ts#L193-L225
  if (enabled.reply || enabled["delegate-reply"]) {
    if (enabled.reply && typeof session.synthetic !== "function")
      throw Error("OpenCode cannot deliver a Ravel correction")
    await session.hook("experimental.idle", event => withAgent(event, async agent => {
      await observe(event, agent)
      await finish(session, event, agent)
    }))
  }
  const deliver = event => withAgent(event, async agent => {
    await observe(event, agent)
    const { contexts, turn } = agent.state
    deliverContexts(event, contexts)
    if (turn?.reason && !event.messages.some(m => m.content?.some?.(part => part.text === turn.reason)))
      event.system.push({ type: "text", text: turn.reason })
  })
  return {
    deliver,
    prompt(sessionID, messageID) {
      if (sessions.has(sessionID)) return
      if (!prompts.has(sessionID)) prompts.set(sessionID, new Set())
      prompts.get(sessionID).add(messageID)
    }
  }
}
