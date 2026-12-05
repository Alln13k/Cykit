# Migration de l’interface

La V0.5 compile le carnet et l’historique depuis `rust-ui/src/lib.rs` vers WebAssembly. Rust crée les éléments HTML, reçoit les événements, gère les états de lecture et d’enregistrement et appelle le stockage natif. Le CSS Worket adapté reste partagé avec les autres écrans. Les notes sont du texte brut ; leur contenu n’est jamais interprété comme du HTML.

`rust-ui/bridge.js` assure uniquement le transport IPC Tauri. `src/Notebook.tsx` monte et libère les vues Rust pendant la transition. Les fichiers générés par wasm-bindgen sont exclus de Git et recréés lors du build.

Prérequis de compilation supplémentaires : `rustup target add wasm32-unknown-unknown` et `cargo install wasm-bindgen-cli --version 0.2.106 --locked`. `npm run build` compile aussi l’interface Rust. La politique de sécurité permet WebAssembly et le chargement des seules ressources locales.

Inventaire restant après V0.5 : `main.tsx` (navigation et cadre), `Dashboard.tsx`, `PreferencesPage.tsx`, `Sessions.tsx` et `WindowControls.tsx` restent en React/TypeScript. `TerminalWorkspace.tsx` gère encore xterm et sa disposition. `copy.ts`, `navigation.ts` et `preferences.ts` portent encore leurs modèles et libellés. Les scripts Node de build et de tests sont de l’outillage, pas de la logique applicative. Ces modules doivent être migrés progressivement en conservant les parcours Windows. La migration complète n’est pas encore livrée.

La V0.6 ajoute le catalogue et le dialogue de confirmation d’installation en Rust/WASM. Le montage transitoire reste dans src/Notebook.tsx. Les permissions natives d’installation et la gestion du processus WinGet sont en Rust.

La V0.7 ajoute le tableau de bord (rendu, statistiques et actions) et le panneau Root-Me en Rust/WASM. src/Dashboard.tsx ne contient plus que le montage transitoire. Les glyphes partagés de Lucide conservent leur licence dans public/licenses/Lucide.txt.
