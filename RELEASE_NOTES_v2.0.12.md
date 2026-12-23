# Malvision v2.0.12

## Tri récursif ciblé par dossier

- **Sous-menu contextuel `Trier ▸`** (clic droit sur un dossier uniquement) :
  - **Nom (A → Z)** — tri naturel insensible à la casse et aux accents (`SRV-2` avant `SRV-10`, symboles `_` en tête).
  - **Nom (Z → A)** — ordre naturel inverse sur les connexions et sous-dossiers.
  - **Protocole (A → Z)** — regroupement alphabétique par protocole puis nom naturel A → Z (sous-dossiers triés A → Z).
  - **Dernière connexion** — connexions les plus récemment utilisées d'abord (jamais connectées en dernier, départagées A → Z ; sous-dossiers triés A → Z).
  - Positionnement adaptatif gauche/droite et haut/bas dans la fenêtre, en-tête *« Dossier & sous-dossiers »*, indicateur **`✓`** sur l'ordre actif.
- **Isolation stricte des dossiers frères** :
  - Le tri s'applique en **une transaction SQLite atomique** au dossier ciblé et à tous ses sous-dossiers descendants (avec protection anti-cycle), sans modifier ni les dossiers frères, ni les parents, ni la racine.
  - Les connexions prioritaires (`⚡`) restent toujours regroupées en tête de chaque dossier tout en respectant l'ordre sélectionné entre elles.
  - Les sous-dossiers directs du sous-arbre voient aussi leur `sort_order` recalculé pour rester cohérents avec l'ordre d'affichage et le glisser-déposer.
- **Persistance `.mvault` rétrocompatible & Verrou Administrateur** :
  - Ajout du champ optionnel `sort_mode` sur `Folder` (préservé également lors des exports/imports JSON v2).
  - Migration SQLite douce (`ALTER TABLE folders ADD COLUMN sort_mode TEXT NULL` uniquement si absente) : les anciens coffres `.mvault` s'ouvrent sans erreur en lecture seule comme en lecture/écriture.
  - Sur un coffre partagé protégé par **Verrou Administrateur**, le tri récursif demande le mot de passe Administrateur avant d'être appliqué.

## Tests & garde-fous

- Nouveaux tests unitaires Rust (`crates/malvision-vault/tests/folder_sort_recursive.rs`) : récursivité, isolation des frères, persistance après réouverture, migration douce d'un ancien `.mvault` sans colonne `sort_mode`, et application du Verrou Administrateur.
- Nouveaux tests unitaires Node (`apps/desktop/tests/folderSort.test.mjs`) : validation des 4 modes (tri naturel `SRV-2 < SRV-10`, accents français), conservation des connexions prioritaires en tête, et isolation stricte entre dossiers frères.
