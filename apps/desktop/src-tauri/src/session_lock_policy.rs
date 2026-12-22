use malvision_vault::VaultManager;

use crate::state::UiSettings;

pub const WM_WTSSESSION_CHANGE_MSG: u32 = 0x02B1;
pub const WTS_CONSOLE_DISCONNECT_EVT: usize = 2;
pub const WTS_REMOTE_DISCONNECT_EVT: usize = 4;
pub const WTS_SESSION_LOCK_EVT: usize = 7;

pub const WM_POWERBROADCAST_MSG: u32 = 0x0218;
pub const PBT_APMSUSPEND_EVT: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockTrigger {
    Manual,
    TrayMinimize,
    WindowsSessionLock,
    WindowsConsoleDisconnect,
    WindowsRemoteDisconnect,
    SystemSuspend,
    IdleTimeout,
}

impl LockTrigger {
    #[must_use]
    pub const fn reason_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::TrayMinimize => "tray",
            Self::WindowsSessionLock => "windows_lock",
            Self::WindowsConsoleDisconnect => "console_disconnect",
            Self::WindowsRemoteDisconnect => "remote_disconnect",
            Self::SystemSuspend => "system_suspend",
            Self::IdleTimeout => "idle_timeout",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockOutcome {
    pub locked_count: usize,
    pub remaining_unlocked: usize,
    pub should_show_lock_screen: bool,
}

#[must_use]
pub const fn classify_system_lock_event(msg: u32, wparam: usize) -> Option<LockTrigger> {
    match (msg, wparam) {
        (WM_WTSSESSION_CHANGE_MSG, WTS_SESSION_LOCK_EVT) => Some(LockTrigger::WindowsSessionLock),
        (WM_WTSSESSION_CHANGE_MSG, WTS_CONSOLE_DISCONNECT_EVT) => {
            Some(LockTrigger::WindowsConsoleDisconnect)
        }
        (WM_WTSSESSION_CHANGE_MSG, WTS_REMOTE_DISCONNECT_EVT) => {
            Some(LockTrigger::WindowsRemoteDisconnect)
        }
        (WM_POWERBROADCAST_MSG, PBT_APMSUSPEND_EVT) => Some(LockTrigger::SystemSuspend),
        _ => None,
    }
}

/// Évalue si le verrouillage d'inactivité doit se déclencher sur ce tick.
/// Retourne `(should_trigger_lock, next_locked_for_idle)`.
/// Lorsque `idle_lock_minutes == 0` ("Jamais"), retourne toujours `(false, false)`
/// même après un saut d'horloge de plusieurs heures suite à une mise en veille.
#[must_use]
pub const fn evaluate_idle_tick(
    idle_lock_minutes: u32,
    idle_secs: u64,
    already_locked_for_idle: bool,
) -> (bool, bool) {
    if idle_lock_minutes == 0 {
        return (false, false);
    }
    let threshold_secs = (idle_lock_minutes as u64) * 60;
    if idle_secs >= threshold_secs {
        (!already_locked_for_idle, true)
    } else {
        (false, false)
    }
}

/// Politique pure de verrouillage des coffres selon le déclencheur et les réglages actifs.
pub fn apply_vault_lock_policy(
    mgr: &mut VaultManager,
    settings: &UiSettings,
    trigger: LockTrigger,
) -> LockOutcome {
    if mgr.registry().vaults().is_empty() {
        return LockOutcome {
            locked_count: 0,
            remaining_unlocked: 0,
            should_show_lock_screen: false,
        };
    }

    match trigger {
        LockTrigger::Manual => {
            let locked_count = mgr.lock_all_vaults();
            LockOutcome {
                locked_count,
                remaining_unlocked: mgr.unlocked_vault_count(),
                should_show_lock_screen: true,
            }
        }
        LockTrigger::TrayMinimize => {
            if !settings.lock_on_tray_minimize {
                return LockOutcome {
                    locked_count: 0,
                    remaining_unlocked: mgr.unlocked_vault_count(),
                    should_show_lock_screen: false,
                };
            }
            let locked_count = mgr.lock_all_vaults();
            LockOutcome {
                locked_count,
                remaining_unlocked: mgr.unlocked_vault_count(),
                should_show_lock_screen: true,
            }
        }
        LockTrigger::WindowsSessionLock
        | LockTrigger::WindowsConsoleDisconnect
        | LockTrigger::WindowsRemoteDisconnect
        | LockTrigger::SystemSuspend => {
            if !settings.lock_on_windows_lock {
                return LockOutcome {
                    locked_count: 0,
                    remaining_unlocked: mgr.unlocked_vault_count(),
                    should_show_lock_screen: false,
                };
            }
            let (locked_count, remaining_unlocked) = mgr.lock_vaults_on_pc_lock();
            LockOutcome {
                locked_count,
                remaining_unlocked,
                should_show_lock_screen: locked_count > 0 && remaining_unlocked == 0,
            }
        }
        LockTrigger::IdleTimeout => {
            if settings.idle_lock_minutes == 0 {
                return LockOutcome {
                    locked_count: 0,
                    remaining_unlocked: mgr.unlocked_vault_count(),
                    should_show_lock_screen: false,
                };
            }
            let (locked_count, remaining_unlocked) = mgr.lock_vaults_on_pc_lock();
            LockOutcome {
                locked_count,
                remaining_unlocked,
                should_show_lock_screen: locked_count > 0 && remaining_unlocked == 0,
            }
        }
    }
}
