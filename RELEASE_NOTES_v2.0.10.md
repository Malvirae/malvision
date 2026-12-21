# Malvision v2.0.10

## Performance native `Malvision.exe` & fluidité curseur RDP

- **Fin de la tempête `WM_INPUT` / `RDW_INTERNALPAINT` sur le thread UI principal (`tao`)** : activation de `.device_event_filter(tauri::DeviceEventFilter::Always)` pour retirer `RegisterRawInputDevices` de `tao` (`RIDEV_REMOVE`). Le thread principal n'est plus réveillé dans `NtUserGetMessage` à chaque paquet souris (500–1 000 Hz) et ne lutte plus contre `MsTscAx`.
- **Garde `WM_SETCURSOR` sur la fenêtre parente** : sous-classement idempotent (`parent_cursor_guard_proc`) retournant `0` dès que `WM_SETCURSOR` provient d'un HWND enfant (`MsTscAx` ou `WRY_WEBVIEW`), empêchant `tao` de réécrire le curseur et de déclencher un `RDW_INTERNALPAINT` continu.
- **Élimination du repli MSHTML/IE dans `AtlAxWin`** : suppression du CLSID `{3F859AA3-C2D4-4FAA-B0E4-FD0C9C4E5E3A}` (`CLASS_E_CLASSNOTAVAILABLE` `0x80040111` sur Windows 11). `RdpNativeHost::create()` instancie désormais `MsTscAx` via `CoCreateInstance` vérifié (`IMsRdpClient9`) puis l'attache via `AtlAxAttachControl` à un `AtlAxWin` vide (`PCWSTR::null()`), empêchant tout chargement accidentel de MSHTML et tout thread parasite.
- **Teardown COM/OLE aligné sur Malvision v1 & redimensionnement propre** : suppression de la double désactivation manuelle (`UIDeactivate`/`InPlaceDeactivate`/`Close`/`SetClientSite(None)`) et de la mutation directe du HWND interne (`GW_CHILD`) — `CAxHostWindow` gère désormais le redimensionnement et la destruction une seule fois.
- **Correction du trim Working Set intempestif** : `SetProcessWorkingSetSizeEx(-1, -1)` (`trim_after_all_rdp_closed()`) n'est plus jamais appelé tant qu'au moins une session RDP reste active, évitant l'éviction des pages mémoire actives et les saccades.

## AnyDesk & RustDesk — Lancement direct & mot de passe automatique

- **Zéro onglet fantôme** : le lancement d'une connexion AnyDesk ou RustDesk depuis l'arborescence, le Cockpit, l'inspecteur, la palette de commandes ou le menu contextuel ouvre directement l'application externe (avec anti-rebond de 800 ms et notification toast discrète), met à jour `last_connected_at` et ne crée aucun onglet dans `TabBar`. `open_session` refuse également ces protocoles côté Rust pour ne pas les compter dans les sessions actives ni à la confirmation de fermeture.
- **Mot de passe automatique par défaut** :
  - **AnyDesk** : injection sécurisée via `stdin` (`--with-password`, invisible dans `argv`).
  - **RustDesk** : transmission automatique via `--password` activée par défaut (avec migration unique pour les profils existants ayant encore l'ancien défaut `false`). Un interrupteur dans **Paramètres → Sécurité** permet de revenir à tout moment au mode presse-papiers sécurisé.
- **Actions rapides 1 clic** : copie directe de l'ID distant (`ID distant` / `Copier l'ID distant`) et du mot de passe dans l'inspecteur et le menu contextuel.

## Tests & Qualité

- Nouveaux tests unitaires Rust (`state_tests.rs` migration `allow_rustdesk_cli_password`, `rdp_and_external.rs` modes RustDesk défaut/vide/désactivé & AnyDesk) et Node (`externalLaunchGuard.test.mjs`).
- Conformité stricte anti-God-File (`OVER_400=0`), zéro `.unwrap()` / `.expect()` en production Rust, audit PE `0` DLL non-système et manifeste UAC `requireAdministrator` sur `Malvision-2.0.10-Setup.exe`.

> Release publiée avec `--latest=false` afin de maintenir `v1.0.11` comme référence `/releases/latest` pour les postes Malvision v1.
