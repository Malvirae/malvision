# Malvision v2.0.11

## Politique de verrouillage unifiée & fin des verrouillages intempestifs

- **Cause racine corrigée** : le surveillant d'inactivité (`idle_lock_minutes`, 15 min par défaut) appelait brutalement `lock_all_vaults()` via `lock_application(&app, "idle")`, ignorant totalement le réglage individuel par coffre `lock_on_pc_lock = false`. De plus, en cas d'erreur de lecture du verrou `settings`, un repli silencieux vers `15` minutes était utilisé. Après un `Win+L` prolongé ou une mise en veille, les deux coffres finissaient donc verrouillés sur `AppLockScreen`.
- **Verrouillage sélectif unifié sur TOUS les événements automatiques** (`session_lock.rs`) :
  - `WTS_SESSION_LOCK` (`Win+L`), `WTS_CONSOLE_DISCONNECT`, `WTS_REMOTE_DISCONNECT`, `WM_POWERBROADCAST` (`PBT_APMSUSPEND` — veille / hibernation / veille moderne) et `IdleTimeout` passent désormais tous par la même politique pure `apply_vault_lock_policy`.
  - Un coffre configuré avec `lock_on_pc_lock = false` **reste déverrouillé** et `AppLockScreen` (`app:locked`) n'est **jamais** émis tant qu'au moins un coffre reste ouvert.
  - Fenêtre cachée `malvision-wts-lock` convertie en fenêtre top-level (`WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` au lieu de `HWND_MESSAGE`) pour recevoir fiablement les broadcasts `WM_POWERBROADCAST`.
- **Désactivation immédiate & fiable du verrouillage d'inactivité** :
  - Fallback sûr passé à `0` (« Jamais ») et évaluation pure `evaluate_idle_tick` garantissant que `idle_lock_minutes == 0` ne verrouille jamais (même après un saut d'horloge de plusieurs heures au réveil de veille).
  - Notification dynamique `settings_notify` lors d'un changement dans **Paramètres → Sécurité** : prise d'effet immédiate sans redémarrage.
  - Le verrouillage manuel (`🔒` / `Ctrl+Shift+L` / menu tray « Verrouiller Malvision ») verrouille toujours 100 % des coffres.
- **Traçabilité & transparence UI** :
  - Journalisation `tracing::info!("Vault lock triggered: reason=..., locked_count=..., remaining_unlocked=...")` sur chaque chemin de verrouillage.
  - Libellés clarifiés dans **Coffres → Sécurité** (*« Verrouiller au verrouillage / mise en veille du PC »*), **Paramètres → Sécurité** (*« Jamais (désactivé) »*) et messages de notification distincts pour veille / déconnexion de session / inactivité.

## Tests & Qualité

- 4 nouveaux tests unitaires Rust de non-régression (`session_lock_tests.rs`) : verrouillage sélectif sur `PBT_APMSUSPEND` et `WTS_CONSOLE_DISCONNECT`, immunité de `idle_lock_minutes = 0` après saut temporel +4 h, passage dynamique à `0` sans redémarrage, et verrouillage total manuel.
- Conformité stricte anti-God-File (`OVER_400=0`), zéro `.unwrap()` / `.expect()` en production Rust, audit PE `0` DLL non-système et manifeste UAC `requireAdministrator` sur `Malvision-2.0.11-Setup.exe`.

> Release publiée avec `--latest=false` afin de maintenir `v1.0.11` comme référence `/releases/latest` pour les postes Malvision v1.
