# The programs and skills ship together

Ravel 2.1.0 sets one release boundary for the launcher, the Looper,
its policy examples and the product's seven skill sources. The unversioned
`ravel` formula installs them from the same revision. Each source keeps its
own namespace and its own entry in the
[default skill directory](../../launcher/docs/adr/installed-skill-sources-are-the-default.md).
The [component layout](the-product-components-are-peers.md) still separates
the workspaces. The programs communicate over the public command line.

A session can load a rule from another source. For example, Grove's common
skill directs a session that records a decision to the process pack.
The launcher also has to deliver the events that the writing hooks handle.
Releasing each pack independently would let users install combinations
that never passed those checks together. A single package lets the release
test the combination users receive. It costs a Ravel release to distribute
even a small change to a skill.

## One owner for each installed source

The switch replaces `grove-core` with `looper` and `writing` with
`communication` in one upgrade. It adds `process` and retains `design`,
`engineering`, `requirements` and `research`. Keeping old and new aliases
together would expose two copies of the same skill to a request by bare
name. Pointing the aliases at a checkout would let a local edit change a
released installation. Each alias therefore leads to that release's copy
under the [source layout](../../launcher/docs/specs/skill-discovery.md#packaging-a-default-source).
Separately supplied sources keep their own owners.

Users who name a source or import a Grove example must update their
settings. The disabled `grove` formula points them to Ravel and the
migration instructions. Grove 22.15.0 is the last separate release.
The upgrade must free Grove's links before Ravel takes them and preserve
a way back until the replacement works. Removing the entry from the tap
would leave users following older instructions without an explanation.

## Compatibility

The commands stay `ravel`, `grove` and `grove-llm`, and workstreams stay
under `.grove/`. Lua adds the new features while Rhai retains its 2.0
behaviour. Combining the programs and removing Rhai belong together in
the [later major release](https://github.com/Linkuistics/Ravel/issues/10).
Waiting for that change would hold back the new skills for every user.
