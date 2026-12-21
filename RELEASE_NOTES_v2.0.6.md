# Malvision v2.0.6

Correctif critique pour la transmission du domaine des identifiants partagés liés aux connexions RDP (`MsTscAx` / `mstsc`), et ajout d'une sauvegarde automatique obligatoire avant tout import `malvision.db` avec restauration en 1 clic.

## Correctif critique — Domaine des identifiants partagés liés (RDP)

- **Domaine transmis sur tous les chemins RDP** : la résolution d'identifiant lié (`credential_id` ou surcharge personnelle) transmet désormais systématiquement `domain` en plus de `username` et `password`, y compris lorsqu'une connexion personnelle référence une clé d'un coffre partagé.
- **Priorité stricte & découpage `DOMAINE\utilisateur`** :
  1. Domaine explicite non vide de l'identifiant lié,
  2. Sinon domaine extrait du préfixe `DOMAINE\utilisateur` dans le `username` de l'identifiant lié,
  3. Sinon domaine explicite de la connexion ou extrait de son `username` inline.
- **Normalisation `resolve_rdp_identity`** : gestion propre des formats `ALOACLI\Aloadm!n`, `.\Administrateur`, `admin@client.local` et `AzureAD\axel@aloa.fr`, sans jamais générer de double domaine (`DOMAINE\DOMAINE\user`), appliquée dans `MsTscAx` (`put_Domain` / `put_UserName`) et `mstsc.exe` multi-écrans.
- **Affichage cohérent dans `Identifiants & Secrets`** : évite le double affichage du préfixe de domaine lorsqu'il est déjà présent dans le nom d'utilisateur.

## Sécurité import v1 — Sauvegarde obligatoire & restauration en 1 clic

- **Sauvegarde automatique préalable bloquante** : avant toute écriture issue de `malvision.db`, exécution d'un `PRAGMA wal_checkpoint(TRUNCATE)` puis création d'une copie vérifiée (taille exacte + empreinte **SHA-256**) nommée `<coffre>_pre-import-v1_YYYYMMDD-HHMMSS.mvault` dans `backups/` à côté du coffre (avec repli automatique vers `<data_dir>/backups/` en cas de restriction SMB). Si la sauvegarde échoue, l'import est immédiatement annulé sans modifier le coffre.
- **Rotation conservatrice** : au moins les **20 dernières sauvegardes** `pre-import-v1` sont conservées par coffre.
- **Expérience Paramètres → Import / Export** : mention explicite de la sauvegarde obligatoire avant l'import, puis encart récapitulatif affichant le chemin exact de la sauvegarde avec deux boutons : **`Ouvrir le dossier`** (Explorateur Windows sélectionné sur le fichier) et **`Restaurer avant l'import`** (avec confirmation explicite et respect du Verrou Administrateur).
- **Protection anti path-traversal** : les commandes de restauration et d'ouverture de dossier n'acceptent que des fichiers `.mvault` valides situés dans un répertoire `backups/` autorisé.
