# Toolbox et environnements — Cykit 0.10.0

## Fonctionnement

La Toolbox utilise un catalogue embarqué de 75 outils dans `src-tauri/resources/tools.json`. Chaque fiche possède sa catégorie, ses sources, ses systèmes compatibles, ses méthodes de paquet et un exemple copiable. Les filtres combinent recherche, catégorie, système, environnement effectivement présent, favoris et présence détectée. La version est recherchée à l’ouverture de la fiche pour limiter le coût du scan.

Le catalogue ne constitue pas une preuve d’installation. Windows recherche les exécutables dans le PATH et certains dossiers d’installation connus. Les alias Windows de téléchargement Python ne sont pas assimilés à Python installé. Linux recherche les exécutables dans le PATH, `~/.local/bin` et `~/.cargo/bin`. DPKG fournit la version du paquet quand elle est disponible. Les versions inconnues restent indiquées comme telles. Une application déplacée ou un nom d’exécutable différent peut ne pas être détecté.

Les outils graphiques nécessitent une session graphique Linux / WSLg; Cykit vérifie DISPLAY/Wayland avant leur lancement. Le bouton Lancer ouvre un vrai terminal dans l’environnement choisi, avec l’aide de l’outil CLI ou l’application graphique. CyberChef conserve un accès à son site officiel; aucune installation locale n’est revendiquée.

## Installations

Le backend construit les commandes à partir d’identifiants approuvés. L’interface ne fournit jamais un exécutable ou des arguments libres à l’installateur. Chaque opération exige une confirmation montrant la cible, la commande, les dépendances connues et les permissions.

| Adaptateur | Portée actuelle |
| --- | --- |
| WinGet | Paquets Windows référencés dans le catalogue, vérifiés avec `winget show` avant exécution. |
| APT / DPKG | Paquets du catalogue présents dans les index de la distribution. APT résout les dépendances et vérifie les signatures des dépôts; DPKG fournit les versions et le diagnostic de cohérence. |
| pipx / pip | Sherlock, Volatility 3, Frida, Pwntools, Dirsearch. pip vérifie la disponibilité PyPI; pipx installe dans un environnement isolé. Aucune écriture directe dans le Python système. |
| Cargo | RustScan, Feroxbuster; registre vérifié et compilation avec `--locked`. |
| Git + pipx | RsaCtfTool et Sherlock depuis leurs dépôts officiels HTTPS. Git est utilisé par pipx; compilation Python isolée. |
| Chocolatey / Scoop | Nmap, Wireshark, Git, Python, si le gestionnaire et le paquet existent dans les sources configurées. |

Le choix automatique utilise WinGet sous Windows et APT sous Linux. Les autres adaptateurs se sélectionnent dans les préférences d’exécution. Un gestionnaire incompatible, absent, ou sans paquet référencé produit une erreur explicite. Tous les outils ne sont pas disponibles sur toutes les distributions. L’installation des gestionnaires de paquets eux-mêmes reste à réaliser dans leur environnement.

La section Installations suit un processus PTY réel : sortie, erreurs, activité, temps écoulé, code de retour et vérification de présence finale. Un succès nécessite un code nul ET la présence de l’exécutable; une désinstallation exige son absence. Un échec de détection est signalé, même si le gestionnaire annonce un succès. Les logs gardent les 64 derniers Kio environ. Les saisies sont masquées, l’écho Linux est désactivé et les réponses sont expurgées avant écriture dans SQLite. Les demandes UAC restent dans Windows.

Une seule opération peut s’exécuter à la fois. Cykit bloque la fermeture pendant l’opération; après un crash, il marque les opérations précédentes comme interrompues. Il ne prétend pas effectuer de rollback. Annuler est possible avant confirmation; l’arrêt forcé pendant DPKG, une conversion WSL ou un installateur natif n’est pas proposé. Une limite d’une heure termine le lanceur; les services d’installation peuvent néanmoins continuer indépendamment. Vérifier leur état avant une nouvelle tentative. Les sources configurées dans les gestionnaires restent sous la responsabilité du compte système; aucun certificat ou contrôle de signature n’est désactivé.

## WSL et Kali

La page WSL / Linux affiche les distributions, leur version WSL1/2, leur état et la distribution par défaut. Le diagnostic utilise `wsl --status`, `--version`, les informations processeur et les fonctionnalités Windows. Un diagnostic de fonctionnalité inaccessible sans élévation reste affiché comme erreur; il n’est pas transformé en résultat positif. La version installée du noyau est affichée; l’action Mettre à jour WSL vérifie les mises à jour auprès du fournisseur.

Pour partir de zéro :

1. Consulter les prérequis, puis Configurer WSL2. Windows demande l’élévation UAC pour `wsl --install --no-distribution`.
2. Redémarrer Windows si demandé et actualiser le diagnostic. La virtualisation désactivée dans le BIOS/UEFI doit être activée manuellement.
3. Installer Kali Linux. Cykit vérifie le catalogue WSL en ligne, active WSL2 pour les nouvelles distributions et utilise l’installation officielle sans lancement automatique.
4. Sélectionner Kali et ouvrir Initialiser / Terminal pour configurer le premier compte. Les mots de passe restent saisis dans le terminal Linux.
5. Vérifier le fonctionnement et les ressources; actualiser les index APT puis mettre à niveau les paquets si souhaité.

L’enregistrement d’une distribution n’est pas assimilé à la réussite de son initialisation. La gestion propose démarrage, arrêt, redémarrage, conversion WSL1 vers WSL2, distribution par défaut, fichiers Linux, informations système, ressources et mises à jour APT. La suppression exige de recopier le nom exact côté interface ET backend. Arrêt, redémarrage, conversion et suppression sont bloqués tant que Cykit possède des terminaux ouverts. Les distributions Ubuntu/Debian déjà présentes sont reconnues sans ajout spécifique; l’assistant de téléchargement cible actuellement Kali.

## Terminaux et stockage

Les terminaux réutilisent portable-pty, ConPTY et xterm.js. La sélection de distribution et de dossier est disponible dans les espaces CTF et dans le gestionnaire. Copier/Coller, redimensionnement, entrées/sorties et plusieurs terminaux fonctionnent avec le processus réel. L’historique des commandes est celui du shell choisi; Cykit ne reconstitue pas les processus à partir d’un historique.

Les préférences enregistrent la cible par défaut, le shell Windows, le dossier, le gestionnaire préféré, la densité et jusqu’à 32 variables de terminal validées. Ces variables sont conservées en clair dans SQLite et ses sauvegardes : utiliser des valeurs non secrètes. Elles ne s’appliquent pas aux processus d’installation. WSL reçoit les variables via WSLENV. Les dispositions CTF enregistrent le dossier et la distribution, mais restaurent de nouveaux shells à la réouverture.

La migration transactionnelle SQLite 8 → 9 préserve sessions, notes, chronomètres, favoris, préférences et dispositions existantes, puis permet les shells WSL et ajoute le dossier de travail. Les clés Root-Me restent dans le coffre Windows. Les sauvegardes de schéma 8 restent restaurables et sont migrées au prochain démarrage. Les nouvelles tables d’historique et de préférences d’exécution sont incluses dans les instantanés SQLite.

Fermer un terminal arrête son processus suivi et ses descendants Windows. Des services Linux ou des processus explicitement détachés dans WSL peuvent survivre à la fermeture du lanceur; Cykit ne termine pas toute la distribution implicitement.

## Validation et limites

Les tests couvrent les migrations, les erreurs et délais de commandes, le catalogue, les entrées rejetées, la persistance et les PTY. Le parcours WebView2 utilise un identifiant d’application de validation distinct. L’option `--toolkit --wsl` vérifie une distribution Kali existante sans installer ni supprimer de paquet : détection Python, plan APT, conversion de chemins, shell Linux dans `/tmp`, et refus d’une suppression mal confirmée.

Les installations privilégiées WSL/Kali depuis une machine vierge, le redémarrage Windows, et les installations/désinstallations des 75 paquets n’ont pas été exécutés pour cette validation. Les adaptateurs fournissent des commandes opérationnelles et des erreurs réelles; les variantes de distribution, les politiques système, les accès réseau et les dépôts peuvent empêcher une installation. Les nouvelles pages sont actuellement en français. L’installation parallèle, les catégories personnalisées, la configuration de répertoires d’installation propres à chaque gestionnaire et un installateur Ubuntu/Debian restent hors de cette version. Le réglage existant des mises à jour concerne Cykit, pas une mise à niveau automatique de tous les outils.

Références : [commandes officielles WSL](https://learn.microsoft.com/windows/wsl/basic-commands), [Kali sous WSL](https://www.kali.org/docs/wsl/wsl-preparations/), [variables partagées WSLENV](https://learn.microsoft.com/windows/wsl/filesystems#share-environment-variables-between-windows-and-wsl-with-wslenv), [HTTPX ProjectDiscovery dans Kali](https://www.kali.org/tools/httpx-toolkit/).
