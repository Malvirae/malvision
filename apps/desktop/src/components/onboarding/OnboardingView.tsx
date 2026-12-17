import { useState } from "react";
import { ArrowRight, CheckCircle2, Database, FolderOpen, Upload } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { api, pickV1DbFile, pickVaultSavePath, pickVaultToOpen } from "../../lib/api";
import type { V1ImportReport, VaultKind } from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { SegmentedControl } from "../ui/SegmentedControl";

interface OnboardingViewProps {
  onCompleted: () => Promise<void>;
  onError: (msg: string) => void;
  onSuccess: (msg: string, detail?: string) => void;
}

export function OnboardingView({ onCompleted, onError, onSuccess }: OnboardingViewProps) {
  const [vaultName, setVaultName] = useState("Équipe IT");
  const [vaultKind, setVaultKind] = useState<VaultKind>("shared");
  const [vaultPath, setVaultPath] = useState("");
  const [vaultPassword, setVaultPassword] = useState("");
  const [rememberPc, setRememberPc] = useState(true);

  const [openPath, setOpenPath] = useState("");
  const [openReadOnly, setOpenReadOnly] = useState(false);
  const [openRemember, setOpenRemember] = useState(true);

  const [v1Path, setV1Path] = useState("");
  const [importReport, setImportReport] = useState<V1ImportReport | null>(null);
  const [busy, setBusy] = useState(false);

  const handleBrowseCreate = async () => {
    const selected = await pickVaultSavePath(
      vaultKind === "shared" ? "equipe.mvault" : "personnel-extra.mvault",
    );
    if (selected) setVaultPath(selected);
  };

  const handleCreateVault = async () => {
    if (!vaultPath.trim() || !vaultName.trim()) {
      onError("Veuillez renseigner un nom et un chemin de coffre.");
      return;
    }
    setBusy(true);
    try {
      await api.createVault({
        path: vaultPath.trim(),
        name: vaultName.trim(),
        kind: vaultKind,
        password: vaultPassword.trim() ? vaultPassword : null,
        remember_on_this_pc: rememberPc,
        color: null,
      });
      await api.setOnboardingCompleted(true);
      onSuccess("Coffre créé et monté", vaultPath);
      await onCompleted();
    } catch (err) {
      onError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleOpenExisting = async () => {
    const target = openPath.trim() || (await pickVaultToOpen());
    if (!target) return;
    setOpenPath(target);
    setBusy(true);
    try {
      await api.openExistingVault({
        path: target,
        read_only: openReadOnly,
        remember_on_this_pc: openRemember,
        color: null,
      });
      await api.setOnboardingCompleted(true);
      onSuccess("Coffre monté", target);
      await onCompleted();
    } catch (err) {
      onError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleImportV1 = async () => {
    const target = v1Path.trim() || (await pickV1DbFile());
    if (!target) return;
    setV1Path(target);
    setBusy(true);
    try {
      const report = await api.importV1Database({
        v1_db_path: target,
        target_vault_id: null,
      });
      setImportReport(report);
      onSuccess(
        "Import Malvision v1 terminé",
        `${report.connections_imported} connexions et ${report.passwords_migrated} secrets migrés.`,
      );
    } catch (err) {
      onError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleFinish = async () => {
    setBusy(true);
    try {
      await api.setOnboardingCompleted(true);
      await onCompleted();
    } catch (err) {
      onError(String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      className="relative flex-1 h-full overflow-y-auto px-6 py-8 flex flex-col items-center justify-center"
      style={{
        backgroundImage:
          "radial-gradient(ellipse 65% 45% at 50% 18%, rgba(99, 102, 241, 0.12), transparent)",
      }}
    >
      <div className="w-full max-w-5xl my-auto flex flex-col gap-6">
        <div className="flex items-center justify-between gap-4 flex-wrap">
          <div className="flex items-center gap-3.5">
            <img src={malvisionLogo} alt="Malvision" className="w-11 h-11 rounded-xl" />
            <div>
              <h1 className="text-xl font-semibold text-[var(--text-primary)]">
                Bienvenue dans Malvision 2.0
              </h1>
              <p className="text-xs text-[var(--text-secondary)] mt-0.5">
                Votre coffre personnel local est prêt. Ajoutez un coffre partagé ou importez votre base v1.
              </p>
            </div>
          </div>

          <Button
            variant="ghost"
            disabled={busy}
            icon={<ArrowRight className="w-3.5 h-3.5" />}
            onClick={() => void handleFinish()}
          >
            Accéder au cockpit
          </Button>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
          <div className="rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-5 flex flex-col gap-3">
            <div className="flex items-center gap-2 text-sm font-semibold text-[var(--text-primary)]">
              <Database className="w-4 h-4 text-[var(--accent-hover)]" />
              Créer un nouveau coffre
            </div>
            <SegmentedControl
              value={vaultKind}
              onChange={setVaultKind}
              options={[
                { value: "shared", label: "Partagé (Réseau)" },
                { value: "personal", label: "Perso local" },
              ]}
            />
            <Input
              label="Nom du coffre"
              value={vaultName}
              onChange={(e) => setVaultName(e.target.value)}
            />
            <div className="flex items-end gap-1.5">
              <div className="flex-1 min-w-0">
                <Input
                  label="Fichier (.mvault)"
                  mono
                  value={vaultPath}
                  onChange={(e) => setVaultPath(e.target.value)}
                  placeholder="\\serveur\partage\equipe.mvault"
                />
              </div>
              <Button size="md" className="shrink-0" onClick={() => void handleBrowseCreate()}>
                <FolderOpen className="w-3.5 h-3.5" />
                Parcourir
              </Button>
            </div>
            <Input
              label="Mot de passe maître (optionnel)"
              type="password"
              value={vaultPassword}
              onChange={(e) => setVaultPassword(e.target.value)}
              placeholder="Laisser vide pour ouverture libre"
            />
            <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
              <input
                type="checkbox"
                checked={rememberPc}
                onChange={(e) => setRememberPc(e.target.checked)}
              />
              Se souvenir sur ce PC (Windows DPAPI)
            </label>
            <Button
              variant="primary"
              disabled={busy}
              onClick={() => void handleCreateVault()}
              className="mt-auto"
            >
              Créer et monter
            </Button>
          </div>

          <div className="rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-5 flex flex-col gap-3">
            <div className="flex items-center gap-2 text-sm font-semibold text-[var(--text-primary)]">
              <FolderOpen className="w-4 h-4 text-sky-400" />
              Ouvrir un coffre existant
            </div>
            <p className="text-xs text-[var(--text-secondary)]">
              Connectez-vous à un coffre partagé d'équipe (.mvault) sur votre partage réseau ou disque.
            </p>
            <div className="flex items-end gap-1.5">
              <div className="flex-1 min-w-0">
                <Input
                  label="Chemin (.mvault)"
                  mono
                  value={openPath}
                  onChange={(e) => setOpenPath(e.target.value)}
                  placeholder="Sélectionner un fichier .mvault"
                />
              </div>
              <Button
                size="md"
                className="shrink-0"
                onClick={() => void pickVaultToOpen().then((p) => p && setOpenPath(p))}
              >
                <FolderOpen className="w-3.5 h-3.5" />
                Parcourir
              </Button>
            </div>
            <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
              <input
                type="checkbox"
                checked={openReadOnly}
                onChange={(e) => setOpenReadOnly(e.target.checked)}
              />
              Monter en lecture seule
            </label>
            <label className="flex items-center gap-2 text-xs text-[var(--text-secondary)] cursor-pointer">
              <input
                type="checkbox"
                checked={openRemember}
                onChange={(e) => setOpenRemember(e.target.checked)}
              />
              Se souvenir sur ce PC
            </label>
            <Button
              variant="secondary"
              disabled={busy}
              onClick={() => void handleOpenExisting()}
              className="mt-auto"
            >
              Ouvrir le coffre
            </Button>
          </div>

          <div className="rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-5 flex flex-col gap-3">
            <div className="flex items-center gap-2 text-sm font-semibold text-[var(--text-primary)]">
              <Upload className="w-4 h-4 text-emerald-400" />
              Importer ma base Malvision v1
            </div>
            <p className="text-xs text-[var(--text-secondary)]">
              Lecture stricte en mode lecture seule de votre base <code className="font-mono-code">malvision.db</code> sans la modifier.
            </p>
            <div className="flex items-end gap-1.5">
              <div className="flex-1 min-w-0">
                <Input
                  label="Base SQLite v1 (.db)"
                  mono
                  value={v1Path}
                  onChange={(e) => setV1Path(e.target.value)}
                  placeholder="malvision.db"
                />
              </div>
              <Button
                size="md"
                className="shrink-0"
                onClick={() => void pickV1DbFile().then((p) => p && setV1Path(p))}
              >
                <FolderOpen className="w-3.5 h-3.5" />
                Parcourir
              </Button>
            </div>

            {importReport && (
              <div className="rounded-lg bg-[var(--bg-input)] border border-emerald-500/30 p-3 text-xs flex flex-col gap-1">
                <div className="flex items-center gap-1.5 font-medium text-emerald-400">
                  <CheckCircle2 className="w-3.5 h-3.5" />
                  Import réussi
                </div>
                <div>Dossiers : {importReport.folders_imported}</div>
                <div>Connexions : {importReport.connections_imported}</div>
                <div>Identifiants : {importReport.credentials_imported}</div>
                <div>Mots de passe rechiffrés : {importReport.passwords_migrated}</div>
                {importReport.passwords_skipped.length > 0 && (
                  <div className="text-amber-400">
                    Secrets ignorés (autre PC) : {importReport.passwords_skipped.join(", ")}
                  </div>
                )}
              </div>
            )}

            <div className="mt-auto flex items-center gap-2">
              <Button
                variant="secondary"
                disabled={busy}
                onClick={() => void handleImportV1()}
                className="flex-1"
              >
                Importer en v2
              </Button>
              {importReport && (
                <Button variant="primary" disabled={busy} onClick={() => void handleFinish()}>
                  Continuer
                </Button>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
