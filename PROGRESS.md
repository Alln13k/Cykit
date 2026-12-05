# Progression Cykit

## Phase 1 — Identité et renommage

Terminée : nom et métadonnées Cykit, textes d’interface et documentation renommés; logo vectoriel, icône PNG et icône Windows remplacés. Les sessions, notes et préférences sont copiées vers le nouvel emplacement SQLite au premier démarrage, en conservant la base source. La clé Root-Me migre vers la nouvelle entrée du coffre Windows lors de sa première lecture.

## Vérifications

- `npm test` : 4 tests réussis.
- Tests Rust : 18 réussis, 2 ignorés; test isolé de migration du coffre Windows réussi.
- Clippy et `cargo fmt --check` : réussis.
- `npm run build` : interface TypeScript, Rust/WASM et Vite compilés.
- `npm run tauri build -- --no-bundle` : exécutable Windows `cykit.exe` compilé.
- Smoke test WebView2 : démarrage, navigation, recherche, réglages, aperçu de couleur et contrôles de fenêtre réussis.
- `npm ci` : aucune vulnérabilité signalée.

La clé Root-Me réelle de l’utilisateur n’a pas été lue ni modifiée. Windows 10, Kali et les environnements Linux ne sont pas validés par cette phase.

## Suite

La prochaine phase portera sur WSL2 et Kali Linux après validation de l’utilisateur. Aucun installateur ni release n’a été publié pendant la phase 1. Le dossier de travail actuel ne contient pas les métadonnées Git nécessaires à un push ou à une publication.
