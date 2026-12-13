# Desktop Canvas

A local-first, programmable desktop environment for Windows: an adaptive ribbon,
a spatial canvas of stateful cards, Workspaces, Work Sessions and event-driven automation.

> Working title. Early development, pre-0.1.0.

## Stack

- Desktop shell: Tauri 2 (Rust) with WebView2
- Frontend: React + TypeScript + Vite
- Monorepo: pnpm workspaces
- Styling: Tailwind CSS (from Phase 2)
- Persistence: SQLite via SQLx (from Phase 7)

## Repository layout

```text
apps/desktop        Tauri application (React frontend + Rust backend)
packages/contracts  Typed IPC contracts shared by frontend and backend
packages/ui         Shared UI primitives
packages/shared     Small shared utilities
docs/               Architecture, ADRs, development and design docs
scripts/            Repository scripts
tests/              Cross-cutting and end-to-end tests
```
