# Malvision v2.0.9

## Correctifs critiques RDP

- **Fin des déconnexions intempestives `Erreur d'ouverture de session RDP (-2)`** : dans `MsTscAx`, `OnLogonError` (`DISPID 22`) émet des codes informatifs (`<= 0`, dont `-2` `LOGON_MSG_SESSION_CONTINUE`, `-3`..`-7` et `0`) lors de la progression normale d'ouverture de session. Ces notifications sont désormais classifiées par `classify_logon_error` et ignorées comme informatives (zéro passage en état `Error`, zéro destruction d'hôte).
- **Gestion non destructive des avertissements d'ouverture de session** : les codes positifs `OnLogonError` sont journalisés en `LogonNotice` non fatal et ne détruisent plus la session tant qu'un véritable `OnDisconnected` ou `OnFatalError` (`DISPID 10`) n'est pas reçu.
- **Protection contre les déconnexions pendant la reconnexion automatique** : `OnDisconnected` ignore désormais la destruction de l'hôte lorsque le contrôle ActiveX est encore en reconnexion active (`connection_state() == 2`), conformément au comportement de Malvision v1.

## Fluidité du curseur en session RDP

- **Restauration des caches bitmap natifs `MsTscAx`** : suppression du bridage introduit en `v2.0.7` (`BitmapPersistence = 0` et caches virtuels réduits à `4/6/8 Mo`), qui forçait le serveur distant à renvoyer des tuiles en permanence et dégradait la réactivité de la souris. Le nettoyage complet à la fermeture d'onglet reste garanti par `disconnect_and_destroy()`.
- **Activation ciblée de `SmartSizing`** : désactivé lorsque la résolution fixe 1:1 est utilisée (conservé uniquement en résolution dynamique ou personnalisée hors multi-écrans), évitant un stretch-blit logiciel inutile.

## Optimisation WebView2 GPU & CPU au repos (consolidée depuis v2.0.8)

- **Fenêtre principale et fenêtres détachées opaques (`transparent: false`, `#05070D`)** et arguments WebView2 allégés (`--disk-cache-size=33554432`), réduisant nettement l'allocation mémoire DWM / Processus GPU et les surcoûts de composition avec le HWND natif RDP.
- **Rendu *Obsidian Glass* léger** : fond statique appliqué directement sur `body`, bordures CSS natives (sans `mask-composite: exclude` ni `drop-shadow` permanents), terminal SSH DOM léger sans WebGL permanent et mise en pause de `cursorBlink` en arrière-plan.
- **0 % CPU au repos** : pause intelligente des sondes réseau, mémoïsation des listes et suppression des timers/repaints inutiles.

## Tests & Qualité

- Tests unitaires ajoutés pour `classify_logon_error` (codes informatifs `-2`, `-3`, `-4`, `-5`, `-6`, `-7`, `-1`, `-100`, `0` et codes positifs `1`, `2`, `3`, `4`, `42`).
- Conformité stricte anti-God-File (`OVER_400=0`), zéro `.unwrap()` / `.expect()` en production Rust, audit PE `0` DLL non-système et manifeste UAC `requireAdministrator` sur `Malvision-2.0.9-Setup.exe`.

> **Note de versionnement** : `v2.0.8` ayant déjà été publiée avec les optimisations WebView2, ce correctif incrémente la version en **`v2.0.9`** afin de garantir une montée OTA strictement croissante depuis `2.0.7` et `2.0.8`. Cette release reste publiée avec `--latest=false` afin de maintenir `v1.0.11` comme référence `/releases/latest` pour les postes Malvision v1.
