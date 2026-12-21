# Malvision v2.0.7

Correctif majeur de performance et d'empreinte mémoire : chute drastique de l'usage CPU/RAM de `WebView2 Processus GPU` au repos, élimination du lag souris et du scintillement de curseur, teardown COM/OLE déterministe de `MsTscAx` et réduction de la RAM résidente du processus natif `Malvision.exe`.

## Performance GPU WebView2 & fluidité curseur

- **Éradication des repaints GPU continus (~11,5 % → ~0 % au repos)** : suppression des 4 orbes `filter: blur(88px)` + `will-change: transform` animés en boucle (`auroraDriftA..D`), du filtre SVG `<feTurbulence numOctaves="3">` plein-écran et des animations infinies `status-pulse` / `animate-pulse` sur les pastilles de statut et transferts.
- **Fin des `backdrop-filter` imbriqués** : les surfaces fixes (`Sidebar`, `TabBar`, `Cockpit`, cartes, pilules) utilisent désormais des surfaces semi-translucides calibrées à bordures spéculaires identiques en rendu *Liquid Glass* mais sans coût de flou permanent. `backdrop-filter` (≤ 14 px) est strictement réservé aux surfaces flottantes majeures (modales `.lg-modal` et menus `.lg-menu`), sans double flou sur le voile de fond ni sur les popovers.
- **Transitions ciblées** : remplacement de tous les `transition-all` par des propriétés ciblées (`transition-colors`, `transition-opacity`, `transition-transform`, `transition-[width]`).
- **Suppression du scintillement pointeur ↔ curseur texte (`I-beam`)** : application explicite de `cursor: default; user-select: none;` sur la racine et le chrome de l'UI, avec réactivation `cursor: text; user-select: text;` uniquement sur les champs éditables (`input`, `textarea`, `[contenteditable]`), le terminal `xterm.js` et les zones `.allow-select`.

## IPC, `ResizeObserver` & sondes réseau

- **Dédoublonnage entier strict des bounds Win32 / WebView2** : nouveau garde-fou partagé `boundsGuard.ts` (`Math.round` + comparaison `(x, y, width, height, visible, windowLabel)`), suppression de l'écouteur `win.onMoved` inutile sur les vues RDP, réconciliation dédoublonnée `rdpSetVisibleSessions` / `webSetVisibleSessions` et garde-fous côté Rust (`RdpBoundsTracker`, `WebSessionManager::try_update_bounds`).
- **Batching des sondes UP/DOWN & mémoïsation React** : regroupement des mises à jour `net:probe-results` toutes les **500 ms** (`probeBatcher.ts`), émission Rust filtrée aux seuls changements réels (`upsert_results_changed`), lecture directe par connexion pour sondes/WoL sans clonage du workspace complet, et `React.memo` sur `TreeNode`, `ConnectionTreeRow`, `CockpitTableRow` et `ConnectionCard`.

## Mémoire native `Malvision.exe` & durcissement Win32 `MsTscAx`

- **Teardown COM/OLE déterministe** : à la déconnexion, erreur ou fermeture d'un onglet RDP, `RdpNativeHost::disconnect_and_destroy()` exécute désormais `Disconnect()`, `IOleInPlaceObject::UIDeactivate()` / `InPlaceDeactivate()`, `IOleObject::Close(OLECLOSE_NOSAVE)`, `IOleObject::SetClientSite(None)`, le retrait du sous-classement Win32, `DestroyWindow()`, `CoFreeUnusedLibraries()`, `HeapCompact()` et `SetProcessWorkingSetSizeEx(-1, -1)`. Les hôtes RDP déconnectés ne restent plus jamais en mémoire fantôme.
- **Bornage des caches bitmap RDP** : configuration explicite de `BitmapPersistence = 0` et des caches virtuels `MsTscAx` (`4 / 6 / 8 / 8 Mo` au lieu des valeurs par défaut Windows `10 / 20 / 30 / 30 Mo`).
- **Clipping Win32 propre** : sous-classement retournant `1` sur `WM_ERASEBKGND`, `WS_CLIPCHILDREN | WS_CLIPSIBLINGS` sur le contrôle interne `MsTscAx`, `SWP_NOACTIVATE` conservé et suppression des `EnumChildWindows` / `RedrawWindow(RDW_ALLCHILDREN)` redondants pendant le redimensionnement.
- **Argon2id & SQLite** : restitution explicite du Working Set Windows après dérivation Argon2id (64 MiB), `PRAGMA cache_size = -1024` (1 MiB max par coffre ouvert, y compris en lecture seule) et `PRAGMA shrink_memory` au verrouillage d'un coffre.
