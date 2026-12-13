# Configuration and Environment Variables

## Rules

- `.env` files are local only and gitignored. `.env.example` documents non-secret keys.
- Never put secrets (API keys, tokens) in env files, config files or logs.
  Provider credentials belong in Windows Credential Manager / DPAPI (Phase 18+).
- Frontend code must not read arbitrary environment variables at runtime;
  configuration flows through typed Rust commands.

## Known variables

| Variable         | Used by     | Purpose                             |
| ---------------- | ----------- | ----------------------------------- |
| `TAURI_DEV_HOST` | Vite config | Optional host for mobile/remote dev |

## Logging

Structured logging with levels will be introduced with the Rust services.
Never log secrets, tokens or sensitive file contents.
