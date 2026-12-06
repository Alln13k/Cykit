# Progression Cykit

## Version 0.9.0 — Thèmes et réglages Worket

Les huit palettes Worket et leurs modes clair/sombre/système sont intégrés, avec galerie, éditeur personnalisé, réduction de transparence et contrôles natifs Windows/macOS. L’apparence s’enregistre automatiquement. Les réglages Cykit sont conservés et complétés par la rétention des sauvegardes et le contrôle de vérification des mises à jour au démarrage.

La migration SQLite 8 préserve les données existantes et l’ancienne couleur personnalisée. Les sauvegardes utilisent des instantanés SQLite cohérents. La restauration prépare une copie validée, sauvegarde l’état courant puis s’applique au redémarrage.

Validation : 23 tests Rust, 7 tests TypeScript, formatage et Clippy. Le parcours WebView2 `--appearance` passe sur un identifiant de validation distinct, avec vérification publique de version, tous les préréglages, modes, éditeur, contrôles et sauvegarde. La restauration de la base est vérifiée par un test SQLite; aucun état réel utilisateur n’a été restauré pour ces essais.

## Version 0.8.1 — Accès public

Le dépôt est public et le système de mise à jour fonctionne sans jeton. L’interface de configuration et les commandes de gestion du jeton sont retirées. L’entrée du coffre réservée à l’ancien updater est supprimée sans lecture; la clé Root-Me reste indépendante.

Validation : 20 tests Rust et 4 tests TypeScript, Clippy, interface et installateur Windows signés. Les tests de démarrage vérifient que le champ de jeton a disparu.

## Version 0.8.0 — Mises à jour

Vérification GitHub au démarrage et depuis À propos, installation confirmée avec signature liée à la version et accès facultatif aux releases privées via le coffre Windows. Windows x64 est la seule cible de publication actuelle.

Validation : 20 tests Rust et 4 tests TypeScript réussis, Clippy et formatage réussis, compilation NSIS, smoke test WebView2 avec panneau de mises à jour. La signature de l’installateur 0.8.0 a été vérifiée indépendamment; un fichier modifié est refusé. L’installation automatique d’une future version sur une version précédente reste à valider lors de la prochaine release.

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

La prochaine phase portera sur WSL2 et Kali Linux après validation de l’utilisateur. La phase 1 a été publiée sur la branche `main` du dépôt Cykit. Aucun installateur ni release n’a été publié pendant cette phase.
