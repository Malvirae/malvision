import { useState } from "react";
import { Eye, FolderOpen, KeyRound, Lock, LockOpen, Plus, Shield, ShieldCheck, Trash2 } from "lucide-react";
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
          const isUnlocked = v.status === "unlocked";
          const metaItems: { key: string; icon: React.ReactNode; label: string }[] = [];
          if (v.has_password) {
            metaItems.push({
              key: "pwd",
              icon: <ShieldCheck className="w-3 h-3 text-emerald-400 shrink-0" />,
              label: "Protégé",
            });
          }
          if (v.remembered_on_pc) {
            metaItems.push({
              key: "rem",
              icon: <KeyRound className="w-3 h-3 text-[var(--text-secondary)] shrink-0" />,
              label: "Mémorisé",
            });
          }
          if (!v.lock_on_pc_lock) {
            metaItems.push({
              key: "winl",
              icon: <LockOpen className="w-3 h-3 text-amber-400 shrink-0" />,
              label: "Reste ouvert (Win+L)",
            });
          }
          if (v.is_read_only) {
            metaItems.push({
              key: "ro",
              icon: <Eye className="w-3 h-3 text-[var(--text-secondary)] shrink-0" />,
              label: "Lecture seule",
            });
          }

          return (
            <div
              key={v.id}
              className="rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2"
            >
              <div className="flex items-center justify-between gap-4">
                <div className="min-w-0 flex-1 flex flex-col gap-1">
                  <div className="flex items-center gap-2 min-w-0">
                    {isUnlocked ? (
                      <span className="w-2 h-2 rounded-full bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.7)] shrink-0" />
                    ) : (
                      <Lock className="w-3.5 h-3.5 text-amber-400 shrink-0" />
                    )}
                    <span className="text-[13px] font-semibold text-[var(--text-primary)] truncate">
                      {v.name}
                    </span>
                    <PillBadge tone={v.kind === "shared" ? "neutral" : "indigo"}>
                      {v.kind === "shared" ? "Partagé" : "Personnel"}
                    </PillBadge>
                    {!isUnlocked ? (
                      <PillBadge tone="amber">
                        {v.status === "locked"
                          ? "Verrouillé"
                          : v.status === "missing_file"
                            ? "Fichier introuvable"
                            : "Erreur"}
                      </PillBadge>
                    ) : v.has_admin_guard ? (
                      <PillBadge tone="indigo">Verrou Admin</PillBadge>
                    ) : !v.has_password ? (
                      <PillBadge tone="amber">Sans mot de passe</PillBadge>
                    ) : null}
                  </div>

                  <div
                    title={v.path}
                    className="font-mono-code text-[11px] text-[var(--text-muted)] truncate allow-select"
                  >
                    {v.path}
                  </div>

                  {metaItems.length > 0 && (
                    <div className="flex items-center gap-1.5 text-[11px] text-[var(--text-muted)] whitespace-nowrap overflow-hidden">
                      {metaItems.map((item, idx) => (
                        <span key={item.key} className="inline-flex items-center gap-1 shrink-0">
                          {idx > 0 && <span className="opacity-40 mr-0.5">·</span>}
                          {item.icon}
                          <span>{item.label}</span>
                        </span>
                      ))}
                    </div>
                  )}
                </div>

                <div className="shrink-0 flex items-center gap-2">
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

                  {isUnlocked && (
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
                    <button
                      type="button"
                      title="Détacher ce coffre"
                      aria-label="Détacher ce coffre"
                      onClick={() => void api.removeVault(v.id).then(() => onRefresh())}
                      className="motion-fast h-8 w-8 rounded-lg inline-flex items-center justify-center bg-rose-500/12 border border-rose-400/25 text-rose-400 hover:bg-rose-500/22 hover:border-rose-400/45 active:scale-[0.96] cursor-pointer shrink-0"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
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
