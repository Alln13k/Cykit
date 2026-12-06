# Cykit — workflow d’ingénierie

Ce document fixe les habitudes utilisées pour faire évoluer Cykit sans fragiliser
les fonctionnalités existantes.

## Comprendre avant de modifier

- La cartographie locale Graphify est générée dans `graphify-out/` (ignoré par Git).
- Pour une analyse structurelle : `graphify extract . --code-only --no-cluster --no-viz`.
- Les changements doivent rester dans le module concerné ; les interfaces entre
  UI, logique métier et commandes Tauri sont à préserver.
- Une modification qui touche les données locales doit prévoir une migration
  rétrocompatible et un test de conservation.

## Règles UI/UX

- Utiliser les composants et tokens déjà présents avant d’ajouter un nouveau style.
- Garder une hiérarchie visuelle claire, des espacements constants et des blocs
  qui restent lisibles sur les petites fenêtres.
- Chaque contrôle interactif possède un libellé accessible (`label`, nom explicite
  ou équivalent) et un état de focus visible.
- L’Assistant est identifié comme une IA ; les réponses en streaming restent
  lisibles et les actions sensibles demandent une confirmation explicite.
- Les icônes proviennent de la même famille visuelle ; elles ne remplacent pas
  les libellés nécessaires à la compréhension.
- Vérifier clavier, contraste, responsive desktop et absence de chevauchement
  avant de considérer une interface terminée.

## Portes de qualité

Avant un commit fonctionnel :

1. `npm test`
2. `npm run typecheck`
3. `cargo test --manifest-path src-tauri/Cargo.toml`
4. `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
5. Si l’interface ou Tauri est touché : build de validation et smoke test adapté.

Pour une release : vérifier la version, les notes, l’installateur, la signature,
`latest.json`, les sommes SHA-256 et la correspondance avec le tag GitHub.
