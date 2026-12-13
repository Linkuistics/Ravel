# Check the harness diagrams

The live viewer renders the editable sources with Mermaid 12.0.0.
The standalone exports use Mermaid CLI 11.4.2 with Mermaid 11.17.2,
the default Dagre flow layout or the sequence layout, and Chrome for
Testing 159.0.8154.6 on macOS arm64. Each source sets its identifier seed,
spacing and line settings. The export uses a white background and the
neutral theme. A renderer or font change can alter the layout.

| Question | Editable source | Export |
|---|---|---|
| Which program controls the checks? | [Delivery diagram](skill-discovery/harness-channels.mmd) | [OpenCode delivery](skill-discovery/harness-channels.svg) |
| Which question reaches the human? | [Question sequence](skill-discovery/question-check.mmd) | [One revision](skill-discovery/question-check.svg) |
| Who limits corrections? | [Reply sequence](skill-discovery/blocked-stop.mmd) | [One correction](skill-discovery/blocked-stop.svg) |
| Where does the adapter run? | [Launch flow](lua-configuration/overview.mmd) | [Launch](lua-configuration/overview.svg) |
| Who decodes the answer? | [Decision sequence](lua-configuration/decide-sequence.mmd) | [Model choice](lua-configuration/decide-sequence.svg) |

In the launcher directory, put the pinned `mmdc` on `PATH` and set
`PUPPETEER_EXECUTABLE_PATH` to the matching Chrome headless shell.
Run `mise exec -- task docs:harness-views` to render each source in a
temporary directory and compare it with the export byte for byte.

To update an export, substitute its path without the extension for
`VIEW` in the command below. Run the check again, then inspect both the
SVG and the live view. Review all five together when the renderer changes.

```sh
mise exec -- mmdc -i VIEW.mmd -o VIEW.svg -w 1280 -t neutral -b white
```
