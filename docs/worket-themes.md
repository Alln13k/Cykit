# Thèmes et réglages repris de Worket

Référence analysée : [Alln13k/Worket, commit c762b13](https://github.com/Alln13k/Worket/tree/c762b13fcaf12a082c930248d3261fe1af82f038).

Les huit palettes Graphite, Horizon, Océan, Forêt, Aurore, Sable, Minuit et Cerise, leurs variantes claire/sombre, les calculs du thème personnalisé et les tokens de matériaux sont repris du fichier `src/lib/themes.ts` et de `src/design/tokens.css`. La galerie à miniatures et l’éditeur reprennent `ThemeSettings.tsx` et `chrome.css`. La licence MIT de Worket est incluse dans `public/licenses/Worket-MIT.txt`.

## Fonctionnement dans Cykit

L’apparence s’enregistre automatiquement après une pause de 300 ms, avec un aperçu immédiat. Les écritures sont sérialisées et les changements en attente sont envoyés en quittant les réglages. Une erreur d’écriture est affichée et le dernier thème enregistré est restauré. Les autres paramètres de Cykit conservent leur bouton Enregistrer.

- Mode clair, sombre ou système; les changements du système sont suivis pendant l’utilisation.
- Mon thème : couleurs principale et secondaire, teinte du fond, verre, arrondis et taille du texte.
- Réduction de transparence : surfaces opaques et flou désactivé.
- Choix entre pastilles macOS et barre de titre native Windows.
- Terminaux existants : couleurs et taille du texte actualisées sans recréer les processus.
- Réglages propres à Cykit conservés : langue, objectif hebdomadaire, notifications, navigateur et coffre Root-Me.
- Mises à jour : vérification manuelle et option de vérification automatique au démarrage.

Les surfaces restent rendues dans la WebView avec les matériaux CSS de Worket; Cykit n’ajoute pas de matériau natif Mica/Acrylic. La structure de navigation et les modules métier restent ceux de Cykit.

## Données et migrations

La migration SQLite 8 ajoute l’apparence structurée, le nombre de sauvegardes conservées et l’option de vérification des mises à jour. Pour les installations existantes, le mode sombre est conservé. Si la couleur d’accent précédente était personnalisée, elle devient la couleur principale de Mon thème. Une nouvelle base utilise Graphite et le mode système. Les sessions, notes, favoris et dispositions de terminaux ne sont pas modifiés.

Les couleurs, identifiants de thème, contrôles et tailles sont validés côté Rust. Les paramètres généraux et l’apparence ont des écritures distinctes afin qu’un enregistrement de formulaire ne remplace pas un thème récemment choisi.

## Sauvegardes

Une sauvegarde automatique est créée au démarrage si aucune sauvegarde n’existe pour le jour UTC courant. Le panneau permet aussi une création manuelle. Le nombre conservé est réglable entre 1 et 90 (10 par défaut); la rotation s’effectue à la création d’une sauvegarde. Les copies résident dans le sous-dossier `backups` des données locales de Cykit.

Les instantanés utilisent l’API de sauvegarde SQLite, y compris si la base a un journal actif. Seule la base est copiée : les fichiers des challenges et les clés du coffre système sont exclus.

Pour restaurer, fermer les terminaux et confirmer le redémarrage. La base sélectionnée est validée puis préparée dans un fichier distinct; l’état actuel est sauvegardé avant d’autoriser la restauration. Le fichier préparé est appliqué au démarrage suivant, avant toute commande applicative. Les noms de fichiers sont limités aux sauvegardes du dossier prévu, et les chemins arbitraires sont refusés.

## Vérification

Tests TypeScript : palettes, tokens, nettoyage des valeurs personnalisées et validation des couleurs. Tests Rust : migration, persistance indépendante de l’apparence, instantané/restauration SQLite et refus des chemins invalides. Le smoke test `--appearance` vérifie les changements réels dans WebView2, la configuration de fenêtre native et la création d’une sauvegarde. Utiliser une configuration Tauri avec un identifiant distinct pour ces essais.
