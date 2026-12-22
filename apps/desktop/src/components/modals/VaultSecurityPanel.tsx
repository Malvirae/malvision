import { useState } from "react";
import { ChevronDown, ChevronRight, ShieldCheck } from "lucide-react";
import { api } from "../../lib/api";
import type { VaultSummary } from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { ToggleSwitch } from "../ui/ToggleSwitch";

interface VaultSecurityPanelProps {
  vault: VaultSummary;
  globalWinLockEnabled: boolean;
  onUpdated: () => Promise<void>;
  onToast: (title: string, tone: "info" | "success" | "warning" | "error", detail?: string) => void;
}

export function VaultSecurityPanel({
  vault,
  globalWinLockEnabled,
  onUpdated,
  onToast,
}: VaultSecurityPanelProps) {
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [adminPassword, setAdminPassword] = useState("");
  const [rememberEnable, setRememberEnable] = useState(true);

  const [adminOpen, setAdminOpen] = useState(false);
  const [guardMasterPw, setGuardMasterPw] = useState("");
  const [guardCurrentAdmin, setGuardCurrentAdmin] = useState("");
  const [guardNewAdmin, setGuardNewAdmin] = useState("");
  const [guardConfirmAdmin, setGuardConfirmAdmin] = useState("");
  const [busy, setBusy] = useState(false);

  const handleToggleLockOnPcLock = async (enabled: boolean) => {
    setBusy(true);
    try {
      await api.setVaultLockOnPcLock(vault.id, enabled);
      await onUpdated();
      onToast(
        enabled ? "Verrouillage PC / veille activé" : "Verrouillage PC / veille désactivé",
        "success",
        enabled
          ? `${vault.name} se verrouillera sur Win+L, veille ou inactivité.`
          : `${vault.name} restera ouvert sur Win+L, veille et inactivité.`,
      );
    } catch (err) {
      onToast("Erreur réglage Win+L", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const lockOnPcLockControl = (
    <div className="flex flex-col gap-1.5 rounded-xl bg-[var(--bg-input)] border border-[var(--border-subtle)] px-3 py-2">
      <div className="flex items-center justify-between gap-3">
        <div>
          <div className="text-xs font-medium text-[var(--text-primary)]">
            Verrouiller au verrouillage / mise en veille du PC
          </div>
          <p className="text-[10.5px] text-[var(--text-muted)]">
            Désactivez pour garder ce coffre ouvert sur Win+L, veille ou inactivité.
          </p>
        </div>
        <ToggleSwitch
          checked={vault.lock_on_pc_lock}
          disabled={busy}
          ariaLabel="Verrouiller au verrouillage / mise en veille du PC"
          onChange={(checked) => void handleToggleLockOnPcLock(checked)}
        />
      </div>
      {!globalWinLockEnabled && (
        <p className="text-[10px] text-amber-300/90">
          Le verrouillage global Win+L est actuellement désactivé dans Réglages → Sécurité.
        </p>
      )}
    </div>
  );

  const handleToggleRemember = async (remember: boolean) => {
    setBusy(true);
    try {
      await api.setVaultRememberOnPc({ vault_id: vault.id, remember });
      await onUpdated();
      onToast(
        remember ? "Mémorisation activée" : "Mémorisation supprimée",
        "success",
        remember
          ? "Ce coffre s'ouvrira automatiquement au démarrage sur ce PC."
          : "La clé locale a été immédiatement supprimée de ce PC.",
      );
    } catch (err) {
      onToast("Erreur mémorisation", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleEnablePassword = async () => {
    if (newPassword.length < 8) {
      onToast("Mot de passe trop court", "error", "Minimum 8 caractères requis.");
      return;
    }
    if (newPassword !== confirmPassword) {
      onToast("Mots de passe différents", "error", "La confirmation ne correspond pas.");
      return;
    }
    setBusy(true);
    try {
      await api.changeVaultSecurity({
        vault_id: vault.id,
        mode: "enable",
        new_password: newPassword,
        remember_on_this_pc: rememberEnable,
      });
      setNewPassword("");
      setConfirmPassword("");
      await onUpdated();
      onToast("Mot de passe maître activé", "success", vault.name);
    } catch (err) {
      onToast("Erreur activation mot de passe", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleChangePassword = async () => {
    if (!currentPassword) {
      onToast("Mot de passe actuel requis", "error");
      return;
    }
    if (newPassword.length < 8) {
      onToast("Mot de passe trop court", "error", "Minimum 8 caractères requis.");
      return;
    }
    if (newPassword !== confirmPassword) {
      onToast("Mots de passe différents", "error", "La confirmation ne correspond pas.");
      return;
    }
    if (vault.has_admin_guard && !adminPassword) {
      onToast("Mot de passe Administrateur requis", "error");
      return;
    }
    setBusy(true);
    try {
      await api.changeVaultSecurity({
        vault_id: vault.id,
        mode: "change",
        current_password: currentPassword,
        new_password: newPassword,
        admin_password: vault.has_admin_guard ? adminPassword : null,
        remember_on_this_pc: null,
      });
      setCurrentPassword("");
      setNewPassword("");
      setConfirmPassword("");
      setAdminPassword("");
      await onUpdated();
      onToast("Mot de passe maître mis à jour", "success", vault.name);
    } catch (err) {
      onToast("Modification refusée", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSaveAdminGuard = async () => {
    if (!guardMasterPw) {
      onToast("Mot de passe maître requis", "error");
      return;
    }
    if (vault.has_admin_guard && !guardCurrentAdmin) {
      onToast("Code Admin actuel requis", "error");
      return;
    }
    if (guardNewAdmin.length < 8) {
      onToast("Code admin trop court", "error", "Minimum 8 caractères requis.");
      return;
    }
    if (guardNewAdmin !== guardConfirmAdmin) {
      onToast("Codes admin différents", "error", "La confirmation ne correspond pas.");
      return;
    }
    setBusy(true);
    try {
      await api.setVaultAdminGuard({
        vault_id: vault.id,
        current_password: guardMasterPw,
        current_admin_password: vault.has_admin_guard ? guardCurrentAdmin : null,
        new_admin_password: guardNewAdmin,
      });
      setGuardMasterPw("");
      setGuardCurrentAdmin("");
      setGuardNewAdmin("");
      setGuardConfirmAdmin("");
      setAdminOpen(false);
      await onUpdated();
      onToast("Verrou Administrateur enregistré", "success", vault.name);
    } catch (err) {
      onToast("Échec verrou Administrateur", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  if (vault.is_read_only) {
    return (
      <div className="pt-3 border-t border-[var(--border-subtle)] flex flex-col gap-2">
        {lockOnPcLockControl}
        <p className="text-[10.5px] text-[var(--text-muted)]">
          Coffre monté en lecture seule : seul ce réglage local par PC est modifiable ici.
        </p>
      </div>
    );
  }

  if (!vault.has_password) {
    return (
      <div className="pt-3 border-t border-[var(--border-subtle)] flex flex-col gap-2.5">
        {lockOnPcLockControl}
        <div className="text-xs font-semibold text-amber-300">
          Définir un mot de passe maître
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
          <Input
            label="Nouveau mot de passe (min. 8 car.)"
            type="password"
            value={newPassword}
            onChange={(e) => setNewPassword(e.target.value)}
            placeholder="••••••••"
          />
          <Input
            label="Confirmation"
            type="password"
            value={confirmPassword}
            onChange={(e) => setConfirmPassword(e.target.value)}
            placeholder="••••••••"
          />
        </div>
        <div className="flex items-center justify-between gap-2 flex-wrap">
          <div className="flex items-center gap-2">
            <ToggleSwitch
              checked={rememberEnable}
              ariaLabel="Se souvenir sur ce PC"
              onChange={setRememberEnable}
            />
            <span className="text-xs text-[var(--text-secondary)]">Se souvenir sur ce PC</span>
          </div>
          <Button
            size="sm"
            variant="primary"
            disabled={busy || newPassword.length < 8}
            onClick={() => void handleEnablePassword()}
          >
            Protéger ce coffre
          </Button>
        </div>
        <p className="text-[11px] text-[var(--text-muted)]">
          Une fois défini, le mot de passe ne pourra plus être supprimé.
        </p>
      </div>
    );
  }

  return (
    <div className="pt-3 border-t border-[var(--border-subtle)] flex flex-col gap-3">
      <div className="flex items-center justify-between gap-3 rounded-xl bg-[var(--bg-input)] border border-[var(--border-subtle)] px-3 py-2">
        <div>
          <div className="text-xs font-medium text-[var(--text-primary)]">
            Se souvenir sur ce PC au démarrage
          </div>
          <p className="text-[10.5px] text-[var(--text-muted)]">
            Le mot de passe reste obligatoire après verrouillage.
          </p>
        </div>
        <ToggleSwitch
          checked={vault.remembered_on_pc}
          disabled={busy}
          ariaLabel="Se souvenir sur ce PC au démarrage"
          onChange={(checked) => void handleToggleRemember(checked)}
        />
      </div>

      {lockOnPcLockControl}

      <div className="rounded-xl bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2.5">
        <div className="text-xs font-semibold text-[var(--text-primary)]">
          Modifier le mot de passe maître
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
          <Input
            label="Mot de passe actuel"
            type="password"
            value={currentPassword}
            onChange={(e) => setCurrentPassword(e.target.value)}
            placeholder="Obligatoire"
          />
          {vault.has_admin_guard && (
            <Input
              label="Mot de passe Administrateur"
              type="password"
              value={adminPassword}
              onChange={(e) => setAdminPassword(e.target.value)}
              placeholder="Garde-fou équipe"
            />
          )}
          <Input
            label="Nouveau mot de passe (min. 8 car.)"
            type="password"
            value={newPassword}
            onChange={(e) => setNewPassword(e.target.value)}
            placeholder="••••••••"
          />
          <Input
            label="Confirmation"
            type="password"
            value={confirmPassword}
            onChange={(e) => setConfirmPassword(e.target.value)}
            placeholder="••••••••"
          />
        </div>
        <div className="flex justify-end">
          <Button
            size="sm"
            variant="primary"
            disabled={busy || !currentPassword || newPassword.length < 8}
            onClick={() => void handleChangePassword()}
          >
            Mettre à jour
          </Button>
        </div>
      </div>

      {vault.kind === "shared" && (
        <div className="rounded-xl bg-[var(--bg-input)] border border-indigo-400/25 overflow-hidden">
          <button
            type="button"
            onClick={() => setAdminOpen((o) => !o)}
            className="w-full px-3 py-2 flex items-center justify-between gap-2 text-xs font-medium text-[var(--text-primary)] cursor-pointer hover:bg-[var(--lg-card-hover-bg)]"
          >
            <span className="flex items-center gap-1.5">
              <ShieldCheck className="w-3.5 h-3.5 text-indigo-400" />
              {vault.has_admin_guard
                ? "Modifier le verrou Administrateur"
                : "Activer un verrou Administrateur"}
            </span>
            {adminOpen ? (
              <ChevronDown className="w-3.5 h-3.5 text-[var(--text-muted)]" />
            ) : (
              <ChevronRight className="w-3.5 h-3.5 text-[var(--text-muted)]" />
            )}
          </button>
          {adminOpen && (
            <div className="px-3 pb-3 pt-1 flex flex-col gap-2 border-t border-[var(--border-subtle)]">
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                <Input
                  label="Mot de passe maître actuel"
                  type="password"
                  value={guardMasterPw}
                  onChange={(e) => setGuardMasterPw(e.target.value)}
                />
                {vault.has_admin_guard && (
                  <Input
                    label="Code Admin actuel"
                    type="password"
                    value={guardCurrentAdmin}
                    onChange={(e) => setGuardCurrentAdmin(e.target.value)}
                  />
                )}
                <Input
                  label="Nouveau code Admin (min. 8 car.)"
                  type="password"
                  value={guardNewAdmin}
                  onChange={(e) => setGuardNewAdmin(e.target.value)}
                />
                <Input
                  label="Confirmation Admin"
                  type="password"
                  value={guardConfirmAdmin}
                  onChange={(e) => setGuardConfirmAdmin(e.target.value)}
                />
              </div>
              <div className="flex justify-end">
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={busy || !guardMasterPw || guardNewAdmin.length < 8}
                  onClick={() => void handleSaveAdminGuard()}
                >
                  Enregistrer le verrou Admin
                </Button>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
