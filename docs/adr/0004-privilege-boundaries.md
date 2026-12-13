# ADR-0004: Privilege boundaries and IPC

- Status: Accepted
- Date: 2026-12-14

## Context

Cards, extensions, workflows and AI are untrusted callers that must not receive broad OS access.

## Decision

All privileged operations are mediated by Rust services exposed through narrow, typed,
validated Tauri commands. No generic shell/filesystem/network/credential IPC. Each command
documents its request/response DTOs, error mapping and required capability.

## Consequences

- More commands, each deliberately scoped, instead of one powerful escape hatch.
- Permission checks are enforced in Rust, not only hidden in the UI.
- Cards and extensions use a host API; they never touch Tauri internals directly.
