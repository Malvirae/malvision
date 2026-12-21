# Malvision v2.0.8

Optimisation approfondie de la mémoire GPU de `WebView2` et du CPU au repos du renderer / gestionnaire WebView2, sans désactiver l'accélération matérielle.

## Réduction majeure de la RAM du `WebView2 Processus GPU`

- **Suppression des masques `mask-composite: exclude`** : remplacement des bordures pseudo-élément `::after` utilisant `-webkit-mask-composite: xor` / `mask-composite: exclude` sur toutes les surfaces `.lg-island`, `.lg-card`, `.lg-pill`, `.lg-tab-active`, `.lg-modal` et `.lg-menu` par des bordures CSS spéculaires natives. Élimine l'allocation de dizaines de RenderPass et textures alpha dédiées dans Skia/Viz.
- **Un seul calque de fond racine** : le dégradé statique Aurora est désormais appliqué directement sur `body`, supprimant le calque plein écran `fixed inset-0` séparé (`AmbientBackdrop`).
- **Ombres & filtres allégés** : réduction des rayons de flou `box-shadow` (≤ 32 px) et suppression des filtres `drop-shadow(...)` sur les icônes étoiles favorites ainsi que du `maskImage` dynamique sur la barre des coffres (`SidebarScopeBar`).
- **Fenêtre opaque & WebView2 allégé** : configuration explicite `"transparent": false`, `"backgroundColor": "#05070D"` et `--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disk-cache-size=33554432` sur la fenêtre principale, les fenêtres détachées et les onglets Web (accélération GPU conservée).

## Éradication du CPU au repos (Renderer & Gestionnaire WebView2)

- **Terminal SSH `xterm.js` ultra-léger** : suppression du `WebglAddon` permanent (plus de contexte WebGL2 / écritures de cache shader disque en continu), utilisation du renderer DOM natif de `xterm.js` v6, pause automatique de `cursorBlink` dès que le terminal perd le focus, est obscurci ou que la fenêtre est masquée (`terminalGuard.ts`), dédoublonnage `(cols, rows)` sur `ResizeObserver` et `.dispose()` explicite de tous les addons à la fermeture.
- **Observers & hooks React stabilisés** : `useMemo` dans `Sidebar` et `SidebarScopeBar`, suppression du `ResizeObserver` de `SidebarScopeBar`, contrôle d'égalité dans `SegmentedControl` et stabilisation par ref dans `useKeyboardShortcuts`.
- **Sondes réseau intelligentes & épurées** : plancher relevé à **30 s**, mise en pause automatique lorsque la fenêtre principale est minimisée/masquée ou qu'une session RDP est en plein écran, lecture SQLite légère (`list_unlocked_connections()` sans clonage de `merged_workspace()`) et purge automatique des entrées obsolètes (`prune_stale`).
