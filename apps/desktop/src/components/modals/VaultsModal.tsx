import { useState } from "react";
import { Database, FolderOpen, Lock, LockOpen, Plus, Shield, Trash2, Upload } from "lucide-react";
import { api, pickV1DbFile, pickVaultToOpen } from "../../lib/api";
import type { V1ImportReport, VaultSummary } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { Modal } from "../ui/Modal";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { VaultCreateForm } from "./VaultCreateForm";

interface VaultsModalProps {
  open: boolean;
  vaults: VaultSummary[];
  onClose: () => void;
  onRefresh: () => Promise<void>;
  onOpenUnlock: (vault: VaultSummary) => void;
  onToast: (title: string, tone: "info" | "success" | "warning" | "error", detail?: string) => void;
}

export function VaultsModal({
  open,
  vaults,
  onClose,
  onRefresh,
  onOpenUnlock,
  onToast,
}: VaultsModalProps) {
  const [secVaultId, setSecVaultId] = useState<string | null>(null);
  const [secPassword, setSecPassword] = useState("");
  const [secRemember, setSecRemember] = useState(true);
  const [createOpen, setCreateOpen] = useState(false);
  const [v1Report, setV1Report] = useState<V1ImportReport | null>(null);
  const [busy, setBusy] = useState(false);

  const handleOpenFile = async () => {
    const path = await pickVaultToOpen();
    if (!path) return;
    setBusy(true);
    try {
      await api.openExistingVault({
        path,
        read_only: false,
        remember_on_this_pc: true,
        color: null,
      });
      await onRefresh();
      onToast("Coffre ouvert", "success", path);
    } catch (err) {
      onToast("Échec ouverture coffre", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleImportV1 = async () => {
    const path = await pickV1DbFile();
    if (!path) return;
    setBusy(true);
    try {
      const report = await api.importV1Database({ v1_db_path: path, target_vault_id: null });
      setV1Report(report);
      await onRefresh();
      onToast(
        "Import v1 terminé",
        "success",
        `${report.connections_imported} connexions migrées.`,
      );
    } catch (err) {
      onToast("Erreur import v1", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleChangeSecurity = async (
    vault: VaultSummary,
    mode: "enable" | "change" | "remove",
  ) => {
    setBusy(true);
    try {
      await api.changeVaultSecurity({
        vault_id: vault.id,
        mode,
        new_password: mode === "remove" ? null : secPassword,
        remember_on_this_pc: secRemember,
      });
      setSecVaultId(null);
      setSecPassword("");
      await onRefresh();
      onToast("Sécurité du coffre mise à jour", "success");
    } catch (err) {
      onToast("Erreur modification sécurité", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Gestion des coffres"
      subtitle="Vos espaces personnels et coffres partagés"
      maxWidthClass="max-w-3xl"
      footer={
        <div className="w-full flex items-center justify-between gap-2 flex-wrap">
          <div className="flex items-center gap-2">
            <Button
              size="sm"
              icon={<Plus className="w-3.5 h-3.5" />}
              onClick={() => setCreateOpen((v) => !v)}
            >
              Créer
            </Button>
            <Button
              size="sm"
              disabled={busy}
              icon={<FolderOpen className="w-3.5 h-3.5" />}
              onClick={() => void handleOpenFile()}
            >
              Ouvrir un coffre
            </Button>
            <Button
              size="sm"
              disabled={busy}
              icon={<Upload className="w-3.5 h-3.5" />}
              onClick={() => void handleImportV1()}
            >
              Importer v1
            </Button>
          </div>
          <Button size="sm" variant="ghost" onClick={onClose}>
            Fermer
          </Button>
        </div>
      }
    >
      <div className="flex flex-col gap-3">
        {createOpen && (
          <VaultCreateForm
            onCancel={() => setCreateOpen(false)}
            onCreated={async () => {
              setCreateOpen(false);
              await onRefresh();
            }}
            onToast={onToast}
          />
        )}

        {v1Report && (
          <div className="rounded-xl bg-emerald-500/10 border border-emerald-500/30 p-3 text-xs text-emerald-300">
            Import v1 : {v1Report.folders_imported} dossiers, {v1Report.connections_imported}{" "}
            connexions, {v1Report.credentials_imported} identifiants, {v1Report.passwords_migrated}{" "}
            secrets migrés.
          </div>
        )}

        {vaults.map((v) => {
          const isEditingSec = secVaultId === v.id;
          return (
            <div
              key={v.id}
              className="rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2"
            >
              <div className="flex items-center justify-between gap-2 flex-wrap">
                <div className="min-w-0">
                  <div className="flex items-center gap-2 flex-wrap">
                    <Database className="w-4 h-4 text-[var(--accent-hover)] shrink-0" />
                    <span className="text-xs font-semibold text-[var(--text-primary)]">
                      {v.name}
                    </span>
                    <PillBadge tone={v.kind === "shared" ? "neutral" : "indigo"}>
                      {v.kind === "shared" ? "Partagé" : "Personnel"}
                    </PillBadge>
                    <PillBadge tone={v.status === "unlocked" ? "emerald" : "amber"}>
                      {v.status === "unlocked"
                        ? "Déverrouillé"
                        : v.status === "locked"
                          ? "Verrouillé"
                          : v.status === "missing_file"
                            ? "Fichier introuvable"
                            : "Erreur"}
                    </PillBadge>
                    {v.is_read_only && <PillBadge tone="neutral">Lecture seule</PillBadge>}
                    {v.protection === "master_password" && (
                      <PillBadge>Mot de passe maître</PillBadge>
                    )}
                  </div>
                  <div className="font-mono-code text-[11px] text-[var(--text-muted)] mt-1 truncate allow-select">
                    {v.path}
                  </div>
                </div>

                <div className="flex items-center gap-1.5 shrink-0">
                  {v.status === "locked" ? (
                    <Button
                      size="xs"
                      variant="primary"
                      icon={<LockOpen className="w-3 h-3" />}
                      onClick={() => onOpenUnlock(v)}
                    >
                      Déverrouiller
                    </Button>
                  ) : (
                    v.protection === "master_password" && (
                      <Button
                        size="xs"
                        icon={<Lock className="w-3 h-3" />}
                        onClick={() => void api.lockVault(v.id).then(() => onRefresh())}
                      >
                        Verrouiller
                      </Button>
                    )
                  )}

                  {v.status === "unlocked" && !v.is_read_only && (
                    <Button
                      size="xs"
                      icon={<Shield className="w-3 h-3" />}
                      onClick={() => setSecVaultId(isEditingSec ? null : v.id)}
                    >
                      Sécurité
                    </Button>
                  )}

                  {vaults.length > 1 && !v.is_personal && (
                    <Button
                      size="xs"
                      variant="danger"
                      icon={<Trash2 className="w-3 h-3" />}
                      onClick={() => void api.removeVault(v.id).then(() => onRefresh())}
                    >
                      Détacher
                    </Button>
                  )}
                </div>
              </div>

              {isEditingSec && (
                <div className="pt-2.5 border-t border-[var(--border-subtle)] flex items-end gap-3 flex-wrap">
                  <div className="flex-1 min-w-48">
                    <Input
                      label={
                        v.protection === "none"
                          ? "Définir un mot de passe maître"
                          : "Nouveau mot de passe maître"
                      }
                      type="password"
                      value={secPassword}
                      onChange={(e) => setSecPassword(e.target.value)}
                    />
                  </div>
                  <div className="flex items-center gap-2 h-8">
                    <ToggleSwitch
                      checked={secRemember}
                      ariaLabel="Se souvenir sur ce PC"
                      onChange={setSecRemember}
                    />
                    <span className="text-xs text-[var(--text-secondary)] whitespace-nowrap">
                      Se souvenir sur ce PC
                    </span>
                  </div>
                  <Button
                    size="sm"
                    variant="primary"
                    disabled={busy || !secPassword}
                    onClick={() =>
                      void handleChangeSecurity(
                        v,
                        v.protection === "none" ? "enable" : "change",
                      )
                    }
                  >
                    Appliquer
                  </Button>
                  {v.protection === "master_password" && (
                    <Button
                      size="sm"
                      variant="danger"
                      disabled={busy}
                      onClick={() => void handleChangeSecurity(v, "remove")}
                    >
                      Retirer MDP
                    </Button>
                  )}
                </div>
              )}
            </div>
          );
        })}
      </div>
    </Modal>
  );
}
