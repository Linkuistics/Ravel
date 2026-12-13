# writing-in-controlled-english — design views

The [spec](../../specs/technical-communication.md) is the contract for the
always-on `writing-in-controlled-english` skill. These views show its layers, its
seven events, the precedence order with its markers, and lazy conversion. They
also show the switch, the reply log and the layers for each harness. When a
view and the spec disagree, the spec wins, and the view is fixed.

Run `task design:technical-communication` from `skills/communication`, then open
[the viewer](http://127.0.0.1:8770/). The server serves only this directory, and
`PORT=...` chooses another port. The `.d2` files and `diagrams.json` are the
editable sources. The `.svg` files are exports from D2 0.9.0 with the ELK
layout. After you edit a source, run `task design:technical-communication:render`
to export the views again. The viewer needs no network access.

Each graph view starts at a dark **Start here** node, and numbered edge labels
give the order of the steps. The sequence view starts at its first message.

| View | What it shows |
|---|---|
| [Layers and where they live](http://127.0.0.1:8770/#diagram-layers) | One skill directory with its hooks, Ravel's hook command, the hook core, the checker and the state directory |
| [The events](http://127.0.0.1:8770/#diagram-events) | What each event sends back to the harness, and when a question or a turn goes back to the model |
| [Precedence and its markers](http://127.0.0.1:8770/#diagram-precedence) | The order, and the marker that records each departure from it |
| [Lazy conversion](http://127.0.0.1:8770/#diagram-conversion) | The never-convert classes, the large-document fallback and the `jj split` step |
| [What the off file reaches](http://127.0.0.1:8770/#diagram-switch) | The layers that stop at their next event, and the text that no hook can reach |
| [Reply log records](http://127.0.0.1:8770/#diagram-log) | One file for each session, with start records, one reply record for each text and no reply text |
| [Layers per harness](http://127.0.0.1:8770/#diagram-harness-map) | How OpenCode, Claude Code and Codex carry the layers and why a command route refuses the applied skill |
