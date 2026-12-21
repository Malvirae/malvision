# Malvision v2.0.2

Correctif urgent de **4 anomalies constatées en production** sur `v2.0.1`, concernant l'import v1, l'édition de protocoles **AnyDesk / RustDesk**, la remontée des connexions prioritaires et le tri alphabétique des préfixes symboles.

## 🛠️ Correctifs

- **Import v1 AnyDesk & RustDesk préservé** : correction de la désérialisation `Protocol` (`"anydesk"` / `"rustdesk"` au lieu de `"any_desk"` / `"rust_desk"` qui retombait sur `RDP:3389` côté interface). L'importeur v1 ignore désormais le port par défaut `3389` et les noms d'utilisateurs pour **AnyDesk** et **RustDesk**, supprime tout suffixe `:3389` éventuel sur l'ID distant, et nettoie automatiquement à la lecture les anciennes fiches déjà importées.
- **Changement de protocole `RDP` → `AnyDesk` / `RustDesk` corrigé** : l'enregistrement de la modale d'édition accepte désormais `"anydesk"` et `"rustdesk"` (avec reprise automatique de l'ID distant depuis l'ancien champ hôte et nettoyage du port `:3389`), ne masque plus jamais les erreurs de validation ou IPC (bandeau d'erreur + toast explicite), et corrige l'affichage `P2P` dans le tableau Cockpit afin qu'il soit réservé aux seuls protocoles AnyDesk et RustDesk.
- **Connexions prioritaires remontées en tête** : les fiches marquées `Connexion prioritaire` remontent désormais systématiquement en premier dans l'**arborescence** (par dossier et à la racine), dans la section **Favoris & Épinglés** et dans le **Cockpit**, accompagnées d'une petite icône éclair discrète.
- **Tri symboles avant lettres (façon Windows / v1)** : nouveau comparateur naturel partagé côté Rust et frontend plaçant les **symboles** (`!`, `#`, `-`, `_`, etc.) strictement avant les **chiffres** (ordre numérique naturel : `SRV-2` < `SRV-10`) et avant les **lettres** (insensible à la casse et aux accents). Les dossiers et connexions préfixés par `_` (ex. `_ALOA INTRA`, `_ZEBRA`) remontent désormais en tête.

## 🔒 Sécurité & Fiabilité

- **Rétrocompatibilité catalogues JSON** : les alias `any_desk` / `rust_desk` restent acceptés à la désérialisation pour ouvrir sans perte les exports JSON générés sous `v2.0.0` / `v2.0.1`.
- **Isolation OTA v1 / v2 maintenue** : cette release est publiée avec `--latest=false` afin que `/releases/latest` reste épinglé sur la dernière version v1 (`v1.0.11`).
- **Intégrité SHA-256 stricte** : vérification cryptographique systématique de chaque téléchargement OTA avant installation.
