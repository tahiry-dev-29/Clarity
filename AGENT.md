# Clarity — instructions projet

Clarity est une application Rust native pour Ubuntu/GNOME. Lance les contrôles avec `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` et `cargo build`.

Lis [le CDC](docs/CDC.md), [la stack et ses contraintes](.agents/rules/stack.md) et [l'architecture](.agents/output/Clarity/archi.md) avant tout changement qui les concerne. Le workflow THR du projet est décrit dans `.agents/AGENT.md`; utilise les compétences `thr-*` pour planification, architecture et livraison. Ne journalise jamais le contenu du presse-papiers ni les secrets. Pour GTK, spécifie les états chargement, vide, erreur, succès et désactivé avec chaque interface.

Utilise des noms et structures explicites. Évite les commentaires évidents; documente les contrats et invariants qui ne ressortent pas du code.
