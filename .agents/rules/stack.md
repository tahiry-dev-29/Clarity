# Project stack

- Application desktop Ubuntu/GNOME, mono-utilisateur, Rust stable, édition 2024.
- Interface GTK4 + libadwaita; async Tokio; API OpenAI-compatible via reqwest/serde_json; configuration serde + TOML.
- Presse-papiers arboard; raccourcis Wayland via ashpd GlobalShortcuts; zone d'état via ksni; notifications notify-rust.
- Packaging Debian avec cargo-deb; autostart via fichier `.desktop` utilisateur.
- Vérifier les versions des crates et exigences système GTK/libadwaita avant ajout. Préférer dépendances minimales et isoler intégrations système.

## Explicit hard constraints
- Ne jamais journaliser le texte copié, la réponse ou la clé API.
- Ne jamais notifier ou afficher le texte corrigé; le flux ne démarre qu'à la demande explicite.
- Ne pas persister d'historique. Protéger le secret API, et ne pas stocker en clair sans décision documentée.
- Conserver la langue source et répondre uniquement avec le résultat demandé.
- Préférer les gardes et retours anticipés; éviter la profondeur de branchement.
- Ne pas ajouter de `catch`/gestion d'erreur redondante ou silencieuse; traiter les erreurs aux frontières utiles.
- Suivre les motifs existants; noms et types explicites; commentaires seulement pour contrats, invariants et raisons non évidentes.

## Scripts et CI
Scripts Cargo prévus : `fmt`, `lint`, `test`, `build`; CI doit exécuter ces mêmes commandes. État de vérification consigné lors du bootstrap.
