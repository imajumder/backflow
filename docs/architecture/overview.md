# Architecture Overview

Desktop Canvas is layered. Each layer only depends on the layers below it.

```text
PRESENTATION      React (overlay, canvas, editor, inspector, settings)
CORE DOMAIN       Workspaces, sessions, cards, collections, commands, events
CAPABILITY        Integrations, workflows, AI, scripts, extensions (later phases)
NATIVE SERVICES   Rust: windows, shortcuts, storage, process metadata, security
LOCAL DATA        SQLite, migrations, FTS5, event history, preferences
```

## Hard boundaries

1. React owns presentation and interaction only.
2. Rust owns privileged operations (filesystem, processes, credentials, scripts, windows, scheduling).
3. No raw database access from the frontend; Rust exposes domain commands.
4. No generic privileged IPC (`execute`, `read_any_file`, arbitrary HTTP). Only narrow typed capabilities.
5. Cards use a host API and cannot access OS APIs or each other's private state.
6. Workflow authoring (React Flow) and execution (Rust) are separate.
7. AI proposals pass through the same validators and permissions as human actions.
8. Script execution is a separate capability with explicit approval (Phase 25).
9. Secrets live in Windows Credential Manager / DPAPI; SQLite stores references only.
10. Extensions are untrusted and use constrained host APIs.

## Module ownership (Rust, `apps/desktop/src-tauri/src`)

| Module       | Owns                                                     |
| ------------ | -------------------------------------------------------- |
| `commands/`  | Typed IPC command handlers (thin wrappers)               |
| `domain/`    | Pure domain types and services, no Tauri/OS dependencies |
| `storage/`   | SQLite, migrations and repositories (Phase 7)            |
| `windowing/` | Native window lifecycle and positioning (Phase 3)        |

## Contracts

`packages/contracts` mirrors the Rust IPC DTOs for the frontend.
Rust is the source of truth; keep both sides in sync.
