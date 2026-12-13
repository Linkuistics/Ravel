import assert from "node:assert/strict"
import fs from "node:fs"
import path from "node:path"
import { createHash } from "node:crypto"
import { setTimeout as delay } from "node:timers/promises"

// Supply OpenCode's active messages, including failed and successful
// summaries. Observe the actual handler input and the model-facing outputs.
export async function exercise({ writing, hooks, history, histories, corrections, model, reload, directory }) {
  const events = () => fs.readFileSync("received", "utf8").trim().split("\n").map(line => JSON.parse(line))
  const calls = name => events().filter(e => e.event === name)
  const idle = (sessionID = "root", background = []) => hooks["experimental.idle"]({ sessionID, background })
  const request = async (sessionID = "root", messages = []) => {
    const event = { sessionID, agent: sessionID === "root" ? "chosen" : "general", model, messages, system: [] }
    await hooks.context(event)
    const parts = [...event.system, ...messages.flatMap(m => m.content)]
    return parts.flatMap(p => p.text?.match(/extra-[a-z-]+/g) ?? [])
  }
  const prompt = (messageID, delivery = "steer") => hooks.prompt({ sessionID: "root", messageID, delivery })
  const admit = id => history("root").push({ type: "user", id, text: "task" })
  const answer = (text, sessionID = "root") => history(sessionID).push({
    type: "assistant", id: "msg_" + text, model,
    content: [{ type: "reasoning", text: "hidden" }, { type: "text", text }]
  })
  const expectReply = (texts, afterBlock) => {
    const e = calls("reply").at(-1)
    assert.deepEqual([e.reply, e.texts, e.afterBlock], [texts.at(-1), texts, afterBlock])
  }
  async function duringCheck(change) {
    fs.writeFileSync("wait", "")
    const checking = idle()
    try {
      for (let i = 0; i < 300 && !fs.existsSync("checking"); i++) await delay(10)
      assert(fs.existsSync("checking"))
      await change()
    } finally {
      fs.unlinkSync("wait")
      await checking
      fs.rmSync("checking", { force: true })
    }
  }
  const tool = (tool, id, input) => ({ tool, sessionID: "root", id, input, agent: "chosen", messageID: "tool-step" })
  const question = tool("question", "ask", { questions: [{ header: "Colour", question: "Which?", options: ["Blue"] }] })
  for (let i = 0; i < 2; i++)
    await assert.rejects(hooks["execute.before"](question), /one:check[\s\S]*revise question/)
  fs.writeFileSync("allow", "")
  await hooks["execute.before"]({ ...question, id: "retry" })
  assert.equal(calls("question").length, 2)
  if (writing) {
    const off = path.join(process.env.HOME, ".local/state/technical-communication/off")
    const coded = { ...question, id: "coded", input: { questions: [{ question: "Take B1 or B2?" }] } }
    await assert.rejects(hooks["execute.before"](coded), /writing-in-controlled-english stopped this question/)
    fs.writeFileSync(off, "")
    await hooks["execute.before"]({ ...coded, id: "off" })
    fs.unlinkSync(off)
  }
  assert.deepEqual(calls("question")[0].questions, [
    { header: "Colour", question: "Which?", options: [{ label: "Blue", description: null, preview: null }] }
  ])

  const run = async (call, status, result) => {
    await hooks["execute.before"](call)
    const original = structuredClone(result)
    for (let i = 0; i < 2; i++) await hooks["execute.after"]({ ...call, status, result })
    assert.deepEqual(result, original)
  }
  answer("start")
  await run(tool("write", "failed", { path: "absent" }), "error")
  await run(tool("shell", "shell", {}), "completed", { output: "Wrote file" })
  await run(tool("edit", "edit", { path: "old" }), "completed", { output: "edited" })
  const before = ["extra-session-start", "extra-after-write"]
  const edited = { role: "tool", content: [
    { type: "tool-result", id: "edit", name: "edit", result: { type: "text", value: "edited" } }
  ] }
  async function afterEdit(later) {
    const messages = [structuredClone(edited), ...later]
    const event = { sessionID: "root", agent: "chosen", model, messages, system: [] }
    await hooks.context(event)
    assert.deepEqual(messages[0], edited)
    if (model.providerID === "claude-agent") {
      assert(!event.options.claudeCodeInstructions.includes("extra-after-write"))
      assert.equal(messages[1].role, "user")
      assert.match(messages[1].content[0].text, /extra-after-write/)
      assert.deepEqual(messages.slice(2), later)
    } else {
      assert.deepEqual(messages, [edited, ...later])
    }
    const text = [...event.system, ...messages.flatMap(m => m.content)].map(p => p.text).join(" ")
    assert.deepEqual(text.match(/extra-[a-z-]+/g), before)
  }
  await afterEdit([])
  const next = [{ role: "assistant", content: [{ type: "text", text: "finished" }] }]
  await afterEdit(next)
  await hooks.compaction({ sessionID: "root" })
  history("root").push({ type: "compaction", id: "bad", status: "failed" })
  await afterEdit(next)
  await run(tool("patch", "patch", { patchText: "*** Update File: old\n*** Move to: moved" }), "completed",
    { output: {}, metadata: { files: ["moved","added","added"].map(file => ({ file, status: "modified" })) } })
  await hooks.compaction({ sessionID: "root" })
  histories.set("root", [{ type: "compaction", id: "next", status: "completed" }])
  assert.deepEqual(await request(), ["extra-after-write","extra-session-start"])
  assert.deepEqual(calls("after-write").map(e => e.paths), [
    [path.resolve("old")], [path.resolve("moved"), path.resolve("added")]
  ])

  const first = "We keep plan-k1 open. Then plan-k2 and plan-k3 follow."
  answer(first)
  const waiting = [{ kind: "subagent", sessionID: "root", childSessionID: "first" }]
  await idle("root", waiting)
  assert.equal(calls("reply").length, 0)
  answer("child", "first")
  await Promise.all([idle("first"), idle("first")])
  assert.deepEqual(calls("delegate-reply").map(e => [e.delegateId,e.reply]), [["first","child"]])
  answer("late")
  await idle()
  expectReply(["start",first,"late"], false)
  assert.equal(corrections.length, 1)
  if (writing) assert.match(corrections[0], /writing-in-controlled-english held the end of this turn/)
  assert.match(corrections[0], /one:check[\s\S]*revise reply/)
  await idle()
  await request()
  answer("B")
  await run(tool("write", "write", { path: "file" }), "completed", { output: "written" })
  await prompt("steer")
  await prompt("steer")
  admit("steer")
  const written = { role: "tool", content: [
    { type: "tool-result", id: "write", name: "write", result: { type: "text", value: "written" } }
  ] }
  const steer = { role: "user", content: [{ type: "text", text: "steer" }] }
  const expected = ["extra-after-write","extra-session-start","extra-after-write","extra-prompt"]
  assert.deepEqual(await request("root", [written, steer]), expected)
  assert.deepEqual(await request("root", [written, steer, ...next]), expected)
  await hooks.compaction({ sessionID: "root" })
  histories.set("root", [{ type: "compaction", id: "correction", status: "completed" }])
  await reload()
  const restored = await request()
  assert(restored.some(t => t.includes("extra-session-start")))
  assert.equal(calls("after-write").at(-1).paths[0], path.resolve("file"))
  answer("C")
  await idle("root", [{ ...waiting[0], childSessionID: "second" }])
  history("second").push({ type: "idle", id: "cancel", outcome: "interrupted" })
  await idle()
  await idle()
  expectReply(["B","C"], true)
  assert.equal(corrections.length, 1)
  assert.equal(calls("reply").length, 2)
  assert.equal(calls("delegate-reply").length, 1)

  await prompt("new")
  admit("new")
  assert.deepEqual(await request(), ["extra-session-start","extra-prompt"])
  answer("new")
  await idle("root", waiting)
  await idle()
  expectReply(["new"], false)
  await prompt("cancelled", "queue")
  await request()
  answer("fixed")
  // Mini writes a settings message even if the input remains in the inbox.
  await duringCheck(async () => {
    history("root").push({ type: "agent-switched", id: "switch", agent: "chosen" })
    await prompt("queued", "queue")
  })
  expectReply(["fixed"], true)
  assert.equal(corrections.length, 2)
  admit("queued")
  await request()
  answer("queued")
  await duringCheck(async () => {
    expectReply(["queued"], false)
    await prompt("during")
    admit("during")
  })
  assert.equal(corrections.length, 2)
  await request()
  answer("joined")
  await idle()
  expectReply(["queued","joined"], false)
  assert.equal(corrections.length, 3)
  assert.equal(calls("prompt").length, 5)
  assert.deepEqual(calls("delegate-start").map(e => e.delegateId), ["first","second"])
  assert.deepEqual(calls("session-start").map(e => e.source), ["startup","compact","compact","compact"])

  // A lost checkpoint after a summary supplies neither a safe allowance
  // nor the text boundary. Recover the last answer without replaying input.
  histories.set("root", [{ type: "compaction", status: "completed", id: "lost" }])
  fs.unlinkSync(path.join(directory, createHash("sha256").update("root").digest("hex") + ".json"))
  await reload()
  await request()
  answer("recover")
  await idle()
  const recovered = calls("reply").at(-1)
  assert.deepEqual([recovered.reply, recovered.texts, recovered.afterBlock], ["recover", null, true])
  assert.equal(corrections.length, 3)
  assert.equal(calls("session-start").at(-1).source, "resume")

  histories.set("root", [])
  await prompt("clear")
  admit("clear")
  assert.deepEqual(await request(), ["extra-session-start","extra-prompt"])
  assert.equal(calls("session-start").at(-1).source, "clear")
  answer("abandoned")
  history("root").push({ type: "idle", id: "interrupted", outcome: "interrupted" })
  await idle()
  assert.equal(calls("reply").at(-1).reply, "recover")
  await prompt("fresh")
  admit("fresh")
  await request()
  answer("fresh")
  await idle()
  expectReply(["fresh"], false)
  assert.equal(corrections.length, 4)
  assert.equal(calls("prompt").length, 7)

  // A new job resumes an existing history. Never run old prompt handlers.
  history("root").push({ type: "idle", id: "finish", outcome: "succeeded" })
  fs.unlinkSync(path.join(directory, createHash("sha256").update("root").digest("hex") + ".json"))
  await reload()
  await prompt("resume")
  admit("resume")
  assert.deepEqual(await request(), ["extra-session-start","extra-prompt"])
  assert.equal(calls("session-start").at(-1).source, "resume")
  answer("resumed")
  await idle()
  expectReply(["resumed"], false)
  const compact = { type: "compaction", id: "new-summary", status: "running" }
  history("root").push(compact)
  await hooks.compaction({ sessionID: "root" })
  compact.status = "completed"
  histories.set("root", [compact])
  assert.deepEqual(await request(), ["extra-session-start"])
  assert.equal(calls("session-start").at(-1).source, "compact")
  const reasons = { sessionID: "root", agent: "chosen", model, messages: [], system: [] }
  await hooks.context(reasons)
  assert.equal(reasons.system.filter(s => s.text.includes("revise reply")).length, 1)
  // A success with no matching start has lost required write evidence.
  // A failed callback cannot silently let the next request through.
  await assert.rejects(hooks["execute.after"]({
    ...tool("write", "missing", { path: "lost" }), status: "completed", result: { output: "written" }
  }), /missing.*execute.before/)
  await assert.rejects(request(), /missing.*execute.before/)
  for (const e of events()) {
    assert.equal(e.sessionId, "root")
    assert.equal(e.cwd, process.cwd())
    assert.equal(e.model, model.providerID + "/" + model.id)
    assert.equal(e.skill, "one:check")
    assert.equal(e.harness, "opencode")
  }
}
