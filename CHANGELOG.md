# Journal des versions

## 0.10.0 — Toolbox, WSL / Kali et installations

- Catalogue centralisé de 75 outils, filtres, favoris, fiches, sources et lancement dans le bon environnement.
- Détection native Windows/Linux/WSL, versions à la demande et distinction entre inconnu et absent.
- Plans confirmés WinGet, APT/DPKG, pipx, Cargo, Git + pipx, Chocolatey et Scoop pour les paquets référencés.
- Processus PTY, logs réels, durée, codes de retour, vérification finale, historique et reprise après interruption.
- Configuration officielle WSL2/Kali, diagnostics, distributions, mises à jour, accès fichiers et suppression avec nom obligatoire.
- Terminaux WSL et dossiers dans les sessions CTF; copie/collage, variables, préférences d’exécution et migration SQLite 8 vers 9.
- Validation Windows et Kali WSL2 existant; voir [la portée et les limites](docs/toolkit.md). Les installations privilégiées depuis une machine vierge ne font pas partie des essais locaux.

## 0.9.0

- Reprise des huit palettes Worket et de leurs variantes claire et sombre, avec mode système.
- Galerie de thèmes et Mon thème : couleurs, teinte, verre, arrondis et taille du texte; aperçu et sauvegarde automatiques.
- Réduction de la transparence et choix de contrôles macOS ou de barre de titre Windows.
- Couleurs et taille des terminaux actualisées sans recréer les processus.
- Sauvegardes quotidiennes et manuelles de la base SQLite, rétention réglable et restauration confirmée au redémarrage avec sauvegarde préalable.
- Option de vérification des mises à jour au démarrage.
- Migration SQLite 8 avec conservation des données et de l’ancienne couleur personnalisée.
- Licence et référence Worket incluses dans les ressources et la documentation.

## 0.8.1

- Correction de l’adresse manquante dans la configuration du plugin updater; installation manuelle nécessaire depuis 0.8.0.

- Mises à jour publiques sans jeton GitHub ni configuration.
- Retrait du champ de jeton et des commandes d’enregistrement de l’accès GitHub.
- Suppression de l’ancienne entrée du coffre des mises à jour, sans toucher au coffre Root-Me.
- Manifeste et installateur téléchargés depuis les releases publiques; signatures liées à la version toujours vérifiées.

## 0.8.0

- Identité Cykit et nouvelle icône de drapeau noir en 3D.
- Mises à jour GitHub : détection au démarrage, vérification manuelle et installation confirmée depuis À propos.
- Paquets signés avec vérification cryptographique liée à la version et téléchargements limités aux assets de Alln13k/Cykit.
- Jeton facultatif conservé dans le coffre Windows pour les releases privées.
- Migration de la base locale et du secret Root-Me de l’installation précédente.
- Release Windows x64 avec installateur NSIS, signature, manifeste de mise à jour et SHA-256.

### Validation

- 20 tests Rust et 4 tests TypeScript réussis; tests du coffre interactif ignorés dans la suite standard.
- Build de l’interface et installateur Windows; smoke test WebView2 sur la version 0.8.0.
- Erreurs GitHub et limite de taille des métadonnées couvertes par serveur HTTP local.

### Limites

- Première installation manuelle nécessaire pour disposer du système de mise à jour.
- Dépôt privé : accès GitHub autorisé nécessaire pour télécharger la release.
- Installateur sans certificat Authenticode. Aucun paquet Linux publié dans cette release.
- Pas d’intégration WSL2 dans cette version.

## 0.7.0

- Intégration Root-Me facultative : clé conservée dans le coffre Windows, aperçu de challenge demandé explicitement, puis création confirmée d’une nouvelle session.
- Refus des redirections, plafonnement des réponses et validation des données ; les descriptions restent du texte sans HTML actif.
- Tableau de bord migré vers Rust/WASM avec statistiques locales et temps total.
- Toolbox et Capture the Flag, abrégé CTF en fenêtre étroite ; quatre logos officiels embarqués avec sources et licences.

### Validation

- Quinze tests Rust standard, test séparé du coffre Windows, quatre tests TypeScript, Clippy natif/WASM.
- Tests HTTP locaux de format, limites, authentification refusée et redirection ; import persistant sans modification des sessions existantes.
- Parcours Windows de la configuration Root-Me sans clé, de navigation, de recherche, de largeur réduite et des logos officiels.

### Limites

- Aucun accès Root-Me authentifié réel testé faute de clé utilisateur ; les tests HTTP utilisent un serveur local.
- Coffre système disponible sous Windows ; sous Linux, l’intégration affiche une indisponibilité explicite et ne stocke aucune clé en clair.
- Vue web intégrée reportée : API enfant Tauri instable et isolation non validée. Aucune fenêtre de navigateur séparée en remplacement.
- Interface Rust encore partielle. Windows 10, Arch et Kali non validés graphiquement. Installateur non signé.

## 0.6.0

- Choix PowerShell ou CMD par terminal sous Windows, conservé dans la disposition.
- Catalogue rendu en Rust/WASM : recherche, catégories, favoris locaux, exemples et liens officiels pour quatre outils pédagogiques.
- Parcours d’installation Wireshark via WinGet : plan et conditions, confirmation explicite, installateur interactif, code de sortie et vérification de présence.

### Validation

- Onze tests Rust et quatre tests TypeScript ; Clippy natif et WASM.
- Parcours Windows de création et restauration PowerShell/CMD, recherche, favoris et annulation du plan d’installation.
- Tests d’échec et de dépassement du délai d’un processus ; aucun paquet tiers installé pendant ces essais.

### Limites

- L’installateur de Wireshark et son élévation Windows ne sont pas validés par une installation réelle. Les délais et limites sont détaillés dans docs/tool-installation.md.
- Installation automatique proposée uniquement pour Wireshark sous Windows avec WinGet. Autres outils : liens officiels. Logos du catalogue encore à intégrer.
- Migration de l’interface Rust partielle. Windows 10, Arch et Kali non validés graphiquement. Installateur Cykit non signé.

## 0.5.0

- Carnet local par session, enregistrement explicite et reprise après redémarrage.
- Historique des sessions avec temps enregistré, état et sélection de session.
- Premier composant d’interface migré en Rust/WASM : carnet et historique. HTML et CSS assurent le rendu ; JavaScript conserve un pont IPC et le montage transitoire depuis React.

### Validation

- Huit tests Rust, dont sauvegarde, réouverture et validation des notes ; quatre tests TypeScript et Clippy natif/WASM.
- Carnet Rust réellement utilisé dans Cykit sous Windows 11, fermeture complète et reprise du texte enregistré.

### Limites

- Enregistrer les notes avant de changer de session ou fermer Cykit. Pas de synchronisation distante.
- Migration de l’interface encore partielle. Windows 10, Arch et Kali non validés graphiquement. Installateur non signé.

## 0.4.0

- Terminaux interactifs indépendants dans chaque espace CTF, avec déplacement, redimensionnement, affichage côte à côte ou superposé.
- Restauration de la disposition des terminaux à la réouverture d’une session. De nouveaux shells sont créés au redémarrage.
- Confirmation avant la fermeture d’un terminal ou de Cykit lorsque des terminaux sont ouverts.
- Harmonisation des espaces CTF, des réglages et de la page À propos avec l’interface sombre de Cykit.

### Validation

- Sept tests Rust, dont deux terminaux indépendants, redimensionnement et arrêt d’un processus enfant sous Windows, ainsi que quatre tests TypeScript.
- Parcours Windows 11 de deux terminaux, saisie interactive, isolation, disposition, confirmation, réouverture et arrêt brutal de l’application.
- Compilation et audit des dépendances. Les paquets non maintenus signalés par RustSec sont documentés dans la V0.3.

### Limites

- Huit terminaux au maximum peuvent être ouverts simultanément dans l’application.
- La disposition est conservée. L’historique des shells et les processus terminés ne sont pas restaurés.
- Windows 10, Arch et Kali ne sont pas validés graphiquement. Les processus Linux détachés de leur groupe de terminal peuvent nécessiter une fermeture manuelle.
- L’installateur Windows n’est pas signé.

## 0.3.0

- Création immédiate d’espaces CTF, édition des informations principales et reprise des sessions enregistrées localement.
- Chronomètre persistant avec durée cible, pause, reprise et alertes silencieuses. Le temps continue à s’écouler lorsque l’application est fermée.
- Tableau de bord alimenté par les sessions et bouton GitHub dans À propos.

### Validation

- Quatre tests de navigation et de couleurs et six tests Rust, dont migration SQLite et persistance du chronomètre.
- Sous Windows 11, installation NSIS x64, ouverture de l’application installée, changement de session et redémarrage après une alerte.
- Les minutes hebdomadaires comptent les sessions créées pendant la semaine courante. Une session couvrant plusieurs semaines est entièrement attribuée à sa semaine de création.
- Le navigateur intégré, les terminaux et le carnet restent prévus dans les versions suivantes. Les alertes s’affichent lorsque l’application fonctionne.
- L’installateur Windows n’est pas signé. Windows 10, Arch et Kali n’ont pas été testés graphiquement.

## 0.2.0

- Tableau de bord avec objectif hebdomadaire, état des sessions et accès à Root-Me, Hack The Box et TryHackMe.
- Réglages en français et en anglais, quatre couleurs prédéfinies et champ HEX avec aperçu immédiat.
- Préférences SQLite locales et validation côté Rust. Les options de navigateur et de notifications sont stockées en vue de leurs versions respectives.

### Validation

- Compilation optimisée et parcours dans WebView2 sous Windows 11. Les tests couvrent la lecture des réglages, l’aperçu de couleur et le retour à l’accent enregistré, ainsi que l’enregistrement de la langue et de la couleur puis leur restauration au redémarrage.
- Deux tests Rust vérifient la persistance SQLite et le rejet des valeurs invalides. Quatre tests TypeScript vérifient la navigation, la validation HEX et le contraste.
- Les statistiques s’initialisent sans session. Le suivi des activités, le navigateur intégré et les notifications ne font pas partie de cette version.

## 0.1.0

- Socle desktop Tauri 2 et Rust, interface React et TypeScript en français.
- Habillage Graphite de Worket, avec son interface en deux panneaux, ses commandes de fenêtre intégrées et sa typographie Bricolage Grotesque.
- Navigation entre l’accueil, les espaces CTF et la page À propos. La version affichée provient de Tauri.
- Permissions natives réduites, ressources locales et vérifications de compilation configurées sur Windows Server et Ubuntu.

### Validation

- Sur Windows 11 x64, deux tests de navigation automatisés et un parcours dans la WebView2 native ont vérifié l’ouverture, les trois écrans, la recherche locale de pages, le plein écran, la fermeture et la lecture de la version de l’application.
- Compilation TypeScript/Vite, formatage Rust, Clippy et exécution de la cible de tests Rust vérifiés. La V0.1 ne contient pas encore de cas de test unitaires Rust.
- L’application V0.1 fournit la navigation. La création de sessions, le stockage utilisateur et l’installation via un paquet restent à valider dans les versions concernées.
- Les audits npm et RustSec ne signalent aucune vulnérabilité connue. RustSec signale `chrono` comme non maintenu dans le verrou Cargo. Il ne figure pas dans l’arbre de dépendances actif de la V0.1.
- Aucun test de l’interface sous Windows 10, Arch Linux ou Kali Linux.
