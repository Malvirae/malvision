import { useState } from "react";
import { AlertTriangle, CheckCircle2, FolderOpen, RotateCcw } from "lucide-react";
import type { V1ImportReport, VaultSummary } from "../../types/models";
import { Button } from "../ui/Button";

interface V1ImportBackupCardProps {
  report: V1ImportReport;
  targetVault: VaultSummary | undefined;
  busy: boolean;
  onOpenFolder: (backupPath: string) => Promise<void>;
  onConfirmRestore: (vaultId: string, backupPath: string, adminPassword: string | null) => Promise<void>;
}

export function V1ImportBackupCard({
  report,
  targetVault,
  busy,
  onOpenFolder,
  onConfirmRestore,
}: V1ImportBackupCardProps) {
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [adminPassword, setAdminPassword] = useState("");
  const requiresAdmin = Boolean(targetVault?.has_admin_guard);

  const handleConfirm = async () => {
    await onConfirmRestore(
      report.target_vault_id,
      report.backup_path,
      requiresAdmin ? adminPassword : null,
    );
    setConfirmOpen(false);
    setAdminPassword("");
  };

  return (
    <div className="rounded-xl bg-[var(--bg-input)] border border-emerald-500/30 p-3 text-[11px] flex flex-col gap-2">
      <div className="flex items-center gap-1.5 font-medium text-emerald-400">
        <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
        Import réussi
      </div>
      <div className="text-[var(--text-secondary)]">
        {report.folders_imported} dossiers · {report.connections_imported} connexions ·{" "}
        {report.credentials_imported} identifiants · {report.passwords_migrated} secrets migrés
      </div>

      {report.backup_path && (
        <div className="pt-2 border-t border-[var(--border-subtle)] flex flex-col gap-2">
          <div className="flex flex-col gap-0.5 min-w-0">
            <span className="text-[10.5px] font-medium text-[var(--text-secondary)]">
              Sauvegarde automatique pré-import :
            </span>
            <span
              title={report.backup_path}
              className="font-mono-code text-[10.5px] text-[var(--text-muted)] truncate allow-select"
            >
              {report.backup_path}
            </span>
          </div>

          <div className="flex items-center gap-2 flex-wrap">
            <Button
              size="xs"
              variant="secondary"
              disabled={busy}
              icon={<FolderOpen className="w-3 h-3 shrink-0" />}
              onClick={() => void onOpenFolder(report.backup_path)}
            >
              Ouvrir le dossier
            </Button>
            <Button
              size="xs"
              variant="danger"
              disabled={busy}
              icon={<RotateCcw className="w-3 h-3 shrink-0" />}
              onClick={() => setConfirmOpen((v) => !v)}
            >
              Restaurer avant l&apos;import
            </Button>
          </div>

          {confirmOpen && (
            <div className="rounded-lg bg-amber-500/10 border border-amber-400/35 p-2.5 flex flex-col gap-2">
              <div className="flex items-start gap-1.5 text-amber-300 leading-snug">
                <AlertTriangle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                <span>
                  Revenir à l&apos;état exact du coffre{" "}
                  <strong>« {targetVault?.name ?? "cible"} »</strong> tel qu&apos;il était juste
                  avant cet import ?
                </span>
              </div>
              {requiresAdmin && (
                <input
                  type="password"
                  value={adminPassword}
                  onChange={(e) => setAdminPassword(e.target.value)}
                  placeholder="Mot de passe Administrateur requis…"
                  className="h-7 px-2.5 rounded-lg glass-input text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
                />
              )}
              <div className="flex items-center gap-2">
                <Button
                  size="xs"
                  variant="danger"
                  disabled={busy || (requiresAdmin && adminPassword.length === 0)}
                  onClick={() => void handleConfirm()}
                >
                  Confirmer la restauration
                </Button>
                <Button
                  size="xs"
                  variant="ghost"
                  disabled={busy}
                  onClick={() => {
                    setConfirmOpen(false);
                    setAdminPassword("");
                  }}
                >
                  Annuler
                </Button>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
