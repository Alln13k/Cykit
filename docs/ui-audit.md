# Harmonisation des composants Cykit

## Constats

| Zone | Incohérence | Correction |
| --- | --- | --- |
| Accueil, carnet et Root-Me (WASM) | Fabrique DOM indépendante des composants React | Classes du système commun appliquées par la fabrique Rust |
| Capture the Flag | Champs et actions dépendants des sélecteurs de page | Input, Textarea et Button partagés |
| Toolbox, Linux, installations | Sélecteurs système et actions réparties dans plusieurs panneaux/dialogues | Select personnalisé et contrôles partagés |
| Assistant | Composer natif, bouton sans variante, confirmation système | Composer intégré, hauteur automatique, raccourcis clavier, dialogue thémé |
| Réglages | Menus système et variantes locales | Contrôles communs, conservation des switches et tokens des thèmes |
| À propos, recherche, sauvegardes, mise à jour, terminaux | Boutons et dialogues secondaires | Boutons communs et états cohérents |

## Source de vérité

`src/ui.tsx` fournit les primitives React ; `src/ui.css` définit leurs surfaces,
états et tokens sémantiques. Les tokens d’apparence existants restent la source
des couleurs, afin de respecter les thèmes et le mode clair.

Les menus Select utilisent une liste personnalisée, un événement change natif
pour conserver les formulaires existants, les flèches/Home/End/Entrée/Échap et
un portail dans le dialogue actif lorsque nécessaire.

Le composer accepte Entrée pour envoyer et Maj + Entrée pour insérer une ligne,
respecte la composition IME et adapte sa hauteur jusqu’à 220 px. Le backend
ne fournit pas d’annulation de la génération Groq : aucun arrêt visuel trompeur
n’est proposé.

## Validation reproductible

`node tests/windows-smoke.mjs <exécutable QA> --assistant --ui` parcourt les huit
destinations, vérifie les contrôles partagés, le clavier des sélecteurs et le
composer. `Cykit_THEME_IMAGE` permet de conserver les captures par destination.
Le binaire QA doit utiliser un identifiant distinct de l’application installée
afin d’éviter le partage de processus WebView2.

## Résultats de vérification

- TypeScript et build Vite/WASM : réussis.
- Tests frontend : 7 réussis.
- Tests backend : 36 réussis, 2 ignorés ; Clippy sans avertissement.
- Smoke Windows/WebView2 : navigation, recherche, thèmes, huit destinations,
  contrôles partagés, sélection clavier et propagation des changements React,
  suggestions et composer : réussis.
- Captures inspectées en thème Cerise sombre et fenêtre compacte de 800 px.
- Aucun appel Groq réel ni installation d’outil effectué dans cette validation.

Les menus contextuels absents des fonctionnalités actuelles n’ont pas été
ajoutés artificiellement. Les notifications système, dialogues de permissions
Windows et sélecteurs système de couleurs restent gérés par la plateforme.
