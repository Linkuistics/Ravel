# applying-typescript-coding-conventions: intended semantics

This record states what the skill `applying-typescript-coding-conventions` makes an agent do,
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

The task `current-coding-styles-k155` then applied the owner's rule on the
latest release. It brought the text up to the latest stable release of TypeScript
and the current official guidance of its tools. The section "Changes under
the owner's rule" states each change and its source.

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
- **Official sources.** The section "Changes under the owner's rule" names
  the official source of each version claim and of each changed rule.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: TypeScript, Node.js, Biome, Prettier, ESLint,
  typescript-eslint, zod or valibot, pnpm, bun, vitest and jest.

## Purpose and when the skill applies

The skill gives the default coding style for TypeScript code. The description
in the front matter says the same. It lists the main subjects: TypeScript 7,
Biome, a strict tsconfig, no `any`, Result types, careful async code and
vitest. It says that the repository's own configuration wins, and it says to
use the skill when writing or refactoring TypeScript code.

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

- **The version.** The style targets TypeScript 7, the latest stable
  release. Where a tool needs the compiler API, such as typescript-eslint,
  TypeScript 6.0 stays installed beside it. Node.js 26, the newest LTS line,
  is the default runtime, unless `engines` names another.
- **Formatting and linting.** Biome formats and lints. Code uses ESM. The
  tsconfig baseline is `strict: true`, `noUncheckedIndexedAccess: true`,
  `exactOptionalPropertyTypes: true` and `verbatimModuleSyntax: true`. Code
  that Node runs uses
  `module: "nodenext"`, and code that a bundler or Bun runs uses
  `module: "preserve"`. `types` lists the global type packages, such as
  `["node"]`. The agent prefers named imports.
- **The type system.** Code uses `unknown` instead of `any`, and narrows it at
  boundaries. The agent prefers `interface` for public object shapes, and
  `type` for unions and computed types. `readonly` and `as const` mark
  immutable data, aggressively. External data is validated at the boundary
  with a schema library, such as zod or valibot. When Node runs the `.ts`
  files directly, the tsconfig sets `erasableSyntaxOnly: true`. That code
  uses no syntax that needs a transform, such as `enum`, a `namespace` with
  runtime code or a parameter property.
- **Error handling.** Code throws only at system boundaries: entry points,
  the network and parsing. Domain failures use discriminated unions or a
  `Result` type, `{ ok: true, value } | { ok: false, error }`. Errors are
  subclasses of an error class. A new error preserves its cause, with
  `throw new MyError("...", { cause: e })`. Errors rise to a single handler in
  each layer.
- **Async code.** Code always awaits a Promise. Biome's rule
  `noFloatingPromises` enforces it, or typescript-eslint's rule
  `no-floating-promises` in a repository that uses ESLint. Cancellation uses
  `AbortController`, and the signal passes through every async API.
  `Promise.all` runs parallel work, and `Promise.allSettled` runs work that
  tolerates individual failures. A timeout uses `AbortSignal.timeout(ms)`,
  combined with the caller's signal through `AbortSignal.any`.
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
- When Node runs the `.ts` files directly, no `enum`, no `namespace` with
  runtime code and no parameter property.
- The agent avoids `@types/*` packages when the library ships its own types.

## What the skill leaves the agent free to do

- A repository that already uses Prettier and ESLint keeps them.
- jest is acceptable in an existing repository.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- TypeScript 7 ships no compiler API, so a tool that needs it keeps
  TypeScript 6.0.
- Since TypeScript 6.0, `types` is empty by default.
- Node runs TypeScript by removing its types alone, so code that Node runs
  directly uses no syntax that needs a transform.
- The skill gives no reason for the other rules.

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

## Changes under the owner's rule

The task `current-coding-styles-k155` made these changes on 6 December 2026.
The owner's rule in the sitting `engineering-decisions-k92` asks for the
latest version and the best practices of each language. A helper read each
official source on that day, and each quotation below comes from that read.

- **The version.** A new section names TypeScript 7, the latest stable
  release. Microsoft's announcement, at
  <https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/>,
  says: "Today we are proud to announce the availability of TypeScript 7".
  It also says: "While TypeScript 7.0 is here, it does not ship with an API."
  typescript-eslint, at
  <https://typescript-eslint.io/users/dependency-versions/>, supports
  TypeScript `>=4.8.4 <6.1.0`. So the item keeps TypeScript 6.0 beside 7 for
  such a tool. The original named no version.
- **Node.js.** The section names Node.js 26, the newest LTS line, as the
  default runtime. The page <https://nodejs.org/en/download> lists 26, 24 and
  22 as LTS lines. The original named no version. The rule on `engines` and
  `tsconfig.target` still decides where the project commits to a version.
- **The tsconfig baseline.** `verbatimModuleSyntax` joined it. `tsc --init`,
  from TypeScript 5.9, writes `verbatimModuleSyntax` among its recommended
  options. `strict: true` stays explicit, although
  TypeScript 6.0 made it the default, because `tsc --init` still writes it.
- **The module setting.** A new item chooses `nodenext` or `preserve`. The
  TSConfig reference, at <https://www.typescriptlang.org/tsconfig/>, says:
  "You very likely want `"nodenext"` for modern Node.js projects and
  `preserve` or `esnext` for code that will be bundled."
- **Global types.** A new item lists the global type packages in `types`. The
  announcement of TypeScript 6.0, at
  <https://devblogs.microsoft.com/typescript/announcing-typescript-6-0/>,
  says: "In TypeScript 6.0, the default `types` value will be `[]`".
- **Syntax that needs a transform.** A new item applies when Node runs the
  `.ts` files directly. It sets `erasableSyntaxOnly`, and it forbids `enum`,
  a `namespace` with runtime code and parameter properties. Node's
  TypeScript page, at <https://nodejs.org/api/typescript.html>, says that
  type stripping is stable from v24.12.0. It lists these features among
  those that "require transformation". The notes of TypeScript 5.8 say of
  `erasableSyntaxOnly`: "Typically, you will want to combine this flag with
  the `--verbatimModuleSyntax`".
- **Why the item has a condition.** The first text put `erasableSyntaxOnly`
  in the baseline and forbade the syntax everywhere. It argued that code
  runs on Node, Bun and Deno only without that syntax. The review
  `current-coding-styles-k159` showed that the argument does not hold.
  Node's page also documents full TypeScript support through a loader, and
  compiled JavaScript runs on each runtime. So the source supports the rule
  only where Node strips the types itself. `current-coding-styles-k160` made
  the item conditional. A ban for every build would be a new policy, and
  only the owner can choose it.
- **Floating promises.** The item names Biome's rule `noFloatingPromises`
  and typescript-eslint's rule `no-floating-promises`. The cleanup's record
  noted that the original named only the ESLint rule. Biome's page, at
  <https://biomejs.dev/linter/rules/no-floating-promises/>, says: "This rule
  is part of the nursery group." So the rule is experimental. Biome's
  announcement of version 2 says that it finds floating promises "in about
  75% of the cases that would be detected by using `typescript-eslint`".
- **Timeouts.** "A timeout combinator with explicit cleanup" became
  `AbortSignal.timeout(ms)`, combined through `AbortSignal.any`. MDN, at
  <https://developer.mozilla.org/en-US/docs/Web/API/AbortSignal/timeout_static>,
  describes a signal "that will automatically abort after a specified time".
  Node documents both methods, and MDN's compatibility data lists them in
  Deno and Bun. The item against `Promise.race` stays, and no official source
  states it.
- **The description** names TypeScript 7.

No official source settles three rules, and they stay. They are named imports
in preference to default exports, a `Result` type for domain failures, and
throwing only at system boundaries. The rule on `interface` and `type` matches
the handbook: "use `interface` until you need to use features from `type`."
vitest 5, pnpm 12, zod 4 and valibot 1 are current, and Jest 30 is maintained.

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

- **A version claim ages.** TypeScript 7 is the latest stable release on
  6 December 2026. A later release makes the claim false. The HTML comment
  beside the claim names its source and the day of the read.

## Pinned wording

The folder's manifest has no row for this skill. The conformance runner
reads the skill as a general skill. It fails each path in the skill's files
that does not resolve, and each directed load of a skill that the run does
not ship.
