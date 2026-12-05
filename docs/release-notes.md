Cykit 0.8.1 simplifie les mises à jour avec l’accès public au dépôt GitHub.

- Vérification automatique au démarrage et vérification manuelle dans À propos.
- Bouton Mettre à jour avec confirmation, téléchargement HTTPS et vérification de signature liée à la version.
- Plus de jeton GitHub, de champ de configuration ou d’authentification pour les mises à jour.
- Ancienne entrée du coffre des mises à jour supprimée automatiquement sans lire son contenu; coffre Root-Me conservé.
- Refus d’installation pendant une autre installation ou lorsque des terminaux sont ouverts.
- Conservation des sessions CTF, notes, paramètres et données Root-Me de l’installation précédente.
- Nouvelle icône de drapeau noir en 3D sur fond blanc.

Installation : télécharger et lancer `Cykit_0.8.1_x64-setup.exe`. La 0.8.0 avait une configuration d’adresse manquante dans le plugin updater : installe cette correction manuellement. La 0.8.1 vérifie ensuite les versions publiques sans authentification.

Les fichiers et le manifeste sont accessibles publiquement. Les paquets restent vérifiés avec une signature cryptographique liée à la version. Aucun jeton ni clé de signature privée n’est intégré au logiciel.

Windows x64 uniquement pour cette release. WebView2 est requis; l’installateur peut télécharger son runtime si nécessaire. L’installateur n’a pas de signature Authenticode : Windows peut afficher un avertissement d’éditeur inconnu. La signature `.sig` sert à vérifier les mises à jour dans Cykit.

Les intégrations WSL2 et Kali Linux feront l’objet d’une phase ultérieure.
