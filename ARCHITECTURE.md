# Architecture — Malvision 2.0

## 1. Isolation totale vis-à-vis de Malvision v1

Malvision 2.0 est conçu selon une approche **Clean Slate** strictement isolée de la branche v1 en production :

- **Dépôt séparé** : `Malvision-v2` est un dépôt Git et un workspace Cargo indépendants du dépôt `Malvision` (v1).
- **Données utilisateur isolées** : toutes les données locales, configurations, journaux et coffres locaux de la v2 résident dans `%LOCALAPPDATA%\MalvisionV2\` (la v1 utilise `%LOCALAPPDATA%\Malvision\`).
- **Identité applicative distincte** : binaire, identifiant d'application Windows, mutex d'instance unique, clés de registre et raccourcis dédiés à Malvision v2 afin de permettre la coexistence sans conflit sur la même machine Windows 11 x64.
- **Migration v1 -> v2** : effectuée uniquement en lecture seule depuis la base v1 (import explicite), sans jamais modifier `malvision.db` de la v1.

---

## 2. Architecture Multi-Crates cible (DAG strict)

Le workspace suit un graphe orienté acyclique (DAG) strict. Aucune dépendance cyclique entre crates ni entre modules n'est autorisée.

```text
                  +-------------------------------+
                  |         apps/desktop          |
                  | Tauri v2 + React + Tailwind   |
                  |   + Pont Win32 MsTscAx (RDP)  |
                  +---------------+---------------+
                                  |
         +------------------------+------------------------+
         |                        |                        |
         v                        v                        v
+-----------------+     +--------------------+    +--------------------+
|malvision-updater|     |malvision-protocols |    |  malvision-vault   |
| Signé + SHA-256 |     | SSH/SFTP/FTPS/FTP/ |    | SQLite (.mvault)   |
+--------+--------+     | Web/AnyDesk/RustD. |    | Fusion Multi-Coffre|
         |              +---------+----------+    +----+----------+----+
         |                        |                    |          |
         |                        v                    |          |
         |              +--------------------+         |          |
         |              |   malvision-net    |<--------+          |
         |              | TCP/DNS/WoL async  |                    |
         |              +---------+----------+                    |
         |                        |                               |
         |                        |      +------------------------+
         |                        |      v
         |                        |   +------------------+
         |                        |   | malvision-crypto |
         |                        |   | Argon2id + AEAD  |
         |                        |   | + DPAPI optionnel|
         |                        |   +--------+---------+
         |                        |            |
         v                        v            v
      +---------------------------------------------+
      |               malvision-core                |
      | Modèles purs, UUIDv7, CoreError, Validation |
      |     Wake-on-LAN (Zéro UI / Win32 / SQLite)  |
      +---------------------------------------------+
```

### Responsabilité des composants

- **`crates/malvision-core`** : entités métier pures, identifiants typés UUIDv7, erreurs typées (`CoreError`), validation sécurité des entrées, construction et envoi Wake-on-LAN. Zéro dépendance UI, Win32 ou SQLite.
- **`crates/malvision-crypto`** : chiffrement authentifié des coffres portables (Argon2id pour dérivation de clé maître + chiffrement AEAD), effacement mémoire (`zeroize`), et déverrouillage optionnel mémorisé sur le poste courant via Windows DPAPI (`remember_on_this_pc`).
- **`crates/malvision-vault`** : persistance SQLite par coffre (`.mvault`), migrations versionnées, résolution de fusion multi-coffres en lecture + surcouche personnelle, export/import atomique, import depuis Malvision v1.
- **`crates/malvision-net`** : primitives réseau asynchrones (`tokio`) pour résolution DNS, sondes TCP/ICMP et envoi Wake-on-LAN non bloquant.
- **`crates/malvision-protocols`** : moteurs protocoles découplés de l'interface (SSH/SFTP, FTPS/FTP, Web isolé, lanceurs externes AnyDesk/RustDesk sécurisés, pont Win32 ActiveX `MsTscAx` pour RDP).
- **`crates/malvision-updater`** : vérification GitHub Releases, validation par signature cryptographique asymétrique + empreinte SHA-256, processus auxiliaire isolé et rollback sécurisé.
- **`apps/desktop`** : application **Tauri v2** + frontend **React / TypeScript / Tailwind CSS** intégrant le pont Win32 `MsTscAx` pour les onglets RDP natifs.

---

## 3. Système Multi-Coffres (Coffre Partagé + Surcouche Locale Perso)

Malvision 2.0 sépare les référentiels d'équipe des préférences personnelles grâce à des coffres indépendants identifiés par **`VaultId` (UUIDv7)** :

- **Identifiants universels (UUIDv7)** : toutes les entités (`VaultId`, `FolderId`, `ConnectionId`, `CredentialId`, `TagId`, `SnippetId`) utilisent `Uuid::now_v7()`. Cela garantit l'unicité globale lors de la fusion de plusieurs coffres sans coordination centrale tout en préservant un tri chronologique naturel.
- **Coffre Partagé (`VaultKind::Shared`)** : coffre portable (éventuellement en lecture seule `is_read_only = true`, protégé par mot de passe maître ou non) contenant l'arborescence, les connexions, tags, snippets et identifiants communs d'une équipe ou d'un client.
- **Coffre Personnel (`VaultKind::Personal`) & Surcouche locale** :
  - Un dossier `Folder` créé dans le coffre personnel peut définir `parent_id: Some(shared_folder_id)` pointant vers un dossier d'un coffre partagé pour enrichir localement la hiérarchie sans écrire dans le coffre partagé.
  - Les préférences individuelles sur des objets d'un autre coffre sont stockées localement via **`PersonalOverride`** (`target: OverrideTarget::Connection(ConnectionId) | OverrideTarget::Folder(FolderId)`, `source_vault_id`) :
    - `is_favorite` et `is_pinned` personnels ;
    - `override_credential_id` (substituer un identifiant personnel à celui d'une fiche partagée) ;
    - `personal_notes_markdown` et `custom_color` ;
    - `last_connected_at` (historique local propre à l'utilisateur).

---

## 4. Règles strictes d'ingénierie

1. **Anti-God-File** : aucun fichier source de production ne doit dépasser **~400 lignes**. Chaque domaine est découpé en modules petits et cohérents.
2. **Zéro dépendance cyclique** : graphe strictement acyclique entre crates et entre modules internes.
3. **Erreurs typées & zéro panic** : utilisation systématique de `thiserror` (`CoreError` dans `malvision-core`) et interdiction stricte de `.unwrap()` / `.expect()` en code de production (`#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`).
4. **Sécurité by-design** :
   - Aucun secret en clair dans les structs de modèle (`Credential.has_secret: bool` uniquement).
   - Aucun mot de passe passé en argument de ligne de commande aux processus externes.
   - Rejet strict des hôtes commençant par `-` (protection contre les injections d'options CLI telles que `-oProxyCommand=...`).
   - Validation stricte par liste blanche des identifiants distants (AnyDesk/RustDesk), ports (`1..=65535`), adresses MAC et URLs Web (`http://` / `https://`).
