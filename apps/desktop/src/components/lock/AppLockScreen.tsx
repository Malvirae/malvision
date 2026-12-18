import { useMemo, useState } from "react";
import { AlertTriangle, Lock, LockOpen, ShieldAlert, User, Users } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { api } from "../../lib/api";
import type { VaultSummary, WorkspaceSnapshot } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

interface AppLockScreenProps {
  vaults: VaultSummary[];
  onUnlocked: (snapshot: WorkspaceSnapshot) => void;
  onError: (msg: string) => void;
}

export function AppLockScreen({ vaults, onUnlocked, onError }: AppLockScreenProps) {
  const [passwords, setPasswords] = useState<Record<string, string>>({});
  const [busyId, setBusyId] = useState<string | null>(null);

  const availableVaults = useMemo(
    () => vaults.filter((v) => v.status !== "missing_file" && v.status !== "error"),
    [vaults],
  );
  const lockedPasswordVaults = useMemo(
    () => availableVaults.filter((v) => v.status === "locked" && v.has_password),
    [availableVaults],
  );
  const lockedLegacyVaults = useMemo(
    () => availableVaults.filter((v) => v.status === "locked" && !v.has_password),
    [availableVaults],
  );
  const hasUnlockedVault = availableVaults.some((v) => v.status === "unlocked");

  const handleUnlockOne = async (vault: VaultSummary) => {
    const pw = passwords[vault.id] ?? "";
    if (!pw) return;
    setBusyId(vault.id);
    const remainingOthers = lockedPasswordVaults.filter((v) => v.id !== vault.id).length;
    const isLast = remainingOthers === 0 && lockedLegacyVaults.length === 0;
    try {
      const ws = await api.unlockVault({
        vault_id: vault.id,
        password: pw,
        remember_on_this_pc: vault.remembered_on_pc,
        dismiss_app_lock: isLast,
        unlock_unprotected_others: false,
      });
      setPasswords((prev) => ({ ...prev, [vault.id]: "" }));
      onUnlocked(ws);
    } catch (err) {
      onError(String(err));
    } finally {
      setBusyId(null);
    }
  };

  const handleUnlockLegacyUnprotected = async () => {
    setBusyId("legacy");
    try {
      const ws = await api.unlockUnprotectedVaults();
      onUnlocked(ws);
    } catch (err) {
      onError(String(err));
    } finally {
      setBusyId(null);
    }
  };

  const handleContinueUnlocked = async () => {
    setBusyId("continue");
    try {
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
              Saisissez votre mot de passe maître pour reprendre l&apos;accès.
            </p>
          </div>
        </div>

        <div className="relative z-10 flex flex-col gap-2.5">
          {vaults.map((v) => {
            const Icon = v.kind === "shared" ? Users : User;
            const isOffline = v.status === "missing_file" || v.status === "error";
            const needsPassword = v.status === "locked" && v.has_password;
            const isLegacyLocked = v.status === "locked" && !v.has_password;
            const statusBadge = isOffline ? (
              <PillBadge tone="rose">
                <AlertTriangle className="w-2.5 h-2.5 mr-1 inline" />
                Hors ligne
              </PillBadge>
            ) : v.status === "unlocked" ? (
              <PillBadge tone="emerald">Déverrouillé</PillBadge>
            ) : v.has_password ? (
              <PillBadge tone="indigo">Protégé</PillBadge>
            ) : (
              <PillBadge tone="amber">Sans mot de passe</PillBadge>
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

                {needsPassword && (
                  <form
                    className="flex items-center gap-2"
                    onSubmit={(e) => {
                      e.preventDefault();
                      void handleUnlockOne(v);
                    }}
                  >
                    <input
                      type="password"
                      autoFocus={lockedPasswordVaults[0]?.id === v.id}
                      value={passwords[v.id] ?? ""}
                      onChange={(e) =>
                        setPasswords((prev) => ({ ...prev, [v.id]: e.target.value }))
                      }
                      placeholder="Mot de passe maître…"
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
                  </form>
                )}

                {isLegacyLocked && (
                  <div className="flex items-center gap-2 text-[11px] text-amber-300/90">
                    <ShieldAlert className="w-3.5 h-3.5 shrink-0" />
                    <span>Coffre non protégé — définissez un mot de passe dans Gestion des coffres</span>
                  </div>
                )}
              </div>
            );
          })}
        </div>

        <div className="relative z-10 flex flex-col gap-2">
          {lockedLegacyVaults.length > 0 && (
            <Button
              variant={lockedPasswordVaults.length === 0 ? "primary" : "secondary"}
              size="md"
              disabled={busyId !== null}
              icon={<LockOpen className="w-4 h-4" />}
              onClick={() => void handleUnlockLegacyUnprotected()}
              className="w-full"
            >
              Déverrouiller sans mot de passe
            </Button>
          )}
          {hasUnlockedVault && (
            <Button
              variant="secondary"
              size="md"
              disabled={busyId !== null}
              onClick={() => void handleContinueUnlocked()}
              className="w-full"
            >
              Accéder aux coffres déverrouillés
            </Button>
          )}
        </div>
      </div>
    </div>
  );
}
