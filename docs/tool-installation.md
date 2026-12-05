# Installation des outils

La V0.6 propose un premier parcours Windows pour Wireshark. Les autres outils du catalogue conservent leurs liens officiels. Les exemples de commandes restent du texte pédagogique.

Le bouton Installer affiche le paquet exact `WiresharkFoundation.Wireshark`, la source WinGet, la commande et les références aux conditions. La confirmation accepte les conditions du paquet et de la source. Cykit lance directement WinGet sans interpréteur de commandes, avec des arguments fixes. L’installateur Windows reste interactif et peut demander une autorisation Windows. Aucune élévation ni acceptation de cette autorisation n’est automatisée.

Une seule installation est autorisée à la fois. Cykit refuse sa fermeture normale pendant l’opération. Le résultat inclut le code de sortie exact de WinGet. La présence du paquet est ensuite vérifiée par `winget list` avec identifiant exact. Un code de sortie ne constitue pas à lui seul une preuve d’installation ; une vérification impossible est affichée comme telle.

L’attente est limitée à quinze minutes, puis trente secondes pour la vérification. Si l’attente expire, Cykit termine le lanceur WinGet. Un service d’installation Windows peut continuer indépendamment : aucun retour arrière n’est promis. Vérifier l’installateur Windows et Applications installées avant de recommencer. Une coupure réseau ou une annulation peut laisser une installation partielle.

Tests réellement exécutés : processus local qui échoue, processus dont l’attente expire, refus des identifiants arbitraires, présentation du plan et annulation depuis Cykit sous Windows 11. WinGet a été interrogé pour vérifier l’existence du paquet. Aucune installation réelle de Wireshark n’a été effectuée pendant ces essais ; le déroulement de son installateur et l’élévation Windows restent à valider lors d’une installation demandée par l’utilisateur.

Sous Linux, l’installation automatique depuis Cykit n’est pas disponible. Utiliser les paquets de la distribution ou les instructions du fournisseur. Windows 10, Arch et Kali n’ont pas été validés graphiquement.

Sources officielles : [WinGet install](https://learn.microsoft.com/en-us/windows/package-manager/winget/install), [Wireshark](https://www.wireshark.org/download.html), [Sysinternals](https://learn.microsoft.com/en-us/sysinternals/downloads/), [CyberChef](https://github.com/gchq/CyberChef).
