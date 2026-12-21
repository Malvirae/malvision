# Malvision 2.0

![Version](https://img.shields.io/badge/version-v2.0.10-6366F1?style=flat-square)
![Stack](https://img.shields.io/badge/Rust%20%2B%20Tauri%20v2-React%20%2F%20Tailwind-0EA5E9?style=flat-square)
![Platform](https://img.shields.io/badge/Windows%2011-x64-10B981?style=flat-square)
![Security](https://img.shields.io/badge/Zero--Trust-XChaCha20--Poly1305%20%2B%20Argon2id-F59E0B?style=flat-square)

**Malvision 2.0** est un gestionnaire de connexions système et réseau **Zero-Trust** pour Windows 11 x64, intégralement réécrit (*Clean Slate*) en **Rust + Tauri v2 + React** dans une esthétique **Obsidian Glass / Liquid Glass** (thèmes Obsidienne et Clair).

---

## Points forts

- **Interface *Obsidian Glass / Liquid Glass*** : fond Aurora statique haute performance (0 % CPU GPU au repos), îlots translucides spéculaires, vue **Tableau Cockpit** et vue **Cartes**, inspecteur contextuel, filtre récursif des dossiers, `#tags` cliquables partout, palette de commandes `Ctrl+K` et réglages 2 colonnes.
- **8 protocoles natifs intégrés** :
  - **RDP** : client ActiveX `MsTscAx` natif Windows (résolution dynamique, SmartSizing, RD Gateway, redirections presse-papiers/disques/audio/imprimantes indépendantes) + mode multi-écrans natif `mstsc.exe /multimon`.
  - **SSH** : moteur 100 % pur Rust (`russh`), terminal DOM léger `xterm.js` (zéro contexte WebGL permanent, pause `cursorBlink` en arrière-plan), TOFU `known_hosts.json`, JumpHost (`-J`), tunnels `-L` / `-R` / `-D`, tiroir de snippets et recherche `Ctrl+Shift+F`.
  - **SFTP / FTPS (`rustls`) / FTP** : explorateur double-volet local/distant, transferts en flux avec progression et annulation, éditeur de fichiers distants et journal de session.
  - **Web** : onglets multi-WebView2 natifs Tauri v2 avec profils isolés par connexion.
  - **AnyDesk & RustDesk** : lancement direct sans onglet fantôme, mot de passe transmis via `stdin` (`--with-password`) pour AnyDesk et automatiquement via `--password` par défaut pour RustDesk (désactivable dans Paramètres → Sécurité).
- **Onglets, Split-View & Fenêtres détachables** : multi-sessions simultanées, partage horizontal/vertical redimensionnable (avec gestion Win32 airspace pour RDP et WebView2) et détachement d'onglets vers des fenêtres dédiées.
- **Surveillance UP/DOWN & Diagnostic réseau natif Windows** (`malvision-net`) : sondes TCP asynchrones en arrière-plan, **Wake-on-LAN unifié** avec suivi automatique du réveil non bloquant, Ping & Traceroute ICMP natifs (`IcmpSendEcho`), résolution DNS et scan de ports.

---

## Sécurité Zero-Trust & Multi-Coffres

- **Multi-coffres `.mvault`** : séparation propre entre **Coffres Partagés** (équipe, synchro automatique toutes les 5 s, mode lecture seule) et **Coffre Personnel** local, avec surcouche personnelle non invasive (**Favoris ⭐**, **Prioritaires ⚡**, notes privées, surcharge d'identifiant, dossiers perso) via **UUIDv7**.
- **Chiffrement moderne** : `XChaCha20-Poly1305` AEAD avec AAD lié au coffre et à l'entité, dérivation **Argon2id**, secrets mémoire zeroizés (`SecretString`), mot de passe maître obligatoire (8+ caractères), suppression de mot de passe interdite.
- **Scellement local & Verrou Admin** : option *« Se souvenir sur ce PC »* protégée par **Windows DPAPI** (jamais utilisée pour contourner l'écran de verrouillage global) et **Verrou Administrateur** Argon2id optionnel sur les coffres partagés.
- **Exploitation durcie** : verrouillage automatique sur `Win+L` (`WTSRegisterSessionNotification`), verrouillage sur inactivité (`GetLastInputInfo`), purge automatique du presse-papiers et diagnostic technique JSON anonymisé (zéro IP, hôte, identifiant ni secret).

---

## Installation & Mises à jour (GitHub Releases)

Téléchargez la version souhaitée depuis la page [**GitHub Releases**](https://github.com/Malvirae/malvision/releases) :

| Artefact | Usage recommandé | Emplacement des données |
|---|---|---|
| **`Malvision-2.0.10-Setup.exe`** | **Installation standard (recommandée)** — installeur/désinstalleur autonome *Liquid Glass* (0 DLL externe, UAC propre, raccourcis natifs) | `%LOCALAPPDATA%\MalvisionV2\` |
| `Malvision-2.0.10-win-x64-portable.zip` | **Édition portable / clé USB** (conserve `WebView2Loader.dll` et `portable.flag` à côté de `Malvision.exe`) | `<dossier_exe>\data\` |
| `Malvision-2.0.10-win-x64-standalone.zip` | Archive sans installeur (`Malvision.exe` + `WebView2Loader.dll`) | `%LOCALAPPDATA%\MalvisionV2\` |
| `SHA256SUMS.txt` | Empreintes de contrôle d'intégrité SHA-256 | — |

### Mises à jour automatiques (OTA)

- Malvision 2.x interroge directement **GitHub Releases** (`GET /repos/Malvirae/malvision/releases?per_page=30`) et filtre exclusivement les releases stables **`v2.x.y`** (zéro fichier manifeste externe à héberger).
- **Encart de Patch Notes richement formaté** : les nouveautés sont présentées dans un encart *Liquid Glass* (*« Voici ce qui est neuf ! »*) lors des propositions OTA, au premier lancement après mise à jour, et à tout moment via **Paramètres → À propos → Notes de version**.
- L'empreinte **SHA-256** de chaque binaire est obligatoirement vérifiée avant exécution (depuis `digest` GitHub, avec repli sur `SHA256SUMS.txt`).
- **Mode installé** : téléchargement puis lancement de `Setup.exe --update` par-dessus l'installation existante (coffres et réglages conservés, relance automatique en privilèges utilisateur normaux).
- **Mode portable** : remplacement silencieux de `Malvision.exe` et `WebView2Loader.dll` sans jamais toucher à `data\` ni `portable.flag`.
- Désactivable à tout moment dans **Paramètres → À propos**.

---

## Migration depuis Malvision v1

- **Malvision v1 reste intégralement archivée** sur la branche [`v1-legacy`](https://github.com/Malvirae/malvision/tree/v1-legacy) (la dernière release v1 reste épinglée sur `Latest`).
- **Aucune mise à jour automatique ne pousse la v2 vers les postes v1** : les instances v1 interrogent exclusivement `/releases/latest`, tandis que les releases v2 sont publiées avec `--latest=false` et des noms d'assets distincts.
- La v2 stocke ses données dans `%LOCALAPPDATA%\MalvisionV2\` (totalement isolé de la v1).
- Pour importer vos dossiers, connexions, identifiants et historiques v1 : ouvrez Malvision 2.0 → **Paramètres → Import / Export → Importer une base Malvision v1 (`malvision.db`)**. La base v1 est lue en **lecture seule** et n'est jamais modifiée. Une **sauvegarde automatique vérifiée (SHA-256)** du coffre cible est obligatoirement créée avant tout import, avec **ouverture du dossier** et **restauration en 1 clic**.

---

## Raccourcis Clavier Principaux

- `Ctrl+K` : Palette de commandes (connexions, dossiers, `#tags`, sessions, diagnostic)
- `Ctrl+F` : Filtrer l'arborescence (supporte `#tag`)
- `Ctrl+N` : Nouvelle connexion
- `Ctrl+\` : Split côte à côte / fermer le split
- `Ctrl+Tab` / `Ctrl+W` : Changer / fermer l'onglet actif
- `Ctrl+Shift+L` : Verrouiller Malvision
- `Ctrl+,` : Ouvrir les paramètres

---

## Architecture du Workspace

| Crate / App | Responsabilité |
|---|---|
| `crates/malvision-core` | Entités pures, IDs UUIDv7, modèles de protocoles, validation, Wake-on-LAN |
| `crates/malvision-crypto` | Secrets zeroizés (`SecretString`), XChaCha20-Poly1305 AEAD, Argon2id, DPAPI, Ed25519 |
| `crates/malvision-vault` | Stockage SQLite multi-coffres (`.mvault`), surcouche personnelle non invasive, importateur v1 |
| `crates/malvision-net` | Sondes TCP UP/DOWN asynchrones, Ping & Traceroute ICMP natifs Windows, DNS, WoL |
| `crates/malvision-protocols` | Moteurs natifs SSH (`russh`), SFTP/FTPS/FTP (`russh-sftp` + `rustls`), RDP (`MsTscAx` + `mstsc`), apps externes |
| `apps/desktop` | Shell Tauri v2 + UI React *Obsidian Glass*, onglets, Split-View, fenêtres détachables, OTA GitHub Releases |
| `apps/installer-ui` | Installeur / mise à jour (`--update`) / désinstalleur Tauri v2 *Liquid Glass* |
| `apps/installer-bootstrap` | Bootstrapper Win32 pur Rust auto-extractible (0 DLL non-système, UAC `requireAdministrator`) |

---

## Build & Publication Release

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-release.ps1
```

Le script exécute `tsc`, `vite build` (desktop + installer-ui), `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, le build release, l'audit PE/UAC de `Malvision-2.0.10-Setup.exe`, la génération de `SHA256SUMS.txt` et un smoke test isolé de l'édition portable.

### Checklist de release

1. Bumper la version (`Cargo.toml`, `package.json`, `tauri.conf.json`, `apps/installer-bootstrap/build.rs`, `scripts/build-release.ps1`).
2. Rédiger `RELEASE_NOTES_vX.Y.Z.md` (titres `##`, puces `-`, `**gras**`, `` `code` ``) et embarquer le bon fichier dans `app_info.rs`.
3. Mettre à jour `README.md` (badge & noms d'artefacts).
4. Exécuter `scripts/build-release.ps1` jusqu'à 100 % vert (incluant `OVER_400=0` et audit PE).
5. Commiter, taguer `vX.Y.Z`, pousser, puis publier la GitHub Release avec **`--latest=false`** tant que des instances v1 sont actives (`gh release create vX.Y.Z ... --latest=false`).
