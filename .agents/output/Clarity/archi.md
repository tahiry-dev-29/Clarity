# Architecture — Clarity

Source produit : [CDC](../../../docs/CDC.md).

## Structure et frontières
- `config`: préférences, validation et persistance locale; secrets isolés derrière un stockage sécurisé.
- `tone`: enum et prompts système, sans dépendance GTK.
- `api`: client OpenAI-compatible, construit le payload, valide la réponse et retourne des erreurs typées.
- `clipboard`: lecture/écriture limitée au flux explicitement déclenché.
- `application`: orchestration du cas d'usage, états chargement/succès/erreur.
- `shortcut` et `tray`: adaptateurs d'intégration GNOME/DBus.
- `ui`: fenêtre de préférences et indicateur de progression libadwaita.

Le cœur du cas d'usage dépend d'interfaces pour API, presse-papiers, notifications et configuration; les intégrations GTK/DBus restent en périphérie. Pas de stockage d'historique.

## Séquence
Déclencheur → lecture presse-papiers → validation non vide → progression → API configurée avec prompt du ton → remplacement du presse-papiers → notification sans contenu. Toute erreur arrête le flux avant une confirmation de succès.

## Décisions à confirmer
- Stockage de la clé : Secret Service/libsecret recommandé; le CDC initial propose TOML, mais ne précise pas le chiffrement.
- `arboard` sous Wayland et intégration `ksni` à valider sur GNOME cible.
- Lancement autostart et permissions du portail GlobalShortcuts à valider en environnement GNOME réel.
