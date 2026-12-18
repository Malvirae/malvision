# Malvision 2.0

Gestionnaire de connexions système et réseau **Zero-Trust** pour Windows 11 x64 — architecture *Clean Slate* multi-crates en Rust + Tauri v2 + React / Tailwind CSS (*Liquid Glass*).

## Architecture du Workspace

| Crate / App | Responsabilité |
|---|---|
| `crates/malvision-core` | Entités pures, IDs UUIDv7, modèles de protocoles, validation, Wake-on-LAN |
| `crates/malvision-crypto` | Secrets zeroizés (`SecretString`), XChaCha20-Poly1305 AEAD, Argon2id, DPAPI, Ed25519 |
| `crates/malvision-vault` | Stockage SQLite multi-coffres (`.mvault`), surcouche personnelle non invasive, importateur v1 |
| `crates/malvision-net` | Sondes TCP UP/DOWN asynchrones, Ping & Traceroute ICMP natifs Windows, DNS, WoL |
| `crates/malvision-protocols` | Moteurs natifs SSH (`russh`), SFTP/FTPS/FTP (`russh-sftp` + `rustls`), RDP (`MsTscAx` + `mstsc`), apps externes |
| `apps/desktop` | Shell Tauri v2 + interface React *Obsidian Glass*, onglets, Split-View, fenêtres détachables, moteur OTA |
| `apps/installer-ui` | Installeur / mise à jour (`--update`) / désinstalleur Tauri v2 *Liquid Glass* (zéro Inno Setup / NSIS) |
| `apps/installer-bootstrap` | Bootstrapper Win32 pur Rust auto-extractible (0 DLL non-système, UAC `requireAdministrator`) |

## 8 Protocoles Supportés

- **RDP** : ActiveX natif Windows `MsTscAx` embarqué (résolution dynamique, SmartSizing, RD Gateway, redirections indépendantes) + support multi-écrans natif `mstsc.exe /multimon`.
- **SSH** : Client 100 % Rust (`russh`), terminal WebGL `xterm.js`, TOFU `known_hosts.json`, JumpHost (`-J`), tunnels `-L` / `-R` / `-D`, tiroir de snippets et recherche terminal.
- **SFTP / FTPS (TLS pur Rust) / FTP** : Explorateur double-volet local/distant, file de transferts annulable, éditeur distant intégré et journal de session sécurisé.
- **Web** : Onglets multi-WebView2 Tauri v2 natifs, profils isolés par connexion, contournement certificat optionnel.
- **AnyDesk & RustDesk** : Détection automatique des binaires et lancement sécurisé sans fuite de mot de passe en ligne de commande (presse-papiers éphémère par défaut).

## Sécurité Zero-Trust & Mode Portable

- **Chiffrement** : XChaCha20-Poly1305 avec AAD lié au coffre et à l'entité + Argon2id + scellement local optionnel par Windows DPAPI (`"Se souvenir sur ce PC"`).
- **Verrouillage automatique** : verrouillage instantané sur `Win+L` (`WTSRegisterSessionNotification`), verrouillage après inactivité (`GetLastInputInfo`), réduction dans le tray et purge automatique du presse-papiers.
- **Mode Portable** : placez un fichier `portable.flag` (ou un dossier `data/`) à côté de `Malvision.exe` pour stocker toute la configuration et les coffres dans `<exe_dir>\data\` au lieu de `%LOCALAPPDATA%\MalvisionV2\`.

## Raccourcis Clavier Principaux

- `Ctrl+K` : Palette de commandes (connexions, dossiers, `#tags`, sessions, diagnostic)
- `Ctrl+F` : Filtrer l'arborescence (supporte `#tag`)
- `Ctrl+N` : Nouvelle connexion
- `Ctrl+\` : Split côte à côte / fermer le split
- `Ctrl+Tab` / `Ctrl+W` : Changer / fermer l'onglet actif
- `Ctrl+,` : Ouvrir les paramètres

## Build & Packaging Release

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-release.ps1
```

Artefacts générés dans `dist-release/` (audités automatiquement : imports PE, manifeste UAC, bundles embarqués et smoke test isolé du pack portable) :
- `Malvision-2.0.0-Setup.exe` (installeur autonome Liquid Glass en 1 seul fichier, `C:\Program Files\Malvision`, désinstalleur intégré `Uninstall.exe`)
- `Malvision-2.0.0-win-x64-standalone.zip` (`Malvision.exe` + `WebView2Loader.dll` + `LISEZMOI.txt`, mode standard `%LOCALAPPDATA%\MalvisionV2\`)
- `Malvision-2.0.0-win-x64-portable.zip` (`Malvision.exe` + `WebView2Loader.dll` + `portable.flag` + `LISEZMOI.txt`, mode portable `<exe_dir>\data\`)
- `latest.json` (manifeste de mise à jour OTA prêt pour GitHub Releases ou partage réseau UNC interne)
- `SHA256SUMS.txt`

## Déploiement des Mises à Jour OTA

1. Déposez `Malvision-<version>-Setup.exe`, `Malvision-<version>-win-x64-portable.zip` et `latest.json` dans le même dossier d'une **GitHub Release** ou d'un **partage réseau interne** (ex. `\\serveur\partage\malvision\`).
2. Les URLs relatives dans `latest.json` sont résolues automatiquement par rapport à l'emplacement du manifeste.
3. Dans Malvision, renseignez l'URL HTTPS ou le chemin UNC de `latest.json` dans **Paramètres → À propos → Source des mises à jour**.
4. Au lancement, Malvision vérifie silencieusement les mises à jour (SHA-256 obligatoire + signature Ed25519 si `MALVISION_UPDATE_PUBKEY` est défini au build), puis applique la mise à jour par-dessus en mode installé (`Setup.exe --update`) ou en mode portable (sans jamais toucher à `data\` ni `portable.flag`).

> Conservez toujours `WebView2Loader.dll` dans le même dossier que `Malvision.exe` pour les éditions `.zip`.
