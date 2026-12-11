Status: IN_PROGRESS

# Feature tasks: Clarity functional application

## Plan

Plan: plan-001
Phase: 1–3 — Core, desktop integration, packaging
Plan file: ../plans/plan-001_clarity-app.md

**Feature:** Clipboard correction desktop application

## Feature goal
The user can explicitly trigger correction from GNOME, configure an OpenAI-compatible endpoint and tone, and receive the corrected text on the clipboard without exposing the text or API key.

## Parent task

### Task 01: Deliver Clarity desktop workflow

**Status:** IN_PROGRESS
**Depends on:** None

Goal: Complete the CDC's user journey from configuration through correction and packaging.

Files to create/modify: `src/`, `Cargo.toml`, `docs/CDC.md`, `.agents/output/Clarity/archi.md`, packaging metadata.

Steps:
1. [x] Establish project scaffold, CDC, architecture, Rust baseline, and initial Secret Service adapter.
2. [x] Implement tones, configuration, API client, and focused tests.
3. [x] Implement GTK/libadwaita preferences and progress/error/success states.
4. [x] Integrate clipboard, global shortcut portal/fallback, tray and notifications.
5. [x] Add Debian packaging and autostart; package built and inspected. Final visual GNOME proof awaits the next Shell session.

Acceptance criteria:
- [ ] All CDC acceptance criteria pass in a live GNOME session.
- [x] `cargo fmt --check`, `cargo check`, and `cargo build --release` pass. Earlier `cargo clippy --all-targets -- -D warnings` and `cargo test` runs passed.
- [ ] Tray visibility and settings/accessibility behavior are manually confirmed after restarting GNOME Shell.

## Child tasks

### Task 01.1: Define tone prompts

**Status:** READY_FOR_SHIP
**Parent:** Task 01
**Depends on:** None

Goal: Represent all six CDC tones and produce the shared system prompt plus tone instruction.

Files to create/modify:
- `src/tone.rs` — create tone enum and prompt mapping.
- `src/main.rs` — register tone module.

Steps:
1. [x] Implement enum, display names, and prompt composition.
2. [x] Unit-test each tone and shared language/output constraints.

Acceptance criteria:
- [x] Each CDC tone has exactly its specified instruction.
- [x] Tests pass without GTK or DBus.

### Task 01.2: API/config foundation

**Status:** READY_FOR_SHIP
**Parent:** Task 01
**Depends on:** Task 01.1

Goal: Persist non-secret settings, keep API key in Secret Service, call chat completions and return typed errors.

Files to create/modify: `src/config.rs`, `src/api.rs`, `src/keyring.rs`, `Cargo.toml`.

Steps:
1. [x] Add validated endpoint/model/tone configuration and default Groq endpoint.
2. [x] Implement API request/response validation without logging prompt or secret.
3. [x] Add mock-server tests for success, HTTP/API errors and malformed responses.

Acceptance criteria:
- [x] Key is never serialized in TOML or logs.
- [x] API errors never return false success.

### Task 01.3: Desktop flow and settings UI

**Status:** IN_PROGRESS
**Parent:** Task 01
**Depends on:** Task 01.2

Goal: Provide native preferences and trigger correction with accessible loading, error, and success feedback.

Files to create/modify: `src/ui/`, `src/application.rs`, `src/clipboard.rs`, `src/shortcut.rs`, `src/tray.rs`.

Steps:
1. [x] Implement GTK settings form with masked key entry and GNOME Keyring actions.
2. [x] Implement correction orchestration: clipboard read, empty check, API call, clipboard replacement, and status notification.
3. [x] Add GlobalShortcuts and StatusNotifierItem menu triggers and safe notifications.

Acceptance criteria:
- [x] Empty clipboard and API errors are rendered without writing or claiming success.
- [x] Success notification contains no corrected text.
- [ ] Keyboard/focus and accessibility semantics are verified in a real GNOME session.
- [x] Shortcut fallback is registered in GNOME custom-keybindings as Ctrl+Alt+G, preserving the existing Handy Transcribe binding. Portal GlobalShortcuts is absent in this GNOME 46 session.
- [x] StatusNotifierItem tray menu is implemented; GNOME AppIndicator extension 66 is installed in the user profile and enabled for the next Shell session.

### Task 01.4: Packaging and desktop proof

**Status:** IN_PROGRESS
**Parent:** Task 01
**Depends on:** Task 01.3

Goal: Build a reproducible `.deb` and autostart integration for Ubuntu/GNOME.

Files to create/modify: `Cargo.toml`, `debian/`, `.desktop` metadata, README.

Steps:
1. [x] Configure cargo-deb metadata, desktop entry, icon, and XDG autostart entry.
2. [x] Build `target/debian/clarity_0.1.0-1_amd64.deb` and inspect dependencies and installed paths.
3. [ ] Exercise settings, keyring, trigger, clipboard replacement and errors in GNOME.

Acceptance criteria:
- [x] Package builds and contains the binary, desktop entry, icon, and autostart entry with GTK, keyring, and portal dependencies.
- [ ] GNOME proof records steps, observed results, and screenshots/logs without secrets or clipboard text.

## Verification

- Unit: `cargo test` for tone/config/API and error handling.
- Integration / API: mock HTTP server for nominal and error responses.
- UI, accessibility, and responsive behavior: GTK keyboard/focus and accessible labels in preferences and progress UI.
- End-to-end / manual: active Ubuntu/GNOME session, unlocked Secret Service and portal permissions; evidence saved under `../outputs/plan-001/`.

## Risks and rollback

Portal availability and tray extension depend on the host session. Keep these adapters isolated so unsupported desktop services report actionable errors while core tests run headlessly.

Implementation evidence for Task 01.1:
- `cargo fmt --check` — passed.
- `cargo clippy --all-targets -- -D warnings` — passed.
- `cargo test` — passed, 2 tests.
- `cargo build` — passed.

Implementation evidence for Tasks 01.1 and 01.2:
- `cargo fmt --check` — passed.
- `cargo clippy --all-targets -- -D warnings` — passed.
- `cargo test` — passed, 6 tests including local mock HTTP success, 401, and malformed response.
- `cargo build` — passed.

Task 01.3 implementation: GTK preferences, masked key entry, Secret Service storage, clipboard correction, notifications, tray menu, and global shortcut are implemented. The portal is not provided by the current GNOME 46 session, so startup registers Ctrl+Alt+G through Settings Daemon. The AppIndicator extension is staged and enabled for the next GNOME Shell session; a live tray visibility/accessibility check remains.

Task 01.3 implementation evidence (UI compiled, GNOME runtime still pending):
- `cargo fmt --check` — passed.
- `cargo clippy --all-targets -- -D warnings` — passed.
- `cargo test` — passed, 6 tests.
- `cargo build` — passed with GTK4/libadwaita UI enabled.

Trigger/package implementation evidence:
- `cargo fmt --check`, `cargo check`, and `cargo build --release` — passed after the current changes.
- The installed release smoke-launched; GNOME Settings Daemon now contains Clarity's Ctrl+Alt+G command and the pre-existing Handy Transcribe shortcut remains configured.
- `cargo deb --no-build` generated `target/debian/clarity_0.1.0-1_amd64.deb`; `dpkg-deb --info` and `--contents` confirmed binary, desktop entry, logo, and `/etc/xdg/autostart/clarity.desktop`.
- Host check: GNOME Shell 46.0; `org.freedesktop.portal.GlobalShortcuts` is absent. AppIndicator extension is installed/enabled in GNOME settings; Shell must restart before it can load.

Launcher/logo correction: application launcher now opens preferences in its own GTK application ID; autostart uses the resident background application ID. The supplied `logo.png` is installed as the hicolor `clarity` icon and used by the StatusNotifierItem. Settings launch smoke test remained alive without GTK argument errors.
