# harness-delivery-k6

## Goal

Combine the two surveys of the harness-delivery question into
`launcher/docs/research/harness-delivery.md`. Keep the consumer sections of the shared
brief, so that each downstream leaf reads its own section.

## Context

- The shared brief is the body of `harness-delivery-k4`. The surveys are
  `launcher/docs/research/harness-delivery-a.md` and `launcher/docs/research/harness-delivery-b.md`.

## Done when

- The combined survey answers each question of the shared brief, and it flags
  each disagreement between the two surveys.
- It states, per supported harness, what a launch-scoped configuration can set
  and what it cannot.
- It states whether delivery through the prompt alone reaches Pi and Hermes,
  and with which losses.

## Notes

- Each claim about a harness keeps its source date and version. The skill
  design relies on them, and the adapters re-check them.

## Decisions (running log)

- **Survey B moves beside survey A.** The `research-b` session wrote survey B
  to the root `docs/research/`. It followed the family skill's generic path.
  This task names `launcher/docs/research/harness-delivery-b.md`, and the root
  belongs to the product. A producer repairs a bounded defect inline, so this
  session moved the file without an edit. Survey B uses absolute links only,
  so no link breaks. The finished leaf `harness-delivery-k5` keeps its old
  link, because a finished task file is a historical record.
- **The combination tests each disagreement and each shared-source
  agreement.** This session ran its own read-only checks on 2026-11-26. They
  used the pinned binaries in scratch homes, the installed code and public
  sources at the cited revisions. No check signed in or called a model.
  Survey A holds on the Gemini CLI system settings rule, the 2.1.322 event
  list and the Gemini CLI input cut. Survey B holds on the Hermes duplicate
  rule and the Hermes gateway hooks. The Codex source settles survey B's open
  question: the `AGENTS.md` budget is one aggregate, and the loader keeps the
  head of the file that crosses it. Two facts are new to both surveys. Codex
  loads no project `AGENTS.md` in a project marked untrusted. Headless Gemini
  CLI also denies `write_file`, `replace` and `run_shell_command`.
- **The meaning of "through the prompt" stays a design choice.** Survey A
  counts a system-level launch flag as prompt delivery, and survey B does not.
  The facts agree, so the combined survey states both readings and leaves the
  choice to `skill-selection`.
