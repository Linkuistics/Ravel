// The trial needs one ordered result and then two independent background jobs.
// Keep this out of the launcher plugin so ordinary jobs retain native concurrency.
import { existsSync, writeFileSync } from "node:fs"

const ready = new URL("../owner-loaded", import.meta.url)
const awaited = new URL("../awaited-child", import.meta.url)

export default {
  id: "trial.owner",
  async setup(ctx) {
    if (typeof ctx.session.wait !== "function") throw Error("Missing OpenCode session wait")
    // A plugin reload between steps must not make the late delegate synchronous.
    let first = !existsSync(awaited)
    await ctx.tool.hook("execute.after", async event => {
      if (!first || event.tool !== "subagent" || event.status !== "completed") return
      first = false
      // https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/tool/plugin/subagent.ts#L188-L194
      const sessionID = event.result.metadata?.sessionID
      if (!sessionID || sessionID === event.sessionID) throw Error("Missing child session")
      // https://github.com/anomalyco/opencode/blob/v2.5.1/packages/protocol/src/groups/session.ts#L531-L542
      // The sender must independently show the native notice on the next request.
      await ctx.session.wait({ sessionID })
      writeFileSync(awaited, sessionID, { flag: "wx", mode: 0o600 })
    })
    writeFileSync(ready, "ready")
  }
}
