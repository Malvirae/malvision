import { useState } from "react";
import { Download, FolderOpen, ShieldCheck, Upload } from "lucide-react";
import type { ToastTone } from "../../hooks/useToasts";
import {
  api,
  pickBackupSavePath,
  pickJsonFileToOpen,
  pickJsonSavePath,
  pickV1DbFile,
} from "../../lib/api";
import type { V1ImportReport, VaultSummary } from "../../types/models";
import { Button } from "../ui/Button";
import { GlassSelect } from "../ui/GlassSelect";
import { V1ImportBackupCard } from "./V1ImportBackupCard";

interface SettingsDataSectionProps {
  vaults: VaultSummary[];
  personalVaultId: string;
  onDataMutated: () => Promise<void>;
  onToast?: (title: string, tone?: ToastTone, detail?: string) => void;
}

export function SettingsDataSection({
  vaults,
  personalVaultId,
  onDataMutated,
  onToast,
}: SettingsDataSectionProps) {
  const unlockedVaults = vaults.filter((v) => v.status === "unlocked");
  const writableVaults = unlockedVaults.filter((v) => !v.is_read_only);

  const [v1Path, setV1Path] = useState("");
  const [v1TargetId, setV1TargetId] = useState(personalVaultId);
  const [v1Report, setV1Report] = useState<V1ImportReport | null>(null);

  const [backupVaultId, setBackupVaultId] = useState(personalVaultId);
  const [jsonVaultId, setJsonVaultId] = useState(personalVaultId);
  const [busy, setBusy] = useState(false);

  const handleImportV1 = async () => {
    const target = v1Path.trim() || (await pickV1DbFile());
    if (!target) return;
    setV1Path(target);
    setBusy(true);
    try {
      const report = await api.importV1Database({
        v1_db_path: target,
        target_vault_id: v1TargetId || null,
      });
      setV1Report(report);
      await onDataMutated();
      onToast?.(
        "Import Malvision v1 terminé",
        "success",
        `${report.connections_imported} connexions et ${report.passwords_migrated} secrets migrés. Sauvegarde créée avant import.`,
      );
    } catch (err) {
      onToast?.("Erreur import v1", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleOpenBackupFolder = async (backupPath: string) => {
    try {
      await api.openBackupFolder(backupPath);
    } catch (err) {
      onToast?.("Impossible d'ouvrir le dossier", "error", String(err));
    }
  };

  const handleRestorePreImport = async (
    vaultId: string,
    backupPath: string,
    adminPassword: string | null,
  ) => {
    setBusy(true);
    try {
      await api.restoreVaultBackup(vaultId, backupPath, adminPassword);
      setV1Report(null);
      await onDataMutated();
      onToast?.(
        "Coffre restauré",
        "success",
        "L'état exact du coffre avant l'import v1 a été rétabli.",
      );
    } catch (err) {
      onToast?.("Échec restauration", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleExportBackup = async () => {
    const chosen = unlockedVaults.find((v) => v.id === backupVaultId) ?? unlockedVaults[0];
    if (!chosen) return;
    const safeName = chosen.name.replace(/[^\w\-]+/g, "_");
    const dest = await pickBackupSavePath(`${safeName}-backup.mvault`);
    if (!dest) return;
    setBusy(true);
    try {
      await api.exportVaultBackup(chosen.id, dest);
      onToast?.("Sauvegarde .mvault exportée", "success", dest);
    } catch (err) {
      onToast?.("Échec export sauvegarde", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleExportJson = async () => {
    const chosen = unlockedVaults.find((v) => v.id === jsonVaultId);
    const safeName = chosen ? chosen.name.replace(/[^\w\-]+/g, "_") : "tous-coffres";
    const dest = await pickJsonSavePath(`malvision-${safeName}.json`);
    if (!dest) return;
    setBusy(true);
    try {
      const rep = await api.exportConnectionsJson(chosen?.id ?? null, dest);
      onToast?.(
        "Catalogue JSON exporté (sans secrets)",
        "success",
        `${rep.connections_exported} connexions, ${rep.folders_exported} dossiers.`,
      );
    } catch (err) {
      onToast?.("Échec export JSON", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleImportJson = async () => {
    const src = await pickJsonFileToOpen();
    if (!src) return;
    const target = writableVaults.find((v) => v.id === jsonVaultId) ?? writableVaults[0];
    if (!target) {
      onToast?.("Aucun coffre ouvert en écriture", "error");
      return;
    }
    setBusy(true);
    try {
      const rep = await api.importConnectionsJson(src, target.id);
      await onDataMutated();
      onToast?.(
        "Catalogue JSON importé",
        "success",
        `${rep.connections_imported} connexions, ${rep.folders_imported} dossiers dans « ${target.name} ».`,
      );
    } catch (err) {
      onToast?.("Échec import JSON", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex flex-col gap-5">
      <div className="pb-4 border-b border-[var(--border-subtle)] flex flex-col gap-2.5">
        <div>
          <h3 className="text-xs font-semibold text-[var(--text-primary)]">
            Importer une base Malvision v1 (.db)
          </h3>
          <p className="text-[11px] text-[var(--text-muted)] mt-0.5">
            Lecture stricte en lecture seule sur <code className="font-mono-code">malvision.db</code> sans modifier la v1.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <input
            value={v1Path}
            onChange={(e) => setV1Path(e.target.value)}
            placeholder="malvision.db"
            className="font-mono-code flex-1 min-w-0 h-8 px-3 rounded-xl glass-input text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
          />
          <Button
            size="xs"
            variant="secondary"
            icon={<FolderOpen className="w-3 h-3" />}
            onClick={() => void pickV1DbFile().then((p) => p && setV1Path(p))}
          >
            Parcourir
          </Button>
        </div>
        <div className="flex items-center gap-2">
          <GlassSelect
            size="sm"
            value={v1TargetId}
            options={writableVaults.map((v) => ({ value: v.id, label: `Cible : ${v.name}` }))}
            onChange={setV1TargetId}
            title="Coffre cible pour l'import v1"
            className="flex-1 min-w-0"
          />
          <Button
            size="xs"
            variant="primary"
            disabled={busy}
            icon={<Upload className="w-3 h-3" />}
            onClick={() => void handleImportV1()}
          >
            Importer en v2
          </Button>
        </div>
        <div className="flex items-center gap-1.5 text-[11px] text-emerald-400/90">
          <ShieldCheck className="w-3.5 h-3.5 shrink-0" />
          <span>
            Une sauvegarde automatique du coffre cible est obligatoirement créée avant l&apos;import.
          </span>
        </div>
        {v1Report && (
          <V1ImportBackupCard
            report={v1Report}
            targetVault={vaults.find((v) => v.id === v1Report.target_vault_id)}
            busy={busy}
            onOpenFolder={handleOpenBackupFolder}
            onConfirmRestore={handleRestorePreImport}
          />
        )}
      </div>

      <div className="pb-4 border-b border-[var(--border-subtle)] flex flex-col gap-2.5">
        <div>
          <h3 className="text-xs font-semibold text-[var(--text-primary)]">
            Sauvegarde de coffre (.mvault)
          </h3>
          <p className="text-[11px] text-[var(--text-muted)] mt-0.5">
            Copie SQLite atomique complète avec vos secrets chiffrés.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <GlassSelect
            size="sm"
            value={backupVaultId}
            options={unlockedVaults.map((v) => ({ value: v.id, label: v.name }))}
            onChange={setBackupVaultId}
            title="Coffre à sauvegarder"
            className="flex-1 min-w-0"
          />
          <Button
            size="xs"
            variant="secondary"
            disabled={busy || unlockedVaults.length === 0}
            icon={<Download className="w-3 h-3" />}
            onClick={() => void handleExportBackup()}
          >
            Exporter une copie (.mvault)
          </Button>
        </div>
      </div>

      <div className="flex flex-col gap-2.5">
        <div>
          <h3 className="text-xs font-semibold text-[var(--text-primary)]">
            Catalogue de connexions JSON (sans secrets)
          </h3>
          <p className="text-[11px] text-[var(--text-muted)] mt-0.5">
            Aucun mot de passe ni aucune clé privée n&apos;est jamais exporté en clair.
          </p>
        </div>
        <GlassSelect
          size="sm"
          value={jsonVaultId}
          options={unlockedVaults.map((v) => ({ value: v.id, label: `Coffre : ${v.name}` }))}
          onChange={setJsonVaultId}
          title="Coffre pour export/import JSON"
          className="w-full"
        />
        <div className="flex items-center gap-2 flex-wrap">
          <Button
            size="xs"
            variant="secondary"
            disabled={busy || unlockedVaults.length === 0}
            icon={<Download className="w-3 h-3" />}
            onClick={() => void handleExportJson()}
          >
            Exporter JSON (sans mots de passe)
          </Button>
          <Button
            size="xs"
            variant="secondary"
            disabled={busy || writableVaults.length === 0}
            icon={<Upload className="w-3 h-3" />}
            onClick={() => void handleImportJson()}
          >
            Importer JSON
          </Button>
        </div>
      </div>
    </div>
  );
}
