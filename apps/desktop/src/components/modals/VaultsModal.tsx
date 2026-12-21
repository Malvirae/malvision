import { useState } from "react";
import { Database, FolderOpen, Lock, LockOpen, Plus, Shield, Trash2 } from "lucide-react";
import { api, pickVaultToOpen } from "../../lib/api";
import type { VaultSummary } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { Modal } from "../ui/Modal";
import { VaultCreateForm } from "./VaultCreateForm";
import { VaultSecurityPanel } from "./VaultSecurityPanel";

interface VaultsModalProps {
  open: boolean;
  vaults: VaultSummary[];
  globalWinLockEnabled: boolean;
  onClose: () => void;
  onRefresh: () => Promise<void>;
  onOpenUnlock: (vault: VaultSummary) => void;
  onToast: (title: string, tone: "info" | "success" | "warning" | "error", detail?: string) => void;
}

export function VaultsModal({
  open,
  vaults,
  globalWinLockEnabled,
  onClose,
  onRefresh,
  onOpenUnlock,
  onToast,
}: VaultsModalProps) {
  const [secVaultId, setSecVaultId] = useState<string | null>(null);
  const [createOpen, setCreateOpen] = useState(false);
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
                    {v.has_password ? (
                      <PillBadge tone="emerald">Protégé</PillBadge>
                    ) : (
                      <PillBadge tone="amber">Sans mot de passe</PillBadge>
                    )}
                    {v.has_admin_guard && <PillBadge tone="indigo">Verrou Admin</PillBadge>}
                    {v.remembered_on_pc && <PillBadge tone="neutral">Mémorisé</PillBadge>}
                    {!v.lock_on_pc_lock && <PillBadge tone="amber">Reste ouvert (Win+L)</PillBadge>}
                    {v.is_read_only && <PillBadge tone="neutral">Lecture seule</PillBadge>}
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
                    v.has_password && (
                      <Button
                        size="xs"
                        icon={<Lock className="w-3 h-3" />}
                        onClick={() => void api.lockVault(v.id).then(() => onRefresh())}
                      >
                        Verrouiller
                      </Button>
                    )
                  )}

                  {v.status === "unlocked" && (
                    <Button
                      size="xs"
                      title={
                        v.is_read_only
                          ? "Configurer le verrouillage Win+L local (lecture seule)"
                          : "Configurer la sécurité du coffre"
                      }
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
                <VaultSecurityPanel
                  vault={v}
                  globalWinLockEnabled={globalWinLockEnabled}
                  onUpdated={onRefresh}
                  onToast={onToast}
                />
              )}
            </div>
          );
        })}
      </div>
    </Modal>
  );
}
