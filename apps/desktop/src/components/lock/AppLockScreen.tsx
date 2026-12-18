import { useMemo, useState } from "react";
import { AlertTriangle, Lock, LockOpen, User, Users } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { api } from "../../lib/api";
import type { VaultSummary, WorkspaceSnapshot } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { ToggleSwitch } from "../ui/ToggleSwitch";

interface AppLockScreenProps {
  vaults: VaultSummary[];
  onUnlocked: (snapshot: WorkspaceSnapshot) => void;
  onError: (msg: string) => void;
}

export function AppLockScreen({ vaults, onUnlocked, onError }: AppLockScreenProps) {
  const [manualMode, setManualMode] = useState(false);
  const [passwords, setPasswords] = useState<Record<string, string>>({});
  const [rememberMap, setRememberMap] = useState<Record<string, boolean>>(() => {
    const init: Record<string, boolean> = {};
    for (const v of vaults) init[v.id] = v.remember_on_this_pc;
    return init;
  });
  const [busyId, setBusyId] = useState<string | null>(null);

  const availableVaults = useMemo(
    () => vaults.filter((v) => v.status !== "missing_file" && v.status !== "error"),
    [vaults],
  );
  const hasPasswordVaults = availableVaults.some((v) => v.protection === "master_password");
  const allAutoUnlockable =
    availableVaults.length > 0 && availableVaults.every((v) => v.can_auto_unlock || v.status === "unlocked");

  const vaultsRequiringPassword = useMemo(() => {
    if (!manualMode) {
      return availableVaults.filter((v) => v.status === "locked" && !v.can_auto_unlock);
    }
    return availableVaults.filter(
      (v) => v.status === "locked" && v.protection === "master_password",
    );
  }, [availableVaults, manualMode]);

  const canContinuePartial = availableVaults.some(
    (v) => v.status === "unlocked" || v.can_auto_unlock,
  );

  const handleQuickUnlock = async () => {
    setBusyId("quick");
    try {
      const ws = await api.unlockRememberedVaults();
      onUnlocked(ws);
    } catch (err) {
      onError(String(err));
    } finally {
      setBusyId(null);
    }
  };

  const handleUnlockOne = async (vault: VaultSummary) => {
    const pw = passwords[vault.id] ?? "";
    if (!pw) return;
    setBusyId(vault.id);
    const remainingOthers = vaultsRequiringPassword.filter((v) => v.id !== vault.id).length;
    const isLast = remainingOthers === 0;
    try {
      const ws = await api.unlockVault({
        vault_id: vault.id,
        password: pw,
        remember_on_this_pc: rememberMap[vault.id] ?? vault.remember_on_this_pc,
        dismiss_app_lock: isLast,
        unlock_remembered_others: isLast,
      });
      setPasswords((prev) => ({ ...prev, [vault.id]: "" }));
      onUnlocked(ws);
    } catch (err) {
      onError(String(err));
    } finally {
      setBusyId(null);
    }
  };

  const handleContinueAvailable = async () => {
    setBusyId("continue");
    try {
      await api.unlockRememberedVaults();
      const ws = await api.dismissAppLock();
      onUnlocked(ws);
    } catch (err) {
      onError(String(err));
    } finally {
      setBusyId(null);
    }
  };

  return (
    <div className="relative flex-1 h-full overflow-y-auto px-6 py-8 flex items-center justify-center">
      <div className="lg-modal w-full max-w-lg rounded-[26px] p-7 flex flex-col gap-5">
        <div className="relative z-10 flex flex-col items-center text-center gap-3">
          <div className="relative">
            <div className="lg-card h-16 w-16 rounded-2xl flex items-center justify-center">
              <img src={malvisionLogo} alt="Malvision" className="relative z-10 w-9 h-9 object-contain" />
            </div>
            <div className="absolute -bottom-1.5 -right-1.5 h-7 w-7 rounded-full bg-indigo-500 border-2 border-[var(--bg-app)] flex items-center justify-center shadow-[0_0_16px_rgba(99,102,241,0.75)]">
              <Lock className="w-3.5 h-3.5 text-white" />
            </div>
          </div>
          <div>
            <h1 className="text-xl font-semibold tracking-tight text-[var(--text-primary)]">
              Malvision est verrouillé
            </h1>
            <p className="text-xs text-[var(--text-secondary)] mt-1">
              Vos coffres et sessions sont protégés
            </p>
          </div>
        </div>

        <div className="relative z-10 flex flex-col gap-2">
          {vaults.map((v) => {
            const Icon = v.kind === "shared" ? Users : User;
            const needsInput = vaultsRequiringPassword.some((x) => x.id === v.id);
            const isOffline = v.status === "missing_file" || v.status === "error";
            const statusBadge = isOffline ? (
              <PillBadge tone="rose">
                <AlertTriangle className="w-2.5 h-2.5 mr-1 inline" />
                Hors ligne
              </PillBadge>
            ) : v.status === "unlocked" ? (
              <PillBadge tone="emerald">Déverrouillé</PillBadge>
            ) : v.can_auto_unlock && v.protection === "master_password" ? (
              <PillBadge tone="indigo">Mémorisé</PillBadge>
            ) : v.can_auto_unlock ? (
              <PillBadge tone="neutral">Ouverture directe</PillBadge>
            ) : (
              <PillBadge tone="amber">Mot de passe requis</PillBadge>
            );

            return (
              <div
                key={v.id}
                className="rounded-2xl bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2.5"
              >
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-2 min-w-0">
                    <Icon className="w-4 h-4 text-[var(--accent-hover)] shrink-0" />
                    <span className="text-xs font-semibold text-[var(--text-primary)] truncate">
                      {v.name}
                    </span>
                    <span className="text-[10px] text-[var(--text-muted)] shrink-0">
                      {v.kind === "shared" ? "Partagé" : "Personnel"}
                    </span>
                  </div>
                  {statusBadge}
                </div>

                {needsInput && (
                  <form
                    className="flex flex-col gap-2"
                    onSubmit={(e) => {
                      e.preventDefault();
                      void handleUnlockOne(v);
                    }}
                  >
                    <div className="flex items-center gap-2">
                      <input
                        type="password"
                        autoFocus={vaultsRequiringPassword[0]?.id === v.id}
                        value={passwords[v.id] ?? ""}
                        onChange={(e) =>
                          setPasswords((prev) => ({ ...prev, [v.id]: e.target.value }))
                        }
                        placeholder="Mot de passe du coffre…"
                        className="flex-1 min-w-0 h-8 px-3 rounded-xl glass-input text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
                      />
                      <Button
                        type="submit"
                        size="sm"
                        variant="primary"
                        disabled={busyId !== null || !(passwords[v.id] ?? "")}
                        icon={<LockOpen className="w-3 h-3" />}
                      >
                        Déverrouiller
                      </Button>
                    </div>
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-[11px] text-[var(--text-secondary)]">
                        Se souvenir sur ce PC
                      </span>
                      <ToggleSwitch
                        checked={rememberMap[v.id] ?? v.remember_on_this_pc}
                        ariaLabel={`Se souvenir de ${v.name} sur ce PC`}
                        onChange={(checked) =>
                          setRememberMap((prev) => ({ ...prev, [v.id]: checked }))
                        }
                      />
                    </div>
                  </form>
                )}
              </div>
            );
          })}
        </div>

        <div className="relative z-10 flex flex-col gap-2">
          {allAutoUnlockable && !manualMode ? (
            <>
              <Button
                variant="primary"
                size="md"
                disabled={busyId !== null}
                icon={<LockOpen className="w-4 h-4" />}
                onClick={() => void handleQuickUnlock()}
                className="w-full"
              >
                Déverrouiller Malvision
              </Button>
              {hasPasswordVaults && (
                <button
                  type="button"
                  onClick={() => setManualMode(true)}
                  className="self-center text-[11px] text-[var(--text-muted)] hover:text-[var(--text-primary)] cursor-pointer mt-1"
                >
                  Saisir un mot de passe manuellement
                </button>
              )}
            </>
          ) : (
            <>
              {canContinuePartial && (
                <Button
                  variant="secondary"
                  size="md"
                  disabled={busyId !== null}
                  onClick={() => void handleContinueAvailable()}
                  className="w-full"
                >
                  Accéder aux coffres disponibles
                </Button>
              )}
              {allAutoUnlockable && manualMode && (
                <button
                  type="button"
                  onClick={() => setManualMode(false)}
                  className="self-center text-[11px] text-[var(--text-muted)] hover:text-[var(--text-primary)] cursor-pointer"
                >
                  Utiliser l&apos;accès mémorisé sur ce PC
                </button>
              )}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
