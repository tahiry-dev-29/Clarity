# Decisions

| Date | Decision |
|---|---|
2026-12-11 | Initial bootstrap established Rust scaffold, CDC, architecture, stack rules, CI baseline, GTK/libadwaita system packages, and Secret Service API-key adapter; GNOME runtime proof remains pending.
2026-12-11 | User selected GNOME Secret Service for API-key storage; never persist the API key in TOML or logs.
2026-12-11 | API/config uses validated TOML settings without secrets, GNOME Secret Service for the key, reqwest OpenAI-compatible Chat Completions, and arboard clipboard orchestration; mock HTTP and Rust checks pass.
2026-12-11 | Added GTK4/libadwaita settings UI with masked key input and Secret Service actions, plus visible correction progress/result and safe success notification; build and unit/mock API checks pass, while GNOME runtime proof is pending.
2026-12-11 | Implemented GlobalShortcuts portal and StatusNotifierItem tray actions; installed release binary and desktop/autostart entries under the user profile. Host GNOME 46 lacks the GlobalShortcuts portal interface and AppIndicator extension, so runtime trigger registration remains unverified.
2026-12-11 | Use the supplied logo.png as the installed hicolor launcher icon and tray icon. Keep settings in a separate GTK application ID from the background resident process so launching Clarity reliably opens preferences.
