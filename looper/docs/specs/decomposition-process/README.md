# Decomposition process views

Editable companion to the [process specification](../decomposition-process.md),
[existing-system path](../decomposition-existing-system.md),
[view contract](../decomposition-views.md) and
[catalogue contract](../decomposition-catalogue.md). Specifications own decisions;
these are visual summaries of a candidate method, not model-checking or
effectiveness evidence. Start each graph at its dark **Start here** node;
numbered edges show order. A state machine starts at its initial pseudo-state.

The [frozen judgement core](../decomposition-process.md#joint-evidence) owns the
current method: scoped support, explicitly labelled judgement and named gaps.
The [trial hypotheses](../decomposition-process.md#evidence-policy-hypotheses)
retain statistical accounting and unresolved acceptance, continuation, successor
and response questions without blocking authoring. Unestablished coverage remains
unclassified; absent authority supplies no continued-work or overrun permission.
The successor replay remains withdrawn.

## Read the evidence views

- [Joint admission](joint-admission.mmd): scope, required observations, premises,
  judgement and disagreement before deriving comparisons.
- [Origin evidence](origin-evidence.mmd): historical mapping, named invalidators
  and positive survivor checks under the common core.
- [Adequacy boundary](adequacy-boundary.mmd): supported complete consequences
  without waiving independent obligations.
- [Adequacy discharge](adequacy-uncertainty.mmd): paid, explicit acceptance with
  scoped or judged labels and no improvement/recovery credit.
- [Candidate preference](candidate-preference.mmd): supported comparisons,
  independent witnesses and gaps that cannot establish clearance.
- [Acceptance lifecycle](acceptance-lifecycle.mmd): paid checks on receipts or
  recorded invalidators; unestablished coverage remains unclassified.

The [support controls](../decomposition-catalogue-routes.md#origin-support-cases)
are invented examples. Conditional interval arithmetic is separate from premise
admission and funded reachability. The finite contract-enumeration example in
the core ends at its checked scope; its maintenance prediction is separately
labelled judgement. The P/C case retains archived mismatch, independent survivor
and historical/current scope distinctions. None establishes effectiveness.

## Delivery and reading limits

Static document checks establish source structure and links only. Any rendering
check must state which views were rendered; neither source checks nor presentation
establish semantic correctness, operational evidence or policy validation.


## Serve the editable sources

Use Grove design's static viewer with this manifest and Mermaid sources. It uses
pinned Mermaid 12.0.0 from a CDN and needs network access. Serve only a dedicated
presentation directory and recopy changed sources before inspecting them.

From the repository root:

```sh
presentation_dir=$(mktemp -d /tmp/grove-design.XXXXXX)
cp plugins/grove/skills/grove-design/assets/diagram-viewer.html "$presentation_dir/index.html"
cp docs/specs/decomposition-process/diagrams.json docs/specs/decomposition-process/*.mmd "$presentation_dir/"
python3 -m http.server 55543 --bind 127.0.0.1 --directory "$presentation_dir"
```

While that server is running, open `http://127.0.0.1:55543/#discussion`.
Choose another free port if necessary. Viewer deep links use `#diagram-<id>`;
the source links above work without the temporary server.
