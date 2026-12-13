# Contributing

## Workflow

- Development follows the phased roadmap in `llmgoal.md` (one phase at a time).
- Do not start a later phase before the current phase's exit gate passes.
- Keep commits scoped and descriptive, e.g. `feat(canvas): card selection`.

## Before opening a pull request

Run from the repository root:

```powershell
pnpm lint
pnpm format:check
pnpm typecheck
pnpm test
pnpm rust:fmt
pnpm rust:clippy
pnpm rust:test
```

## Rules

- TypeScript strict mode; avoid `any`.
- No secrets, tokens, personal data or machine-specific absolute paths in the repository.
- Privileged OS operations belong in Rust services behind typed, validated Tauri commands.
- Do not add dependencies without a clear need.
- Update docs or an ADR when you change architecture.
