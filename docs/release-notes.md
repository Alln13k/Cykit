Cykit 0.8.0 ajoute les mises à jour depuis GitHub et la nouvelle identité de l’application.

- Vérification automatique au démarrage et vérification manuelle dans À propos.
- Bouton Mettre à jour avec confirmation, téléchargement HTTPS et vérification de signature liée à la version.
- Prise en charge du dépôt GitHub privé avec un jeton facultatif conservé dans le coffre Windows.
- Refus d’installation pendant une autre installation ou lorsque des terminaux sont ouverts.
- Conservation des sessions CTF, notes, paramètres et données Root-Me de l’installation précédente.
- Nouvelle icône de drapeau noir en 3D sur fond blanc.

Installation : télécharger et lancer `Cykit_0.8.0_x64-setup.exe`. Pour cette première version équipée de l’updater, l’installation est manuelle; les versions suivantes pourront être installées depuis l’application.

Le dépôt est privé : l’accès aux fichiers de cette release exige un compte autorisé. Dans l’application, un jeton GitHub avec Contents en lecture sur Alln13k/Cykit peut être enregistré dans À propos. Aucun jeton ni clé de signature privée n’est intégré au logiciel.

Windows x64 uniquement pour cette release. WebView2 est requis; l’installateur peut télécharger son runtime si nécessaire. L’installateur n’a pas de signature Authenticode : Windows peut afficher un avertissement d’éditeur inconnu. La signature `.sig` sert à vérifier les mises à jour dans Cykit.

Les intégrations WSL2 et Kali Linux feront l’objet d’une phase ultérieure.
