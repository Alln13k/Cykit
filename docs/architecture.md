# Architecture et validation de Cykit

## Socle

Tauri 2 utilise la WebView du système. React et TypeScript gèrent la présentation et la navigation. Rust gère le démarrage et accueillera les fonctions qui accèdent à l’OS. Les ressources d’interface sont embarquées et la navigation utilise le fragment d’URL pour éviter les requêtes vers un serveur.

À la V0.1, les permissions natives couvrent la lecture de la version et les contrôles de la fenêtre principale. La politique de sécurité du contenu limite les ressources à l’interface locale, avec les accès IPC requis par Tauri. Le serveur de développement écoute uniquement sur l’adresse de bouclage. L’application n’embarque ni télémétrie, ni processus externes, ni pages web distantes.


## Stockage local

La V0.2 conserve les préférences dans `cykit.sqlite3`, dans le répertoire de données locales déclaré par le système pour Cykit. Rust ouvre les connexions SQLite hors du thread d’interface, applique les migrations en transaction et valide les entrées avant l’écriture. À la première ouverture après le changement d’identité, la base précédente est copiée si la nouvelle n’existe pas; la source est conservée. Les commandes de réglages sont limitées à la vue locale principale. Le tableau de bord ouvre uniquement trois URL fixes dans le navigateur système, après un clic explicite.

## Plateformes

| Cible | Prérequis et validation |
| --- | --- |
| Windows 11 x64 | MSVC, SDK Windows et WebView2. Cible des essais graphiques locaux. |
| Windows 10 x64 | WebView2 et MSVC. Les futurs terminaux ConPTY demanderont une validation dédiée de la fermeture des processus. Aucun test natif sur cette cible pour la V0.1. |
| Arch Linux x64 | En environnement graphique, WebKitGTK et le paquet de développement indiqué dans les prérequis Tauri. La configuration des dépendances est propre à Arch. Aucun test natif sur cette cible pour la V0.1. |
| Kali Rolling x64 | Environnement graphique et dépendances de développement de la famille Debian, dont `libwebkit2gtk-4.1-dev`. Vérifier les versions dans les dépôts Kali. Aucun test natif sur cette cible pour la V0.1. |

La CI couvre les vérifications de compilation et de code sur Windows Server et Ubuntu. Une compilation Ubuntu vérifie l’intégration Linux de Tauri sans valider le comportement graphique sous Arch ou Kali.

Références officielles. [Prérequis Tauri](https://v2.tauri.app/start/prerequisites/) · [Moteurs web de Tauri](https://v2.tauri.app/reference/webview-versions/) · [Paquets Kali WebKitGTK](https://pkg.kali.org/pkg/webkit2gtk) · [Fermeture ConPTY](https://learn.microsoft.com/windows/console/closepseudoconsole)

## Évolution par versions

- V0.2. Tableau de bord et préférences, avec stockage local et migrations depuis Rust.
- V0.3. Création immédiate d’espaces CTF, reprise de session, chronomètre et notifications internes.
- V0.4. Terminaux locaux interactifs, gestion des processus par plateforme et limites sur les files de sortie.
- V0.5. Carnet de notes et historique des sessions.
- V0.6. Catalogue d’outils pédagogiques et défensifs. L’installation dépend de la plateforme et d’une confirmation explicite.
- V0.7. Intégrations officielles, avec une étude de l’API Root-Me. La vue web embarquée est conditionnée à la stabilité et à l’isolation sur les cibles prises en charge. La création d’une vue enfant est actuellement une API Tauri instable.
- V0.8. Assistant facultatif de conseil, avec sélection explicite du contexte envoyé et stockage des clés dans le coffre du système. L’assistant n’a aucun accès en écriture au terminal.
- V0.9. Consolidation, scénarios de reprise et mesures de ressources. La V1 demande l’accord du mainteneur.

Références officielles. [API des vues web Tauri](https://v2.tauri.app/reference/javascript/api/namespacewebview/) · [Permissions Tauri](https://v2.tauri.app/security/capabilities/) · [API Root-Me](https://api.www.root-me.org/)

## Toolbox et exécution depuis 0.10.0

Le catalogue `resources/tools.json` est chargé et validé par `toolbox.rs`. `environments.rs` résout les cibles réelles et les préférences, `execution.rs` borne les commandes de diagnostic, `package_adapters.rs` construit les plans approuvés, `jobs.rs` suit les PTY et persiste l’historique, `wsl.rs` encapsule les actions WSL. Les terminaux réutilisent `terminals.rs`. Les permissions IPC restent limitées à la fenêtre principale. Voir [le fonctionnement, les tests et les limites](toolkit.md).
