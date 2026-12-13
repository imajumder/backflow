# ADR-0002: Frontend stack - React + TypeScript + Vite

- Status: Accepted
- Date: 2026-12-14

## Context

The UI must support an overlay, a spatial canvas, complex editors and a plugin-ready card system.

## Decision

React 19, TypeScript (strict), Vite 8, Tailwind CSS (Phase 2), Radix-style primitives,
Zustand for client state and TanStack Query for async state (when needed).

## Consequences

- Mature ecosystem for canvas and editor components.
- Strict typing across IPC boundaries via `packages/contracts`.
- Heavy editor features must be lazy-loaded to keep the overlay bundle small.
