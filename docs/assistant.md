# Cykit Assistant

Configurer une clé personnelle dans Réglages → Assistant · Groq, puis tester la
connexion. Le backend utilise exclusivement `https://api.groq.com/openai/v1` et
`openai/gpt-oss-20b`. La clé est stockée dans le Gestionnaire d’identification
Windows, jamais dans SQLite ou renvoyée au frontend. Le champ permet uniquement
de voir la nouvelle clé en cours de saisie. Les systèmes sans coffre pris en
charge renvoient une erreur explicite.

La page Assistant conserve les conversations dans la même base SQLite que Cykit
(tables additives `assistant_threads` et `assistant_actions`). Les sauvegardes
complètes de la base les incluent ; une sauvegarde antérieure à cette fonction ne
contient naturellement pas ces conversations. Aucune table existante n’est modifiée.
Le titre reprend les premiers caractères du premier message. Les anciens messages
restent locaux : au plus 64 000 caractères de contexte récent sont envoyés au début
d’un tour. Le modèle peut consulter le catalogue et les environnements par fonctions.
Les notes CTF ne sont lisibles que pour la session explicitement choisie. Les données
déjà partagées restent dans l’historique de cette conversation ; commencer une nouvelle
conversation pour repartir sans ce contexte. Les conversations et notes ne sont pas
chiffrées dans SQLite, contrairement à la clé dans le coffre.

## Fonctions

- Catalogue : `search_tools`, `get_tool_details`, `recommend_tools`,
  `get_command_example`, `prepare_tool_execution`.
- Détection : `check_tool_installation`, `get_installed_tools`.
- Environnements : `get_environment_status`, `list_distributions`,
  `get_active_environment`, `open_environment_terminal`.
- CTF : `get_current_ctf_session`, `get_ctf_notes`, `add_ctf_note`.
- Analyse de texte : `analyze_scan_results`.
- Installation : `request_tool_installation`.

Les outils renvoient des résultats réels des services existants. Les installations
créent un plan puis une proposition persistée dans Rust. Seule la confirmation par
l’utilisateur lance le gestionnaire existant et sa page Installations. Les terminaux
sont des PTY vides, visibles dans Environnements. Les notes sont ajoutées après
confirmation. Une action confirmée ou annulée ne peut pas être rejouée. Le modèle
ne dispose d’aucune fonction shell, suppression de distribution ou exécution réseau.

`prepare_tool_execution` retourne actuellement la fiche et l’exemple officiel, sans
interpolation de cible ni bouton d’exécution automatique. `analyze_scan_results`
confie l’analyse du texte fourni au modèle, sans parseur spécialisé de sortie Nmap.
Les recommandations combinent recherche du catalogue et détection, leur pertinence
dépend du modèle. La recherche est lexicale, pas un index sémantique.

## Streaming et limites

Les fragments SSE et arguments de tool calling sont assemblés côté Rust. Le flux
est borné, les erreurs HTTP sont traduites sans exposer de réponse fournisseur ou
de secret. Maximum de 8 étapes, 21 appels par réponse et 120 secondes par requête.
Les flux interrompus échouent explicitement. Les liens Markdown distants et le HTML
brut ne sont pas activés ; les images externes restent bloquées par la CSP.
Les actions restent en attente jusqu’à confirmation, mais leurs cartes ne sont pas
encore restaurées visuellement à la réouverture d’une ancienne conversation.
Le résultat d’une confirmation est conservé dans la conversation pour le prochain
tour. Un identifiant de tâche signifie seulement un démarrage : le modèle doit
consulter à nouveau les outils pour confirmer l’installation. La génération n’a pas encore
de bouton d’annulation. L’interface de cette première version est en français.

Tests automatisés : flux texte incrémental, arguments fragmentés, flux tronqué,
erreurs fournisseur, registre sans shell, parcours natif WebView2 sans clé.
Un test réel de génération et de tool calling contre Groq nécessite une clé
personnelle configurée dans l’application ; il n’est pas couvert par les mocks.
