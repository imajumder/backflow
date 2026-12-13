# ADR-0001: Desktop framework - Tauri 2

- Status: Accepted
- Date: 2026-12-14

## Context

We need a Windows-first desktop shell with a web UI, native OS integration
(tray, global shortcuts, frameless overlay windows), a Rust backend for
privileged operations, and a small resource footprint for an always-running overlay.

## Decision

Use Tauri 2 with a React frontend and a Rust backend.

## Consequences

- Native capabilities live in Rust, matching our privilege-boundary rules.
- Windows builds depend on WebView2.
- Transparent/frameless overlay behaviour must be validated on the real Windows host.
- Electron is rejected for its larger footprint and weaker privilege separation.
