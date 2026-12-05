# Mises à jour et publication

Cykit utilise le plugin updater Tauri. Le backend interroge la dernière release de `Alln13k/Cykit`, récupère son fichier `latest.json`, compare sa version à celle installée et conserve le paquet proposé côté Rust. L’interface ne peut pas fournir une URL de téléchargement ou une commande d’installation.

Seuls les fichiers d’assets de ce dépôt sont acceptés comme source. Les requêtes utilisent HTTPS, des délais et des limites de taille pour les métadonnées. Le téléchargement est vérifié avec la clé publique embarquée avant toute installation; la signature doit couvrir la version annoncée. L’accès GitHub privé se configure dans À propos. Le jeton est gardé dans le coffre Windows et les en-têtes d’authentification sont marqués sensibles; aucun secret n’est stocké dans SQLite. Le client HTTP retire l’authentification lors d’une redirection vers un autre hôte.

La vérification s’effectue au démarrage et sur demande. Une absence de release, un accès refusé ou une coupure réseau n’empêchent pas d’utiliser Cykit. Avant une installation, enregistrer les notes et fermer les terminaux. L’installateur ferme l’application sous Windows. Les installations d’outils et les mises à jour partagent un verrou.

## Construire une release Windows

Mettre à jour les versions npm, Cargo et Tauri ensemble. Construire l’interface avant les tests Rust. Puis compiler sous PowerShell en fournissant la clé privée conservée hors du dépôt :

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = 'chemin-absolu-vers-la-cle-privee'
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ''
npm.cmd run tauri build -- --bundles nsis --ci
```

La clé privée doit être sauvegardée durablement par le mainteneur. Sa perte empêche les mises à jour des installations qui font confiance à la clé publique actuelle. Ne jamais la committer ni l’ajouter aux fichiers de release.

Après tests, committer et pousser la version sur main. Le script de publication exige Python 3 et `requests`, puis utilise l’accès fourni par Git Credential Manager, sans afficher le jeton :

```powershell
python scripts/publish-release.py src-tauri/target/release/bundle/nsis --publish
```

Il crée d’abord un brouillon, téléverse l’installateur et sa signature, fabrique `latest.json` avec l’identifiant d’asset GitHub exact, ajoute les sommes SHA-256 et publie après contrôle des quatre fichiers. Sans `--publish`, le résultat reste un brouillon. Une release existante n’est jamais écrasée automatiquement.

Le manifeste publié ne contient que la cible Windows x64 réellement compilée. La prise en charge Linux de l’updater et du coffre doit être validée avant d’ajouter des paquets Linux à une release. La signature Tauri des mises à jour est distincte d’Authenticode.
