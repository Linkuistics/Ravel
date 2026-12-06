# coding-style-typescript: intended semantics

This record states what the skill `coding-style-typescript` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any session that writes or refactors TypeScript code. A review compares
each cleanup of the skill with this record. A change that would make the
record false is substantive, and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93` and its integration `engineering-changes-k158`. That
text comes from the original, the snapshot that the section "Sources" names.
The cleanup of `coding-styles-k89` converted the text by the writing rules, and
then it made the edits that the section "Edits of the cleanup" lists. Those
edits change no rule.

The owner then approved one change for this skill, a new description. The
section "Changes that the owner approved" states it.

The integration `engineering-changes-k158` then made the wording of the first
rule exact. The section "The change of the integration" states it.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/coding-style-typescript/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/coding-style-typescript/` in Grove commit
  `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md` names
  that commit, and it says that the move changed no file of this skill.
- **Upstream.** The skill adapts no upstream prose. The pack's `PROVENANCE.md`
  gives the coding styles no section.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: TypeScript, Biome, Prettier, ESLint, zod or valibot,
  pnpm, bun, vitest and jest.

## Purpose and when the skill applies

The skill gives the default coding style for TypeScript code. The description
in the front matter says the same. It lists the main subjects: Biome, a strict
tsconfig, no `any`, Result types, careful async code and vitest. It says that
the repository's own configuration wins, and it says to use the skill when
writing or refactoring TypeScript code.

The original front matter also had a `paths` key, with the globs `**/*.ts` and
`**/*.tsx`. Ravel reads no such key, and no delivery passes it to a harness,
so the key had no effect. Question 9 of `review-method-k29` removes it without
a decision.

## What the skill makes the agent do

The first rule decides when every other rule applies.

- **The repository's own configuration wins.** `biome.json`, `.eslintrc*`,
  `.prettierrc*`, `tsconfig.json`, the `packageManager` field and the lockfile,
  and the lint flags that CI actually runs are the authority wherever they
  exist. Each other rule is the default on a point where the repository has not
  chosen its own. A choice on one point does not remove the defaults on the
  other points.

The default rules follow, in the order of the skill's sections.

- **Formatting and linting.** Biome formats and lints. Code uses ESM. The
  tsconfig baseline is `strict: true`, `noUncheckedIndexedAccess: true` and
  `exactOptionalPropertyTypes: true`. The agent prefers named imports.
- **The type system.** Code uses `unknown` instead of `any`, and narrows it at
  boundaries. The agent prefers `interface` for public object shapes, and
  `type` for unions and computed types. `readonly` and `as const` mark
  immutable data, aggressively. External data is validated at the boundary
  with a schema library, such as zod or valibot.
- **Error handling.** Code throws only at system boundaries: entry points,
  the network and parsing. Domain failures use discriminated unions or a
  `Result` type, `{ ok: true, value } | { ok: false, error }`. Errors are
  subclasses of an error class. A new error preserves its cause, with
  `throw new MyError("...", { cause: e })`. Errors rise to a single handler in
  each layer.
- **Async code.** Code always awaits a Promise, and a lint rule
  `no-floating-promises` enforces it. Cancellation uses `AbortController`, and
  the signal passes through every async API. `Promise.all` runs parallel
  work, and `Promise.allSettled` runs work that tolerates individual
  failures. A timeout uses a timeout combinator with explicit cleanup.
- **Runtime.** By default, code works on Node, Bun and Deno. The agent flags
  any runtime-specific API explicitly. Code targets the minimum runtime
  version that the project commits to, in `engines` and `tsconfig.target`.
- **Dependencies.** The agent uses the package manager that the project
  already configures. A new project defaults to pnpm, or to bun when speed is
  a priority. The lockfile is committed.
- **Testing.** The agent writes the test first, as a failing test for a new
  behaviour or a bug fix. A new project uses vitest. Tests sit beside the
  source as `*.test.ts`. The agent prefers dependency injection to mocks
  through module resolution.

## What the skill forbids

- No `any`.
- No CommonJS in new code.
- The agent avoids default exports for modules that are not components.
- No type assertion in place of validation of external data.
- Code never throws a plain string or object.
- The agent avoids `try/catch` as control flow.
- The agent avoids `Promise.race` for timeouts.
- The agent avoids `@types/*` packages when the library ships its own types.

## What the skill leaves the agent free to do

- A repository that already uses Prettier and ESLint keeps them.
- jest is acceptable in an existing repository.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

The skill gives no reason for a rule.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A description that says that the repository's own configuration wins.**
  The description now calls the skill the default coding style for TypeScript
  code, and it ends with that rule. The original called the rules "coding
  standards". So a model could take the listed tools as mandatory before it
  read the first rule of the body. The sitting dropped the cleanup's phrase
  "for a repository that has not chosen its own". With that phrase, a model
  could skip the whole style in a configured repository. It also says "careful
  async code" where the original said "async hygiene".

## The change of the integration

The integration `engineering-changes-k158` changed the first rule of the body
on 6 December 2026. The rule said that the other rules are "the default for a
repository that has not chosen its own". The review `engineering-changes-k157`
found that this sentence kept the reading that the sitting removed from the
description. With that reading, a model could skip the whole style in a
configured repository.

The rule now says that each other rule is the default on a point where the
repository has not chosen its own. A choice on one point does not remove the
defaults on the other points. The owner's reason in question 5 of the sitting
settles this reading, so the change adds no policy.

## Edits of the cleanup

The cleanup made these edits after the conversion. Each keeps the rule that
it touches.

- An opening paragraph says what the skill gives and when the agent applies
  it. It restates the description.
- The `paths` key is gone, as the section on the purpose says.
- "What follows is the default for a repo that has not decided" became "The
  rules below are the default for a repository that has not chosen its own".
- "Use `readonly` and `as const` aggressively for immutable data" became "Use
  `readonly` and `as const` wherever data does not change".
- "Runtime-agnostic by default (Node, Bun, Deno)" became "By default, write
  code that runs on Node, Bun and Deno".

The conversion also replaced words that the writing rules reject. "Format +
lint" became "formats and lints". "Bubble" became "rise", and "thread the
signal" became "pass the signal".

## Open points

- **The owner's rule on the latest release.** In the sitting
  `engineering-decisions-k92`, the owner set a rule for the six coding styles.
  Each style targets the latest stable release of its language and that
  language's current best practices. The first rule of each style stays: the
  repository's own configuration wins. The task `current-coding-styles-k155`
  compares this style with that rule, with an official source for each version
  claim.
- The rule names the lint rule `no-floating-promises`, which is the ESLint
  name. The skill does not say which rule enforces it under Biome, the
  default tool.

## Pinned wording

The conformance runner reads only the kind skills in `skills/`, so the
folder's manifest has no row for this skill.
