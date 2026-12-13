// Inline global permissions would follow owner and project denials. Prepend
// defaults instead. OpenCode applies the last matching rule for each action.
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config/plugin/agent.ts#L63-L104
// https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/agent.ts
export default {
  id: "ravel.directories",
  async setup(ctx) {
    await ctx.agent.transform(editor => {
      for (const agent of editor.list()) {
        editor.update(agent.id, current => {
          current.permissions.unshift(...ctx.options.permissions)
        })
      }
    })
  },
}
