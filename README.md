# Clarity

[![CI](https://github.com/tahiry-dev-29/Clarity/actions/workflows/ci.yml/badge.svg)](https://github.com/tahiry-dev-29/Clarity/actions/workflows/ci.yml)

A native clipboard text editor for Ubuntu and GNOME. Copy text, press `Ctrl+Alt+G` (or use the system tray menu), and Clarity corrects it through an OpenAI-compatible API, replaces the clipboard with the result, and confirms completion without displaying the text.

Clarity is a single-user app with no persistent main window, account, or correction history. See [`docs/CDC.md`](docs/CDC.md) for the full product requirements and [`.agents/output/Clarity/archi.md`](.agents/output/Clarity/archi.md) for architecture decisions.

## Contents

- [Features](#features)
- [Technology stack](#technology-stack)
- [Requirements](#requirements)
- [Quick start](#quick-start)
- [Usage](#usage)
- [Configuration](#configuration)
- [Architecture](#architecture)
- [Security and privacy](#security-and-privacy)
- [Quality checks](#quality-checks)
- [Debian package](#debian-package)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [License](#license)

## Features

- Correct clipboard text from a global shortcut or the system tray menu.
- Six writing styles: Editor (corrections only), Professional, Casual, Warm, Academic, and Concise.
- Load models from `/models` when Preferences opens or the API URL changes. Enter a model ID manually if the API does not provide a catalog.
- Configure the global shortcut in Preferences. The default is `Ctrl+Alt+G`.
- Store the API key in GNOME Keyring (Secret Service), never in the configuration file.
- Send content-free notifications. Corrected text is never logged, included in notifications, or displayed by Clarity.
- Provide a StatusNotifierItem tray icon (requires the AppIndicator extension) and start automatically at login.
- Build a reproducible `.desktop` launcher and Debian `.deb` package.

## Technology stack

| Layer | Technology |
| --- | --- |
| Language | Stable Rust, 2024 edition |
| UI | GTK4 + libadwaita (`gtk4`, `libadwaita`) |
| Async runtime | Tokio |
| HTTP | `reqwest` (rustls) + `serde` / `serde_json` |
| Clipboard | `arboard` |
| Wayland shortcuts | `ashpd` (GlobalShortcuts portal) |
| System tray | `ksni` (StatusNotifierItem) |
| Notifications | `notify-rust` |
| Secrets | `secret-service` (GNOME Keyring) |
| Configuration | `toml` + `directories` |
| Packaging | `cargo-deb` |

## Requirements

- Ubuntu 24.04 or an equivalent GNOME distribution, using Wayland or X11.
- Stable Rust installed with [rustup](https://rustup.rs). Make sure `~/.cargo/bin` is in your `PATH`.
- GTK4 and libadwaita development libraries:

  ```sh
  sudo apt update
  sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
  ```

- At runtime: `gnome-keyring` and `xdg-desktop-portal`.
- Optional for the system tray: the GNOME “AppIndicator and KStatusNotifierItem Support” extension.
- Optional for `.deb` packaging: `cargo-deb` (`cargo install cargo-deb`).

## Quick start

### 1. Clone the repository

```sh
git clone git@github.com:tahiry-dev-29/Clarity.git
cd Clarity
```

### 2. Build

```sh
cargo build --release
```

The binary is created at `target/release/clarity`.

### 3. Run during development

```sh
# Start the tray icon and global shortcut
./scripts/dev.sh

# Open Preferences directly
./scripts/dev.sh settings

# Correct the clipboard once from the terminal
./scripts/dev.sh correct
```

#### `brs` launcher

Add the `scripts` directory to your `PATH` or create a symbolic link:

```sh
# Option A: symbolic link (~/.local/bin is commonly in PATH)
ln -sf "$HOME/Projects/rust/Clarity/scripts/brs" "$HOME/.local/bin/brs"

# Option B: add an alias to ~/.bashrc or ~/.zshrc
alias brs="$HOME/Projects/rust/Clarity/scripts/brs"
```

Reload your shell with `source ~/.bashrc`, or open a new terminal.

`brs` detects the project type in the current directory and runs the matching command:

| Project | Detected file | Command |
| --- | --- | --- |
| Rust / Clarity | `Cargo.toml` | `cargo run` |
| Flutter | `pubspec.yaml` | `flutter run` |
| Angular | `angular.json` | `ng serve` |
| Next.js | `package.json` with a `next` dependency | `npm run dev` |
| Node | `package.json` | `npm start` |

Run it from the project directory:

```sh
# Run the detected project
brs

# Same as above
brs run

# Pass extra arguments (for example, to Flutter)
brs -- -d chrome

# Clarity-specific commands
brs -- settings      # open Preferences
brs -- correct       # correct the clipboard
```

If no supported project file is found, `brs` reports an error and asks you to move to a project directory.

### 4. Configure the API

```sh
cargo run -- settings
```

Enter the API URL and key, choose a model, and save. Clarity stores the key in GNOME Keyring and the other settings in `~/.config/clarity/config.toml`.

### 5. Enable autostart (without installing the package)

```sh
mkdir -p ~/.config/autostart
cp data/clarity-autostart.desktop ~/.config/autostart/clarity.desktop
# Make sure 'clarity' is in PATH, or update the Exec= line
```

Sign out and back in, or start `clarity` manually. Enable the AppIndicator extension to show the tray icon.

## Usage

| Action | Result |
| --- | --- |
| `clarity` | Starts the tray icon and registers the global shortcut. |
| `clarity correct` | Reads, corrects, and replaces clipboard text, then sends a success or error notification. |
| `clarity settings` | Opens Preferences for the API, key, model, writing style, and shortcut. |
| `Ctrl+Alt+G` | Corrects the copied text. |

All triggers use the same flow. Clarity prefers the GlobalShortcuts portal. If the portal is unavailable (as in some GNOME 46 sessions), it registers the shortcut through GNOME custom shortcuts with `gsettings`, preserving existing shortcuts.

## Configuration

### Configuration file

Location: `~/.config/clarity/config.toml` (respects `$XDG_CONFIG_HOME`).

```toml
endpoint = "https://api.groq.com/openai/v1/chat/completions"
model = "llama-3.3-70b-versatile"
tone = "Editor"
shortcut = "<Control><Alt>g"
```

| Key | Default | Description |
| --- | --- | --- |
| `endpoint` | `https://api.groq.com/openai/v1/chat/completions` | OpenAI-compatible completion URL. Must use HTTP(S) and include a valid host. |
| `model` | *(empty)* | Model ID. Required before settings can be saved. |
| `tone` | `Editor` | One of the six writing styles below. |
| `shortcut` | `<Control><Alt>g` | GTK accelerator, using `<Control>`, `<Alt>`, `<Shift>`, and `<Super>`. |

### API key

- Enter the key in Preferences. Secret Service stores it with `application=Clarity` and `purpose=api-key` attributes.
- Clarity never writes the key to `config.toml` or logs.
- Select **Remove saved API key** to delete it from GNOME Keyring.

### Writing styles

| Name | Effect |
| --- | --- |
| Editor | Fixes spelling, grammar, and punctuation without rewriting. |
| Professional | Uses a polished professional style while preserving meaning. |
| Casual | Uses a natural, conversational style. |
| Warm | Uses a kind tone and short sentences. |
| Academic | Uses a precise academic style and avoids casual phrasing. |
| Concise | Corrects and shortens without losing key information. |

Prompts preserve the source language and return only the final text, with no preamble.

### Compatible API providers

Any endpoint that supports `/chat/completions` and, for model discovery, `/models`. Clarity derives the models URL by replacing the `chat/completions` suffix while preserving the version prefix (for example, `/v1/models`).

## Architecture

### Project structure

```
├── src/
│   ├── main.rs          # Entry point; tray, settings, and correct modes
│   ├── application.rs   # Use case: clipboard → API → clipboard
│   ├── api.rs           # OpenAI-compatible client, payload, model discovery
│   ├── config.rs        # Validation and TOML persistence
│   ├── keyring.rs       # Secret Service read, write, and delete operations
│   ├── language.rs      # System locale selection and UI translations
│   ├── tone.rs          # Writing style enum and system prompts
│   ├── shortcut.rs      # GlobalShortcuts portal and GNOME gsettings fallback
│   ├── tray.rs          # StatusNotifierItem icon and menu
│   └── ui/
│       └── preferences.rs # AdwPreferencesWindow
├── data/                # Desktop files and Hicolor icons
├── docs/CDC.md          # Product requirements
├── .github/workflows/   # CI (format, clippy, tests, build)
├── Cargo.toml           # Metadata, dependencies, cargo-deb packaging
└── LICENSE              # MIT
```

### Module boundaries

- **`config`** validates the endpoint, model, and writing style. Errors use the `ConfigError` type.
- **`tone`** has no GTK or network dependencies.
- **`api`** builds `chat/completions` requests, enforces a 90-second timeout, and validates `choices[0].message.content`.
- **`application`** coordinates the correction flow and collects errors in `CorrectionError`.
- **`shortcut`** and **`tray`** integrate with GNOME and D-Bus.
- **`ui`** handles Preferences and status messages.

### Correction flow

```
Trigger (shortcut, tray, or CLI)
        │
        ▼
Load configuration and key from keyring
        │
        ▼
Read clipboard (arboard)
        │  empty text → error, no success notification
        ▼
POST /chat/completions (style + text)
        │  network/HTTP/response error → error, no success notification
        ▼
Replace clipboard contents
        │
        ▼
“Text corrected and copied” notification (no text content)
```

## Security and privacy

- Clarity sends copied text to the configured provider only when you explicitly trigger a correction.
- Clarity keeps no history, preview, or notification content containing the text.
- The API key is sent only to the configured endpoint in the `Authorization: Bearer` header.
- GNOME Keyring protects the secret at rest. `config.toml` contains preferences only.
- Review your provider's data-retention policy. Clarity cannot control it.

## Quality checks

| Command | Purpose |
| --- | --- |
| `cargo fmt --check` | Check formatting (also run in CI). |
| `cargo clippy --all-targets -- -D warnings` | Run strict lint checks (also run in CI). |
| `cargo test` | Run unit tests for configuration, API, and writing styles. |
| `cargo build` | Verify the project compiles (also run in CI). |

GitHub Actions runs all four commands on `ubuntu-24.04` for every push and pull request. Tests cover the absence of secrets in TOML, `/models` URL derivation, invalid HTTP responses, and unique style prompts.

## Debian package

Build the optimized release binary without installing it:

```sh
./scripts/build-release.sh
```

The binary is written to `target/release/clarity`.

To create a Debian package:

```sh
cargo install cargo-deb
cargo build --release
cargo deb --no-build
```

The package is created at `target/debian/clarity_*.deb` and installs:

| Source file | Destination |
| --- | --- |
| `target/release/clarity` | `/usr/bin/clarity` |
| `data/io.github.clarity.Clarity.desktop` | `/usr/share/applications/` |
| `data/clarity-autostart.desktop` | `/etc/xdg/autostart/clarity.desktop` |
| `data/icons/hicolor/scalable/apps/clarity.svg` | `/usr/share/icons/hicolor/scalable/apps/` |
| `data/icons/hicolor/scalable/apps/clarity-symbolic.svg` | `/usr/share/icons/hicolor/scalable/apps/` |
| `data/icons/hicolor/256x256/apps/clarity.png` | `/usr/share/icons/hicolor/256x256/apps/` |

Declared dependencies: `gnome-keyring`, `xdg-desktop-portal`, and automatically detected GTK libraries.

```sh
sudo apt install ./target/debian/clarity_*.deb
```

To rebuild and reinstall the repository version on this computer:

```sh
./scripts/install-release.sh
```

The script builds the release binary, creates the Debian package, and reinstalls it with `apt` via `sudo`. It preserves your preferences and GNOME Keyring key. `scripts/reinstall.sh` remains available as an alias for this workflow.

Sign in to a new GNOME session to activate autostart. Enable the AppIndicator extension to show the system tray icon.

## Troubleshooting

### `cargo: command not found`

`~/.cargo/bin` is not in your `PATH`. Add `. "$HOME/.cargo/env"` to your shell configuration or run `source ~/.cargo/env`.

### GTK or libadwaita build errors

Install the development libraries:

```sh
sudo apt install pkg-config libgtk-4-dev libadwaita-1-dev
```

### The tray icon does not appear

Install and enable the “AppIndicator and KStatusNotifierItem Support” extension, then restart GNOME Shell. Without the extension, `ksni` cannot show the icon; error notifications remain available.

### The global shortcut does not work

- On Wayland, approve the GlobalShortcuts portal request.
- If the portal is unavailable, Clarity uses `gsettings` and sends a notification. Check **Settings → Keyboard → Custom Shortcuts** for the “Clarity” entry.
- Change the shortcut in Preferences, then restart Clarity.

### “Could not correct the text. Check your settings and try again.”

The model may be empty, the endpoint invalid, the key missing from GNOME Keyring, the clipboard empty, or the API request may have failed. Open `clarity settings`, check the URL, model, and key, then try again. Notifications do not expose technical details.

### The API key cannot be found

Make sure `gnome-keyring` is running and unlocked. In a minimal session, start the service or open Preferences and enter the key again.

## Contributing

1. Read [`AGENT.md`](AGENT.md), [`docs/CDC.md`](docs/CDC.md), and [`.agents/rules/stack.md`](.agents/rules/stack.md).
2. Create a working branch.
3. Keep the module boundaries described above: the use-case core must not depend on GTK or D-Bus.
4. Before pushing, run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build`.
5. Never log clipboard contents, API keys, or API responses.

## License

MIT. See [`LICENSE`](LICENSE).
