# Malvision v2.0.1

Une mise à jour centrée sur l'expérience utilisateur : des notes de version **richement formatées** dans les mises à jour OTA et un formulaire **AnyDesk / RustDesk** plus épuré.

## ✨ Nouveautés

- **Encart « Voici ce qui est neuf ! »** : lors d'une mise à jour OTA, les notes de version GitHub sont désormais affichées avec une mise en forme *Liquid Glass* lisible (titres stylisés, puces lumineuses, mise en valeur du **gras** et capsules `code`).
- **Ouverture proactive intelligente** : si une nouvelle version est détectée au lancement et que vous êtes sur le Cockpit sans session distante active au premier plan, la modale de mise à jour s'ouvre automatiquement avec les nouveautés (**Mettre à jour maintenant** ou **Plus tard**).
- **Écran « Quoi de neuf » post-mise à jour** : après une mise à jour vers une nouvelle version, un encart de bienvenue présente une seule fois les nouveautés de la version installée.
- **Bouton « Notes de version »** : disponible à tout moment dans **Paramètres → À propos** pour relire le contenu de la version courante.

## 🎨 Améliorations d'interface

- **Formulaire AnyDesk & RustDesk épuré** : le champ `Utilisateur` est masqué (et non enregistré) pour ces deux protocoles, offrant une ligne d'authentification équilibrée en 2 colonnes (**Identifiant lié** + **Mot de passe d'accès non surveillé**).
- **ID distant pleine largeur** : le champ **ID distant AnyDesk / RustDesk** dispose désormais de toute la largeur de sa section.
- **Accordéon « Options avancées »** : le champ `Arguments additionnels` est rangé dans un accordéon discret, fermé par défaut à la création et ouvert automatiquement en édition s'il contient des arguments.
- **Inspecteur harmonisé** : la ligne `Utilisateur` reste masquée dans l'inspecteur pour AnyDesk / RustDesk lorsqu'elle est vide.
- **Switches *Liquid Glass*** : remplacement des dernières cases à cocher natives de la modale de connexion (`Connexion prioritaire` et `Supprimer le mot de passe inline existant`) par le composant `ToggleSwitch`.

## 🔒 Sécurité & Fiabilité

- **Isolation OTA v1 / v2 maintenue** : cette release est publiée avec `--latest=false` afin que `/releases/latest` reste épinglé sur la branche `v1-legacy`.
- **Intégrité SHA-256 stricte** : chaque téléchargement OTA vérifie son empreinte cryptographique (`digest` GitHub ou `SHA256SUMS.txt`) avant toute installation par-dessus.
