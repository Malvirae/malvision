# Malvision v2.0.13

## Correctif visuel — Fond *Liquid Glass* statique (Clair & Sombre)

- **Cause racine corrigée** : suppression des styles inline `style="background:#05070D;color:#F4F6FB"` présents sur `<html>` et `<body>` dans `index.html`, dont le raccourci `background` écrasait à la fois `--bg-app` et `background-image` (`radial-gradient`) dans `theme.css` (fond noir uni en mode clair et perte des halos aurora en mode sombre).
- **Palette statique restaurée (0 % CPU GPU au repos)** :
  - **Mode sombre** : base bleu-nuit profond (`#0A0F1D` + `linear-gradient` `#0D1426 → #090E1B → #0A1120`) et 3 halos `radial-gradient` statiques (indigo, cyan, violet).
  - **Mode clair** : base perle gris-bleu lumineuse (`#E6ECF7` + `linear-gradient` `#EDF2FB → #E6ECF7 → #E2E9F6`) et 3 halos pastel statiques (bleu ciel, cyan doux, lavande), zéro zone noire.
  - Zéro animation CSS infinie, zéro `filter: blur(...)`, zéro `will-change`, zéro `feTurbulence` et zéro `backdrop-filter` imbriqué.
- **Synchronisation du fond natif Tauri** : alignement de `backgroundColor` (`tauri.conf.json`) sur `#0A0F1D` et appel automatique à `set_background_color` sur la fenêtre principale et les fenêtres détachées au démarrage et à chaque bascule clair ↔ sombre (suppression des flashs noirs au redimensionnement).
- **Lisibilité affinée** : contraste ajusté sur le bouton de mise à jour (`Titlebar`) et les compteurs UP/DOWN (`StatusBar`) pour les deux thèmes.

## Garde-fous & tests

- Nouveau test de non-régression [themeBackdrop.test.mjs](apps/desktop/tests/themeBackdrop.test.mjs) garantissant l'absence de `background` inline dans `index.html`, la présence des dégradés statiques clair/sombre dans `theme.css` et l'absence de règles GPU coûteuses (`infinite`, `will-change`, `feTurbulence`, `filter: blur`).
