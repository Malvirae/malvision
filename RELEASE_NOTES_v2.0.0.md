# Release Notes — Malvision 2.0.0

**Malvision 2.0.0** est une refonte intégrale (*Clean Slate*) isolée de la v1 (`%LOCALAPPDATA%\MalvisionV2\`).

## Nouveautés majeures par rapport à la v1

- **Architecture Multi-Coffres Zero-Trust** : séparation nette entre Coffres Partagés (équipe/SMB, synchronisation automatique toutes les 5 s, mode lecture seule) et Coffre Personnel local, avec surcouche personnelle non invasive (favoris, notes privées, surcharge d'identifiant, dossiers perso dans l'arborescence partagée) via UUIDv7.
- **Cryptographie Moderne** : XChaCha20-Poly1305 AEAD avec AAD, Argon2id, secrets zeroizés en mémoire, scellement Windows DPAPI optionnel et vérificateur de mises à jour Ed25519.
- **Interface *Liquid Glass* (Obsidienne & Clair)** : fond Aurora animé, îlots flottants, tableau Cockpit et vue Cartes, inspecteur contextuel, palette `Ctrl+K`, filtre récursif des dossiers, `#tags` cliquables partout, et modale Paramètres 2 colonnes avec interrupteurs animés.
- **Onglets, Split-View & Fenêtres Détachables** : ouverture multi-sessions, Split horizontal/vertical redimensionnable avec synchronisation Win32 RDP/WebView2, détachement et réattachement d'onglets vers des fenêtres dédiées.
- **8 Protocoles Natifs** :
  - **SSH** (`russh` pur Rust) + terminal `xterm.js` WebGL, TOFU `known_hosts`, JumpHost `-J`, tunnels `-L`/`-R`/`-D`, snippets et recherche `Ctrl+Shift+F`.
  - **SFTP / FTPS (`rustls`) / FTP** : explorateur double-volet, transferts avec progression/annulation et édition distante.
  - **RDP** (`MsTscAx` COM modulaire + mode natif `mstsc.exe /multimon` pour le multi-écrans).
  - **Web** (child WebView2 isolés) & **AnyDesk / RustDesk** sécurisés.
- **Cockpit Réseau Natif** (`malvision-net`) : sondes TCP UP/DOWN en arrière-plan, Wake-on-LAN avec suivi de réveil automatique, Ping & Traceroute ICMP natifs Windows (`IcmpSendEcho`), scan de ports TCP et résolution DNS.
- **Sécurité d'Exploitation & Mode Portable** : verrouillage automatique sur session Windows (`Win+L`), verrouillage sur inactivité, purge du presse-papiers garantie, diagnostic JSON anonymisé (zéro IP/hôte/secret) et édition portable clé-en-main via `portable.flag`.
- **Importateur Malvision v1** : migration directe des dossiers, connexions, identifiants DPAPI et historiques depuis `malvision.db` sans modifier la base v1.
