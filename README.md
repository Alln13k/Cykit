# Cykit

L’[assistant Groq intégré](docs/assistant.md) est disponible dans les sources :
conversations locales, réponses progressives, accès contrôlé à la Toolbox et aux
environnements, notes CTF partagées au choix et actions soumises à confirmation.
Configurer sa clé personnelle dans Réglages → Assistant · Groq.

La version 0.10.0 ajoute une [Toolbox de 75 outils, le gestionnaire WSL / Kali et le suivi des installations](docs/toolkit.md), avec détection par environnement, terminaux Linux réels et historique SQLite. Les méthodes disponibles sont vérifiées avant confirmation.

Depuis la version 0.9.0, les réglages proposent les [thèmes et options d’apparence de Worket](docs/worket-themes.md) : huit palettes, clair/sombre/système, thème personnalisé, transparence, arrondis, texte et contrôles de fenêtre. Les sauvegardes locales de la base se gèrent dans Réglages.

Les installateurs sont disponibles dans les [releases GitHub](https://github.com/Alln13k/Cykit/releases). Cykit vérifie les mises à jour au démarrage et propose un bouton dans À propos. À partir de la version 0.8.1, les mises à jour publiques ne demandent aucun jeton GitHub ni configuration. Voir [le fonctionnement et la publication des mises à jour](docs/updates.md).

Cykit est une application desktop open source pour organiser ses sessions CTF et apprendre la cybersécurité. Les écrans existants proposent le français et l’anglais; les nouvelles pages Toolbox/WSL/installations sont actuellement en français. Les sessions et les préférences sont stockées dans l’espace de données local de Cykit, dans une base SQLite. Au premier démarrage, Cykit copie la base de l’installation précédente vers son nouvel espace de données et conserve l’original.

## Démarrer sur Windows 11

Installe [Node.js 24](https://nodejs.org/), Rust stable avec la cible MSVC, les outils de build C++ et Microsoft Edge WebView2. Consulte les [prérequis Tauri](https://v2.tauri.app/start/prerequisites/) pour les composants Windows. La chaîne vérifiée utilise Rust 1.100.0 et Node.js 24.

```powershell
npm.cmd ci
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.106 --locked
npm.cmd run tauri dev
```

Pour compiler un exécutable autonome avec les ressources de l’interface embarquées, utilise la commande suivante. Lance ensuite `src-tauri/target/release/cykit.exe` dans le dossier du projet. WebView2 doit être disponible sur le système.

```powershell
npm.cmd run tauri build -- --no-bundle
```

## Vérifier

```powershell
npm.cmd test
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets --features tauri/custom-protocol -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
```

Après compilation, `node tests/windows-smoke.mjs` vérifie la navigation dans les ressources embarquées via une instance WebView2 de test.

Voir [l’architecture et les plateformes](docs/architecture.md) et le [journal des versions](CHANGELOG.md). Le [code est sous licence MIT](LICENSE).

L’interface reprend le design de [Worket](https://github.com/Alln13k/Worket) avec autorisation. La police Bricolage Grotesque est distribuée sous [SIL Open Font License 1.1](public/licenses/bricolage-grotesque.txt).

Une session peut être créée depuis Espaces CTF. Son chronomètre continue à fonctionner après la fermeture de Cykit, jusqu’à sa mise en pause ou la fin de la session. Les alertes s’affichent dans l’application lorsqu’elle fonctionne.

Dans un espace CTF, les terminaux sont créés à la demande. Déplace leur en-tête ou redimensionne leur fenêtre pour organiser la disposition. À la réouverture, Cykit recrée des shells vides dans la disposition enregistrée. Fermer Cykit arrête les processus des terminaux sous Windows. Utilise les commandes uniquement dans des environnements autorisés.

Sous Windows, choisis PowerShell ou CMD avant de créer un terminal. Ce choix est conservé avec sa disposition. Le catalogue propose recherche, catégories, favoris locaux, exemples pédagogiques et liens officiels. Les exemples affichés ne sont jamais exécutés automatiquement.

L’installation de Wireshark via WinGet est proposée sous Windows après présentation du plan et confirmation. Termine ou annule l’installateur interactif avant de fermer Cykit. Les autres outils renvoient à leur source officielle. Consulte les [limites de l’installation](docs/tool-installation.md).

Les logos officiels de la Toolbox sont embarqués sans modification. Leurs [sources et attributions](public/tool-logos/SOURCES.md) et licences tierces sont fournies avec les ressources.
