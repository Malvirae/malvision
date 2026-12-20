# Release Notes — Malvision v2.0.0

**Malvision 2.0.0** est une refonte intégrale (*Clean Slate*) isolée de la v1 (`%LOCALAPPDATA%\MalvisionV2\`).

## Nouveautés majeures par rapport à la v1

- **Architecture Multi-Coffres Zero-Trust** : séparation nette entre Coffres Partagés (équipe, synchronisation automatique toutes les 5 s, mode lecture seule) et Coffre Personnel local, avec surcouche personnelle non invasive (favoris, notes privées, surcharge d'identifiant, dossiers perso) via UUIDv7.
- **Cryptographie Moderne & Verrou Admin** : XChaCha20-Poly1305 AEAD avec AAD, Argon2id, secrets zeroizés en mémoire, mot de passe maître obligatoire (8+ caractères), scellement Windows DPAPI optionnel et verrou administrateur d'équipe sur les coffres partagés.
- **Interface *Obsidian Glass / Liquid Glass*** : fond Aurora animé, îlots flottants spéculaires, thèmes Obsidienne & Clair, tableau Cockpit et vue Cartes, inspecteur contextuel, palette `Ctrl+K`, filtre récursif des dossiers, `#tags` cliquables partout, et Paramètres 2 colonnes avec interrupteurs animés.
- **Onglets, Split-View & Fenêtres Détachables** : ouverture multi-sessions, Split horizontal/vertical redimensionnable avec synchronisation Win32 RDP/WebView2, détachement et réattachement d'onglets vers des fenêtres dédiées.
- **8 Protocoles Natifs** :
  - **SSH** (`russh` pur Rust) + terminal `xterm.js` WebGL, TOFU `known_hosts`, JumpHost `-J`, tunnels `-L`/`-R`/`-D`, snippets et recherche `Ctrl+Shift+F`.
  - **SFTP / FTPS (`rustls`) / FTP** : explorateur double-volet, transferts avec progression/annulation et édition distante.
  - **RDP** (`MsTscAx` COM modulaire + mode natif `mstsc.exe /multimon` pour le multi-écrans).
  - **Web** (child WebView2 isolés) & **AnyDesk / RustDesk** sécurisés.
- **Cockpit Réseau Natif** (`malvision-net`) : sondes TCP UP/DOWN en arrière-plan, Wake-on-LAN avec suivi de réveil automatique, Ping & Traceroute ICMP natifs Windows (`IcmpSendEcho`), scan de ports TCP et résolution DNS.
- **Installeur & Désinstalleur *Liquid Glass* autonome (`Malvision-2.0.0-Setup.exe`)** : bootstrapper Win32 pur Rust (0 DLL non-système, UAC propre), interface moderne sombre 640×560 sans bordure blanche, raccourcis natifs Menu Démarrer/Bureau et désinstalleur intégré (`Uninstall.exe`) préservant vos coffres locaux par défaut.
- **Mises à jour OTA via GitHub Releases (isolées de la v1)** : vérification silencieuse au lancement, contrôle d'intégrité SHA-256 obligatoire (`digest` GitHub ou `SHA256SUMS.txt`), et installation transparente par-dessus en mode installé (`Setup.exe --update`) comme en mode portable.
- **Sécurité d'Exploitation & Mode Portable** : verrouillage automatique sur session Windows (`Win+L`), verrouillage sur inactivité, purge garantie du presse-papiers, diagnostic JSON anonymisé (zéro IP/hôte/secret) et édition portable clé-en-main via `portable.flag`.
- **Importateur Malvision v1** : migration directe en lecture seule des dossiers, connexions, identifiants DPAPI et historiques depuis `malvision.db`.

## Artefacts fournis

- **`Malvision-2.0.0-Setup.exe`** — Installeur Windows x64 recommandé (mode standard `%LOCALAPPDATA%\MalvisionV2\`)
- **`Malvision-2.0.0-win-x64-portable.zip`** — Édition portable (`<exe_dir>\data\`, avec `portable.flag` et `WebView2Loader.dll`)
- **`Malvision-2.0.0-win-x64-standalone.zip`** — Archive autonome sans installeur (`Malvision.exe` + `WebView2Loader.dll`)
- **`SHA256SUMS.txt`** — Empreintes de vérification SHA-256

## Isolation vis-à-vis de Malvision v1

- Malvision v1 reste archivée sur la branche **`v1-legacy`** et sa dernière release reste épinglée sur `Latest`.
- Cette release `v2.0.0` est publiée avec `--latest=false` afin qu'aucune instance v1 ne reçoive automatiquement la v2 via OTA.
