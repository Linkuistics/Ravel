# opencode-adapter-k225

## Goal

Give the launcher a distinct decision request so an adapter can interpret
its answer without changing explicit runs. Apply the shared account and
tool warnings to Claude Code and Codex.

## Context

Use the decisions in harness-contract-k221 and harness-contract-k232.
The parent brief owns the complete OpenCode contract.

## Done when

- The host derives the adapter and headless arguments from the entry
  and checked decision fields. Explicit runs stay raw even with the
  same arguments. Keep the budget, deadline and cleanup rules.
- Exercise both existing adapters through inspection, preview and
  launch. Check ask arguments, a denied write, a permitted read and
  project trust with stand-ins. Check account and tool warnings without
  skills, including empty variables and absence of secret values.
- Run the launcher checks without an account.

## Decisions (running log)

The worker sent identical requests for decisions and explicit runs.
OpenCode needs to decode only the former. Land that distinction and
the warnings on both existing adapters first. Separate siblings cover
the vendor command and stream, the server plugin and the trial driver.
They share the harness brief and each has an independent public test.

The host uses a distinct decision call with only the entry, model,
effort, directories, owner arguments, question and timeout. It gets
the adapter from settings. Only the reporting side checks credential
names, so the change gives the script no new environment access.

## Verification

The launcher passed `mise exec -- task check`. All 511 tests run
without Rhai also passed by name in the default suite of 915 passing
tests. The profiles skipped 30 and 49 tests respectively. SHA-256
matched before and after for all regular files under `launcher/`
outside `target/`, including sources, fixtures, scripts and manifests.

The CLI tests caught missing warning fields before implementation.
An explicit run and a decision used identical arguments and the same
program. Only the decision carried the account warning. The substitutes
checked the profile, question and outcome. They cannot establish actual
vendor permissions, project trust or billing. No real account ran.
