---
name: coding-style-typescript
description: TypeScript coding standards — Biome, strict tsconfig, no any, Result types, async hygiene, vitest. Use when writing or refactoring TypeScript code.
harnesses: [any]
paths:
  - "**/*.ts"
  - "**/*.tsx"
---

# TypeScript Coding Style Guidelines

**The repository's own configuration wins.** `biome.json`, `.eslintrc*`, `.prettierrc*`, `tsconfig.json`, the `packageManager` field and lockfile, and the lint flags CI actually runs are the authority wherever they exist. What follows is the default for a repository that has not decided.

## Formatting & Linting
- **Tool:** Biome, one tool that formats and lints. Fall back to Prettier and ESLint in a repository that already uses them
- **Modules:** ESM only. Write no CommonJS in new code
- **TS config baseline:** `strict: true`, `noUncheckedIndexedAccess: true`, `exactOptionalPropertyTypes: true`
- **Imports:** Prefer named imports. Avoid default exports for non-component modules

## Type System
- Do not use `any`. Use `unknown`, and narrow it at boundaries
- Prefer `interface` for public object shapes, `type` for unions and computed types
- Use `readonly` and `as const` aggressively for immutable data
- Validate external data with a schema library (zod, valibot) at the boundary, not via type assertions

## Error Handling
- Throw only at system boundaries (entrypoints, network, parsing)
- Use discriminated unions or a `Result` type for domain failures: `{ ok: true, value } | { ok: false, error }`
- Define error subclasses. Never throw plain strings or objects
- Preserve causes: `throw new MyError("...", { cause: e })`
- Avoid `try/catch` as control flow. Let errors rise to a single handler in each layer

## Async Code
- Always `await` Promises. Lint with `no-floating-promises`
- Use `AbortController` for cancellation. Pass the signal through every async API
- Use `Promise.all` for parallel work. Use `Promise.allSettled` when the work tolerates individual failures
- Avoid `Promise.race` for timeouts. Use a timeout combinator with explicit cleanup

## Runtime
- Runtime-agnostic by default (Node, Bun, Deno) — flag any runtime-specific API explicitly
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
