# Clarity

[![CI](https://github.com/tahiry-dev-29/Clarity/actions/workflows/ci.yml/badge.svg)](https://github.com/tahiry-dev-29/Clarity/actions/workflows/ci.yml)

Assistant natif de correction du presse-papiers pour Ubuntu/GNOME. Copiez un texte, appuyez sur `Ctrl+Alt+G` (ou utilisez l'icône de zone d'état) : Clarity le corrige via une API compatible OpenAI, remplace le presse-papiers par le résultat et confirme sans jamais afficher le texte.

Clarity est une application mono-utilisateur, sans fenêtre principale persistante, sans compte et sans historique. Le cahier des charges complet est dans [`docs/CDC.md`](docs/CDC.md), les décisions d'architecture dans [`.agents/output/Clarity/archi.md`](.agents/output/Clarity/archi.md).

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Stack technique](#stack-technique)
- [Prérequis](#prérequis)
- [Démarrage rapide](#démarrage-rapide)
- [Utilisation](#utilisation)
- [Configuration](#configuration)
- [Architecture](#architecture)
- [Sécurité et vie privée](#sécurité-et-vie-privée)
- [Tests et qualité](#tests-et-qualité)
- [Packaging Debian](#packaging-debian)
- [Dépannage](#dépannage)
- [Contribuer](#contribuer)
- [Licence](#licence)

## Fonctionnalités

- Correction du texte du presse-papiers depuis un raccourci global ou le menu de la zone d'état.
- Six tons de réécriture : Editor (correction seule), Professionnel, Décontracté, Chaleureux, Académique, Concis.
- Détection automatique de la liste des modèles exposée par l'endpoint (bouton de rafraîchissement dans les préférences).
- Raccourci configurable depuis l'interface, par défaut `Ctrl+Alt+G`.
- Clé API conservée dans le trousseau GNOME (Secret Service), jamais dans le fichier de configuration.
- Notifications sans contenu : aucun extrait du texte corrigé n'est journalisé, notifié ou affiché.
- Icône de zone d'état via StatusNotifierItem (extension AppIndicator requise) et lancement automatique à la session.
- Lanceur `.desktop` et paquet `.deb` reproductibles.

## Stack technique

| Couche | Technologie |
| --- | --- |
| Langage | Rust stable, édition 2024 |
| Interface | GTK4 + libadwaita (`gtk4`, `libadwaita`) |
| Runtime async | Tokio |
| HTTP | `reqwest` (rustls) + `serde` / `serde_json` |
| Presse-papiers | `arboard` |
| Raccourcis Wayland | `ashpd` (portail GlobalShortcuts) |
| Zone d'état | `ksni` (StatusNotifierItem) |
| Notifications | `notify-rust` |
| Secrets | `secret-service` (GNOME Keyring) |
| Configuration | `toml` + `directories` |
| Packaging | `cargo-deb` |

## Prérequis

- Ubuntu 24.04 (ou distribution GNOME équivalente) avec une session Wayland ou X11.
- Rust stable (installé via [rustup](https://rustup.rs) ; `~/.cargo/bin` doit être dans le `PATH`).
- Bibliothèques de développement GTK4 et libadwaita :

  ```sh
  sudo apt update
  sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
  ```

- À l'exécution : `gnome-keyring` et `xdg-desktop-portal`.
- Optionnel pour la zone d'état : l'extension GNOME « AppIndicator and KStatusNotifierItem Support ».
- Optionnel pour le paquet `.deb` : `cargo-deb` (`cargo install cargo-deb`).

## Démarrage rapide

### 1. Cloner le dépôt

```sh
git clone git@github.com:tahiry-dev-29/Clarity.git
cd Clarity
```

### 2. Compiler

```sh
cargo build --release
```

Le binaire est produit dans `target/release/clarity`.

### 3. Lancer en développement

```sh
# Mode tray + raccourci global (usage normal)
cargo run

# Ouvrir directement les préférences
cargo run -- settings

# Corriger une fois le presse-papiers depuis le terminal
cargo run -- correct
```

### 4. Configurer l'API

```sh
cargo run -- settings
```

Renseignez l'URL de l'API, la clé, choisissez un modèle puis enregistrez. La clé part dans le trousseau GNOME, le reste dans `~/.config/clarity/config.toml`.

### 5. Installer l'autostart (sans paquet)

```sh
mkdir -p ~/.config/autostart
cp data/clarity-autostart.desktop ~/.config/autostart/clarity.desktop
# vérifiez que 'clarity' est dans le PATH, ou ajustez la ligne Exec=
```

Déconnectez-vous puis reconnectez-vous, ou lancez `clarity` manuellement. Activez l'extension AppIndicator pour faire apparaître l'icône.

## Utilisation

| Action | Résultat |
| --- | --- |
| `clarity` | Démarre la zone d'état et enregistre le raccourci global. |
| `clarity correct` | Lit, corrige puis remplace le presse-papiers, avec notification de succès ou d'échec. |
| `clarity settings` | Ouvre la fenêtre de préférences (API, clé, modèle, ton, raccourci). |
| `Ctrl+Alt+G` | Déclenche la correction du texte copié. |

Le flux est identique quel que soit le déclencheur : portail GlobalShortcuts en priorité ; si le portail est indisponible (certaines sessions GNOME 46), Clarity enregistre le raccourci dans les raccourcis personnalisés GNOME via `gsettings` sans écraser les raccourcis existants.

## Configuration

### Fichier de configuration

Emplacement : `~/.config/clarity/config.toml` (respecte `$XDG_CONFIG_HOME`).

```toml
endpoint = "https://api.groq.com/openai/v1/chat/completions"
model = "llama-3.3-70b-versatile"
tone = "Editor"
shortcut = "<Control><Alt>g"
```

| Clé | Défaut | Description |
| --- | --- | --- |
| `endpoint` | `https://api.groq.com/openai/v1/chat/completions` | URL de complétion, compatible OpenAI. Doit être HTTP(S) avec un hôte valide. |
| `model` | *(vide)* | Identifiant du modèle. Obligatoire : l'enregistrement échoue tant qu'il est vide. |
| `tone` | `Editor` | Un des six tons ci-dessous. |
| `shortcut` | `<Control><Alt>g` | Accélérateur GTK (`<Control>`, `<Alt>`, `<Shift>`, `<Super>`). |

### Clé API

- Saisie dans les préférences, stockée via Secret Service sous l'attribut `application=Clarity`, `purpose=api-key`.
- Jamais écrite dans `config.toml`, jamais journalisée.
- « Supprimer la clé » efface l'entrée du trousseau.

### Tons

| Nom affiché | Effet |
| --- | --- |
| Editor | Corrige orthographe, grammaire, conjugaison et ponctuation sans reformuler. |
| Professionnel | Registre professionnel et soigné, sens conservé. |
| Décontracté | Registre oral et naturel entre collègues. |
| Chaleureux | Ton bienveillant, phrases courtes. |
| Académique | Registre académique et précis, sans tournures familières. |
| Concis | Corrige et raccourcit sans perdre l'information essentielle. |

Tous les prompts conservent la langue source, n'ajoutent aucun préambule et répondent uniquement avec le texte final.

### Fournisseurs compatibles

Tout endpoint qui expose `/chat/completions` et, pour la découverte des modèles, `/models`. L'URL des modèles est dérivée de l'endpoint en remplaçant le suffixe `chat/completions` (ou en conservant le préfixe de version, ex. `/v1/models`).

## Architecture

### Structure

```
├── src/
│   ├── main.rs          # Point d'entrée, modes tray / settings / correct
│   ├── application.rs   # Cas d'usage : presse-papiers → API → presse-papiers
│   ├── api.rs           # Client OpenAI-compatible, payload, découverte des modèles
│   ├── config.rs        # Validation et persistance TOML
│   ├── keyring.rs       # Lecture/écriture/suppression du secret (Secret Service)
│   ├── tone.rs          # Enum des tons et prompts système
│   ├── shortcut.rs      # Portail GlobalShortcuts + fallback gsettings GNOME
│   ├── tray.rs          # Icône StatusNotifierItem et menu
│   └── ui/
│       └── preferences.rs # Fenêtre AdwPreferencesWindow
├── data/                # Fichiers .desktop et icône Hicolor
├── docs/CDC.md          # Cahier des charges produit
├── .github/workflows/   # CI (fmt, clippy, test, build)
├── Cargo.toml           # Métadonnées, dépendances, packaging cargo-deb
└── LICENSE              # MIT
```

### Modules et frontières

- **`config`** valide l'endpoint, le modèle et le ton ; les erreurs sont typées (`ConfigError`).
- **`tone`** ne dépend ni de GTK ni du réseau.
- **`api`** construit la requête `chat/completions`, impose un timeout de 90 s et valide la réponse (`choices[0].message.content`).
- **`application`** orchestre le cas d'usage complet et agrège les erreurs (`CorrectionError`).
- **`shortcut`** et **`tray`** sont des adaptateurs d'intégration GNOME/DBus.
- **`ui`** se limite aux préférences et aux retours d'état.

### Flux de correction

```
Déclencheur (raccourci, tray ou CLI)
        │
        ▼
Chargement config + clé du trousseau
        │
        ▼
Lecture du presse-papiers (arboard)
        │  texte vide → erreur, aucune confirmation
        ▼
Requête POST /chat/completions (ton + texte)
        │  erreur réseau/HTTP/réponse → erreur, aucune confirmation
        ▼
Remplacement du presse-papiers
        │
        ▼
Notification « Texte corrigé et copié » (sans contenu)
```

## Sécurité et vie privée

- Le texte copié n'est envoyé au fournisseur configuré qu'au déclenchement explicite d'une correction.
- Aucun historique, aucune prévisualisation, aucun aperçu dans les notifications.
- La clé API ne transite que vers l'endpoint configuré, en en-tête `Authorization: Bearer`.
- Le trousseau GNOME protège le secret au repos ; `config.toml` ne contient que des préférences.
- En cas de doute sur un fournisseur, vérifiez sa politique de conservation des données : Clarity ne peut pas la contrôler.

## Tests et qualité

| Commande | Rôle |
| --- | --- |
| `cargo fmt --check` | Vérifie le formatage (CI). |
| `cargo clippy --all-targets -- -D warnings` | Lint strict (CI). |
| `cargo test` | Tests unitaires (config, API, tons). |
| `cargo build` | Compilation de vérification (CI). |

La CI GitHub Actions (`.github/workflows/ci.yml`) exécute ces quatre commandes sur `ubuntu-24.04` à chaque push et pull request. Les tests couvrent notamment l'absence de champ secret dans le TOML, la dérivation des URLs `/models`, les réponses HTTP invalides et l'unicité des prompts de ton.

## Packaging Debian

```sh
cargo install cargo-deb
cargo build --release
cargo deb --no-build
```

Le paquet est généré dans `target/debian/clarity_*.deb` et installe :

| Fichier source | Destination |
| --- | --- |
| `target/release/clarity` | `/usr/bin/clarity` |
| `data/io.github.clarity.Clarity.desktop` | `/usr/share/applications/` |
| `data/clarity-autostart.desktop` | `/etc/xdg/autostart/clarity.desktop` |
| `data/icons/hicolor/256x256/apps/clarity.png` | `/usr/share/icons/hicolor/256x256/apps/` |

Dépendances déclarées : `gnome-keyring`, `xdg-desktop-portal`, plus les bibliothèques GTK détectées automatiquement.

```sh
sudo apt install ./target/debian/clarity_*.deb
```

Après installation, ouvrez une nouvelle session GNOME pour l'autostart et activez l'extension AppIndicator pour l'icône de zone d'état.

## Dépannage

### `cargo: command not found`

`~/.cargo/bin` n'est pas dans le `PATH`. Ajoutez `. "$HOME/.cargo/env"` à votre shell, ou lancez `source ~/.cargo/env`.

### Erreur de compilation GTK / libadwaita

Installez les en-têtes de développement :

```sh
sudo apt install pkg-config libgtk-4-dev libadwaita-1-dev
```

### L'icône tray n'apparaît pas

Installez et activez l'extension « AppIndicator and KStatusNotifierItem Support », puis redémarrez GNOME Shell. Sans l'extension, `ksni` ne peut pas afficher l'icône ; les notifications d'erreur restent visibles.

### Le raccourci global ne fonctionne pas

- Sur Wayland, le portail GlobalShortcuts demande un consentement ; acceptez-le.
- Si le portail est absent, Clarity bascule sur `gsettings` et affiche une notification. Vérifiez `Paramètres → Clavier → Raccourcis personnalisés` pour l'entrée « Clarity ».
- Modifiez le raccourci dans les préférences puis relancez l'application.

### « Correction impossible. Vérifiez les paramètres. »

Cause possible : modèle vide, endpoint invalide, clé absente du trousseau, presse-papiers vide, ou erreur HTTP/réseau. Ouvrez `clarity settings`, vérifiez l'URL, le modèle et la clé, puis réessayez. Les détails ne sont volontairement pas exposés dans la notification.

### La clé n'est pas trouvée

Vérifiez que `gnome-keyring` tourne et que le trousseau est déverrouillé. En session minimale, démarrez le service ou ouvrez les préférences pour ressaisir la clé.

## Contribuer

1. Lisez [`AGENT.md`](AGENT.md), [`docs/CDC.md`](docs/CDC.md) et [`.agents/rules/stack.md`](.agents/rules/stack.md).
2. Créez une branche de travail.
3. Gardez les frontières décrites ci-dessus : le cœur du cas d'usage ne dépend pas de GTK/DBus.
4. Avant de pousser : `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build`.
5. N'ajoutez jamais de journalisation du presse-papiers, de la clé ou de la réponse API.

## Licence

MIT — voir [`LICENSE`](LICENSE).
