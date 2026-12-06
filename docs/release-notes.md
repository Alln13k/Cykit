Cykit 0.9.0 reprend le système de thèmes et les réglages d’apparence de Worket.

- Huit thèmes complets : Graphite, Horizon, Océan, Forêt, Aurore, Sable, Minuit et Cerise.
- Variantes claire et sombre, ou adaptation automatique au système.
- Mon thème : couleurs principale et secondaire, teinte du fond, transparence du verre, arrondis et taille du texte.
- Aperçu immédiat et enregistrement automatique de l’apparence.
- Option de réduction de transparence et choix entre pastilles macOS et barre de titre native Windows.
- Couleurs et taille des terminaux actualisées sans arrêter les processus.
- Sauvegardes automatiques quotidiennes de la base SQLite, sauvegarde manuelle et nombre de copies conservées réglable.
- Restauration confirmée au redémarrage, avec sauvegarde préalable de l’état actuel.
- Option de vérification des mises à jour au démarrage.

La migration conserve les sessions, notes, favoris, préférences et dispositions de terminaux. Une ancienne couleur d’accent personnalisée est reprise dans Mon thème. Les clés Root-Me restent dans le coffre Windows et ne sont pas incluses dans les sauvegardes SQLite.

Installation : utiliser Mettre à jour depuis Cykit 0.8.1, ou lancer `Cykit_0.9.0_x64-setup.exe`. Depuis la version 0.8.0, installer manuellement cette version pour corriger l’ancienne configuration de l’updater.

Validation : 23 tests Rust et 7 tests TypeScript, contrôle de formatage et Clippy, compilation Windows. Un parcours WebView2 sur un profil de validation distinct vérifie les palettes, les modes, l’éditeur personnalisé, les changements de barre de titre, l’enregistrement automatique et la création d’une sauvegarde. La restauration de données SQLite est couverte par un test d’instantané/restauration.

Windows x64 uniquement pour cette release. La signature cryptographique de mise à jour est vérifiée; l’installateur ne dispose pas de certificat Authenticode. Les fichiers d’exercices et les clés du coffre ne sont pas copiés par les sauvegardes. Avant une restauration, enregistrer les notes et fermer les terminaux.

La référence Worket et sa licence MIT sont incluses. Aucun module WSL2 ou Kali Linux n’est ajouté dans cette version.
