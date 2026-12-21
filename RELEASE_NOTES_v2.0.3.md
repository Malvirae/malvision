# Malvision v2.0.3

Cinq améliorations ciblées d'ergonomie, d'alignement optique, de focus clavier et de sécurité par coffre.

## 🎨 Ergonomie & Alignements

- **En-têtes alignés au pixel près** : la barre `+ Connexion` / `+ Dossier` de la sidebar et la barre `Accueil` / onglets partagent désormais exactement la même hauteur (`56px`) et le même axe vertical central, qu'il y ait 0 ou plusieurs sessions ouvertes.
- **Alignement optique interne des onglets et du récap de session** : unification des hauteurs, `leading-none` et `inline-flex items-center` entre les pastilles `ProtocolBadge`, les points de statut, les titres, les adresses `host:port` monospace, le badge `Prête` et le bouton `×`.
- **Vrai nom du coffre personnel partout** : les filtres de la sidebar, sélecteurs de dossiers, badges `is_personal_in_shared`, inspecteur et palette affichent désormais le nom réel de votre coffre personnel (au lieu de `Perso` codé en dur), avec troncature propre et infobulle.

## 🔐 Sécurité sélective par coffre

- **Option `Verrouiller au verrouillage du PC (Win+L)` par coffre** : disponible dans **Gestion des coffres → Sécurité** (y compris pour un coffre partagé en lecture seule, stockage local `vaults.json` avec rétrocompatibilité par défaut à `true`).
  - Lors d'un verrouillage Windows (`Win+L`), seuls les coffres activés sont verrouillés. Si au moins un coffre reste déverrouillé, le Cockpit reste accessible sans afficher l'écran global `AppLockScreen`.
  - Le verrouillage manuel (`🔒` / `Ctrl+Shift+L` / Tray) continue de verrouiller **tous** les coffres sans exception.

## ⌨️ Focus clavier

- **Focus automatique dans `CommandPalette` par-dessus RDP / Web / SSH** : lors de l'ouverture de la palette (ou du masquage d'une surface native active), Malvision restitue explicitement le focus clavier Win32 à la WebView principale puis focalise immédiatement le champ de recherche (et floute `xterm.js` lorsqu'une session SSH est recouverte).

## 🔒 Isolation OTA v1 / v2

- Cette release est publiée avec `--latest=false` afin que `/releases/latest` reste épinglé sur la dernière version v1 (`v1.0.11`).
- Intégrité **SHA-256** vérifiée sur chaque téléchargement OTA avant installation.
