Cykit 0.12.0 harmonise l’interface desktop et améliore le composer de l’Assistant.

- Composants partagés pour les boutons, champs, zones de texte et sélecteurs sur toutes les pages React.
- Menus déroulants personnalisés avec navigation clavier et conservation des événements de formulaire.
- Composer sombre intégré, hauteur automatique, raccourcis Entrée/Maj + Entrée et état de génération.
- Suggestions de l’Assistant présentées comme cartes interactives et confirmation de suppression thémée.
- Composants rendus par Rust/WASM raccordés aux classes de contrôle communes.
- Audit visuel des huit destinations, dialogues, thème sombre et fenêtre compacte documenté dans `docs/ui-audit.md`.

Validation : build Vite/WASM, 7 tests frontend, 36 tests Rust, Clippy, smoke WebView2 des huit pages et contrôles clavier.

Installateur Windows x64 : `Cykit_0.12.0_x64-setup.exe`.

Cykit 0.11.0 ajoute Cykit Assistant, le copilote Groq intégré à l’application.

- Configuration Groq avec clé personnelle stockée dans le coffre Windows et test de connexion.
- Conversations locales SQLite, streaming des réponses, Markdown, code copiable et historique.
- Contexte choisi pour l’environnement, les outils installés et une session CTF.
- 16 fonctions contrôlées pour consulter la Toolbox, préparer des actions et lire les données partagées.
- Confirmation obligatoire avant installation d’un outil, ouverture d’un terminal ou ajout d’une note.
- Aucun accès shell arbitraire, aucune exécution réseau automatique et limites de flux côté Rust.

Cykit 0.10.1 améliorait la Toolbox avec les logos locaux des outils et une mise en page responsive qui évite les chevauchements.

- 75 fiches affichent désormais une identité visuelle locale, sans requête réseau à l’ouverture.
- Les outils sans logo autonome reprennent explicitement la marque de leur projet parent (par exemple TShark/Wireshark ou Ncat/Nmap).
- Les cartes, titres, filtres et boutons s’adaptent aux petites fenêtres et aux textes longs.

Cykit 0.10.0 ajoutait la Toolbox, la gestion WSL / Kali Linux et le suivi des installations.

- 75 fiches : recherche, filtres, favoris, sources, exemples copiables, détection et lancement par environnement.
- Plans d’installation confirmés : WinGet, APT/DPKG, pipx, Cargo, Git + pipx, Chocolatey et Scoop pour les paquets référencés.
- Section Installations avec sortie réelle du processus, erreurs, temps écoulé, code de retour, vérification finale et historique SQLite.
- Configuration WSL2 et installation officielle de Kali; diagnostic des prérequis, distribution par défaut, démarrage/arrêt/redémarrage, conversion WSL2, fichiers Linux et mises à jour APT.
- Suppression de distribution protégée par la saisie de son nom exact, vérifiée côté Rust.
- Terminaux Linux PTY dans les espaces CTF et le gestionnaire, choix du dossier, copie/collage et variables d’environnement de terminal.
- Préférences d’environnement, de terminal, de gestionnaire et de densité des cartes.

La migration SQLite 8 → 9 préserve les sessions, notes, chronomètres, favoris, thèmes et dispositions. Les clés Root-Me restent dans le coffre Windows. Les sauvegardes de schéma 8 restent restaurables.

Validation : 32 tests Rust réussis, 2 tests réseau ignorés, 7 tests TypeScript, Clippy, formatage et compilation Windows. Le parcours WebView2 vérifie les fonctionnalités existantes, thèmes et sauvegardes, ainsi que le catalogue, les favoris, la détection et les protections IPC. Un Kali WSL2 existant sert aux tests réels de détection Python, plan APT, conversion de chemins et terminal Linux dans `/tmp`, sans installer ni supprimer de paquet.

Limites : les installations privilégiées WSL/Kali sur une machine vierge et les installations des 75 paquets n’ont pas été exécutées pendant cette validation. Les paquets doivent être présents dans les sources du gestionnaire; aucun succès n’est affiché sans détection finale. Une seule installation à la fois, sans interruption forcée pendant la configuration des paquets. Les outils graphiques Linux demandent WSLg ou une session graphique. Les nouvelles pages sont en français. Voir [le fonctionnement et les limites](https://github.com/Alln13k/Cykit/blob/main/docs/toolkit.md).

Installateur Windows x64 : `Cykit_0.11.0_x64-setup.exe`. La mise à jour est proposée directement dans Cykit, sans jeton GitHub, avec vérification cryptographique du paquet. L’installateur ne possède pas de certificat Authenticode.
