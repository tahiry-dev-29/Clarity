# Cahier des charges — Clarity

## Produit
Application native personnelle pour Ubuntu/GNOME qui corrige ou réécrit le texte du presse-papiers avec une API compatible OpenAI, Groq par défaut. Aucun compte utilisateur ni fenêtre principale persistante.

## Parcours principal
1. L'utilisateur copie un texte depuis une application.
2. Il déclenche Clarity au raccourci global ou par l'icône de zone d'état.
3. Clarity lit le presse-papiers, affiche un indicateur de traitement, envoie le texte à l'API avec le ton sélectionné, puis remplace le presse-papiers par la réponse.
4. Une notification « Texte corrigé copié ✓ » confirme l'opération sans afficher le texte.

Les deux déclencheurs doivent être actifs dès le démarrage. Les raccourcis globaux Wayland utilisent le portail GlobalShortcuts et nécessitent le consentement système. Si le portail n'est pas disponible (certaines sessions GNOME 46), Clarity enregistre Ctrl+Alt+G dans les raccourcis personnalisés de GNOME sans remplacer les raccourcis existants. L'icône utilise StatusNotifierItem et nécessite l'extension AppIndicator GNOME dans GNOME Shell.

## Paramètres
Fenêtre AdwPreferencesWindow : endpoint (défaut `https://api.groq.com/openai/v1/chat/completions`), clé Bearer, modèles récupérés automatiquement depuis l’endpoint `/models` et ton (`Editor` par défaut). Si l’API ne publie pas son catalogue, le modèle reste saisissable manuellement. Configuration locale sous `~/.config/clarity/config.toml`. La clé ne doit jamais apparaître dans les logs ou captures.

Tons : Editor (correction sans reformulation), Professionnel, Décontracté, Chaleureux, Académique et Concis. Tous conservent la langue d'origine et répondent uniquement par le texte final.

## Sécurité et données
Configuration mono-utilisateur locale. Aucun historique des corrections et aucun aperçu du texte. Le texte copié est transmis au fournisseur configuré uniquement lors du déclenchement explicite. La clé API est conservée dans le trousseau GNOME via Secret Service et n'est pas écrite dans le fichier TOML.

## Périmètre
Cible Ubuntu/GNOME uniquement. Hors périmètre : authentification, historique, prévisualisation et Windows/macOS. Modèles alternatifs, Ollama et raccourcis dédiés par ton restent des évolutions non validées.

## Critères d'acceptation
- Le raccourci global et le menu de zone d'état déclenchent le même flux.
- Les états chargement, succès et erreur sont visibles et compréhensibles; aucun contenu du presse-papiers n'est inclus dans une notification.
- Une réponse valide remplace le presse-papiers et produit la notification de succès.
- Erreur réseau/API ou presse-papiers vide : aucune fausse confirmation, message d'erreur compréhensible, application toujours utilisable.
- Les paramètres survivent au redémarrage et la clé est masquée dans l'interface.
- Le paquet `.deb` et l'entrée autostart sont documentés et reproductibles.

## Construction du paquet Debian

Depuis la racine du dépôt, avec Rust/Cargo et les bibliothèques GTK4/libadwaita de développement installées :

```sh
cargo install cargo-deb
cargo build --release
cargo deb --no-build
```

Le paquet généré dans `target/debian/` installe le binaire, l'entrée du menu, l'icône Hicolor et le lanceur autostart global. `gnome-keyring` et `xdg-desktop-portal` sont déclarés comme dépendances. Après l'installation du paquet, ouvrir une nouvelle session GNOME pour l'autostart et activer l'extension « AppIndicator and KStatusNotifierItem Support » pour afficher l'icône tray.
