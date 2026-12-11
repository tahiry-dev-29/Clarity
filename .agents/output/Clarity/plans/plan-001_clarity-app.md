# Plan 001 — Clarity desktop app

Status: IN_PROGRESS

## Goal
Deliver the personal Ubuntu/GNOME app defined in [CDC](../../../docs/CDC.md): explicitly triggered clipboard correction through an OpenAI-compatible API, with secure local settings, no persistent history, and no text preview.

## Constraints
Rust stable / edition 2024; GTK4 + libadwaita; Secret Service for API key; Wayland GlobalShortcuts portal; StatusNotifierItem tray; do not log clipboard data or secrets. Scope and acceptance are in the CDC; boundaries are in [architecture](../archi.md).

## Phases and tasks
1. Core foundation and API — [feature tasks](../tasks/01_core_and_api.md)
2. Desktop UI, clipboard, notification and triggers — same task file
3. Packaging, autostart, real GNOME validation — same task file

## Risks
GNOME portal and StatusNotifierItem support vary by desktop session; API tests need a mock server; end-to-end desktop proof requires an active GNOME session and unlocked Secret Service.

## Related tasks
- `01_core_and_api.md` — Plan: plan-001

## Exit criteria
CDC acceptance criteria pass; relevant Rust checks pass; real GNOME interactions are manually verified where the session allows; evidence is linked in task status. Implementation remains READY_FOR_SHIP until user approval and commit.
