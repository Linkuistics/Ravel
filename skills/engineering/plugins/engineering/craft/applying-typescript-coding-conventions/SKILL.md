---
name: applying-typescript-coding-conventions
description: The default coding style for TypeScript code. It covers TypeScript 7, Biome, a strict tsconfig, no `any`, Result types, careful async code and vitest. The repository's own configuration wins. Use when writing or refactoring TypeScript code.
harnesses: [any]
---

# TypeScript Coding Style Guidelines

This skill gives an agent the default coding style for TypeScript code. Apply it when
you write or refactor TypeScript code.

**The repository's own configuration wins.** `biome.json`, `.eslintrc*`, `.prettierrc*`, `tsconfig.json`, the `packageManager` field and lockfile, and the lint flags CI actually runs are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Version
- **TypeScript:** 7, the latest stable release <!-- source: https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/, checked 2026-12-06 -->
- TypeScript 7 ships no compiler API. When a tool needs that API, such as typescript-eslint, keep TypeScript 6.0 installed beside it
- **Node.js:** 26, the newest LTS line, unless `engines` names another <!-- source: https://nodejs.org/en/download, checked 2026-12-06 -->

## Formatting & Linting
- **Tool:** Biome, one tool that formats and lints. Fall back to Prettier and ESLint in a repository that already uses them
- **Modules:** ESM only. Write no CommonJS in new code
- **TS config baseline:** `strict: true`, `noUncheckedIndexedAccess: true`, `exactOptionalPropertyTypes: true`, `verbatimModuleSyntax: true`
- **Module setting:** `module: "nodenext"` for code that Node runs, and `module: "preserve"` for code that a bundler or Bun runs
- **Global types:** List the global type packages in `types`, such as `["node"]`. Since TypeScript 6.0, `types` is empty by default
- **Imports:** Prefer named imports. Avoid default exports for non-component modules

## Type System
- Do not use `any`. Use `unknown`, and narrow it at boundaries
- Prefer `interface` for public object shapes, `type` for unions and computed types
- Use `readonly` and `as const` wherever data does not change
- Validate external data with a schema library (zod, valibot) at the boundary, not via type assertions
- When Node runs the `.ts` files directly, set `erasableSyntaxOnly: true`. Then write no syntax that needs a transform: no `enum`, no `namespace` with runtime code, no parameter properties. Node runs TypeScript by removing its types alone

## Error Handling
- Throw only at system boundaries (entrypoints, network, parsing)
- Use discriminated unions or a `Result` type for domain failures: `{ ok: true, value } | { ok: false, error }`
- Define error subclasses. Never throw plain strings or objects
- Preserve causes: `throw new MyError("...", { cause: e })`
- Avoid `try/catch` as control flow. Let errors rise to a single handler in each layer

## Async Code
- Always `await` Promises. Lint for floating promises with Biome's `noFloatingPromises`, or with typescript-eslint's `no-floating-promises` in a repository that uses ESLint
- Use `AbortController` for cancellation. Pass the signal through every async API
- Use `Promise.all` for parallel work. Use `Promise.allSettled` when the work tolerates individual failures
- Avoid `Promise.race` for timeouts. Use `AbortSignal.timeout(ms)`, and combine it with the caller's signal through `AbortSignal.any`

## Runtime
- By default, write code that runs on Node, Bun and Deno. Flag any runtime-specific API explicitly
- Target the minimum runtime version the project commits to in `engines` and `tsconfig.target`

## Dependencies
- Use the package manager that the project already configures. For new projects, default to **pnpm**, or to **bun** when speed is a priority
- Lockfile must be committed
- Avoid `@types/*` packages when the library ships its own types

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- **vitest** for new projects. Jest is acceptable in existing repositories
- Co-locate tests as `*.test.ts` next to source
- Prefer dependency injection over module-resolution mocking
