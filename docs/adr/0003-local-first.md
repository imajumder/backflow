# ADR-0003: Local-first data architecture

- Status: Accepted
- Date: 2026-12-14

## Context

The product must be fully useful offline, without accounts, and user data is sensitive.

## Decision

SQLite is the local source of truth, accessed only from Rust. No mandatory cloud backend
or account system. Optional integrations and AI fail gracefully when unavailable.

## Consequences

- Offline capability is a default, not a feature flag.
- Export/backup and migrations are first-class concerns.
- Secret storage uses Windows Credential Manager / DPAPI, never SQLite.
