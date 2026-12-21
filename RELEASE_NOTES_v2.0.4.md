# Malvision v2.0.4

Correctif critique pour les menus déroulants lorsqu'une session RDP est ouverte, affichage dynamique de la version complète dans l'interface et refonte épurée des cartes de gestion des coffres.

## Correctif critique — Menus déroulants & RDP (`MsTscAx`)

- **Surface RDP masquée désactivée côté Win32** : appel explicite à `EnableWindow(hwnd, FALSE)` avant `ShowWindow(SW_HIDE)` (et réactivation uniquement lorsque la surface redevient visible et non recouverte), usage de `SW_SHOWNOACTIVATE` / `SWP_NOACTIVATE` et restitution du focus parent uniquement si le contrôle RDP détenait réellement le focus.
- **Dédoublonnage strict des synchronisations de bounds** : les appels `set_bounds` / `hide` côté Rust (`host.rs`, `rdp_manager.rs`) ainsi que `rdpSyncBounds` / `webSyncBounds` côté React ignorent désormais les mises à jour identiques. Suppression du déclenchement `onFocusChanged` qui fermait instantanément les popups natifs.
- **Nouveaux sélecteurs Liquid Glass `<GlassSelect>`** : remplacement intégral des **18 `<select>` HTML natifs** dans toute l'application par un composant Portal (`document.body`, `z-[9999]`) avec retournement automatique vers le haut, navigation clavier (`↑`/`↓`/`Enter`/`Escape`), fermeture au clic extérieur et alignement contraint dans la barre latérale pour préserver l'airspace RDP/WebView2.

## Interface & Ergonomie

- **Version dynamique dans l'en-tête et les paramètres** : la pilule à côté du logo dans la barre de titre (`Titlebar`) et le sous-titre des paramètres affichent désormais automatiquement la vraie version complète (`appInfo.version`, ex. `2.0.4` en `font-mono-code tabular-nums`).
- **Cartes de gestion des coffres épurées (`VaultsModal`)** : structure stricte en **2 colonnes** gardant les boutons d'action toujours ancrés à droite, bouton `Détacher` converti en icône poubelle compacte danger verre, et hiérarchie visuelle en **3 lignes** (identité + 2 badges sobres max, chemin `.mvault` tronqué avec infobulle, et métadonnées secondaires compactes avec micro-icônes `ShieldCheck`, `KeyRound`, `LockOpen`, `Eye`).
