import { useState } from "react";
import { ArrowRight, Database, FolderOpen } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { api, pickVaultSavePath, pickVaultToOpen } from "../../lib/api";
import type { VaultKind } from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { SegmentedControl } from "../ui/SegmentedControl";
import { ToggleSwitch } from "../ui/ToggleSwitch";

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
    <div className="relative flex-1 h-full overflow-y-auto px-6 py-8 flex flex-col items-center justify-center">
      <div className="w-full max-w-3xl my-auto flex flex-col gap-6">
        <div className="flex items-center justify-between gap-4 flex-wrap">
          <div className="flex items-center gap-3.5">
            <div className="lg-card h-12 w-12 rounded-2xl flex items-center justify-center shrink-0">
              <img src={malvisionLogo} alt="Malvision" className="w-7 h-7 object-contain" />
            </div>
            <div>
              <h1 className="text-xl font-semibold tracking-tight text-[var(--text-primary)]">
                Bienvenue dans Malvision 2.0
              </h1>
              <p className="text-xs text-[var(--text-secondary)] mt-0.5">
                Votre coffre personnel local est prêt. Créez ou montez un coffre supplémentaire.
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

        <div className="grid grid-cols-1 md:grid-cols-2 gap-5">
          <div className="lg-card rounded-[22px] p-6 flex flex-col gap-3.5">
            <div className="relative z-10 flex items-center gap-2 text-sm font-semibold text-[var(--text-primary)]">
              <Database className="w-4 h-4 text-[var(--accent-hover)]" />
              Créer un nouveau coffre
            </div>
            <div className="relative z-10">
              <SegmentedControl
                value={vaultKind}
                onChange={setVaultKind}
                fullWidth
                options={[
                  { value: "shared", label: "Partagé" },
                  { value: "personal", label: "Personnel" },
                ]}
              />
            </div>
            <div className="relative z-10">
              <Input
                label="Nom du coffre"
                value={vaultName}
                onChange={(e) => setVaultName(e.target.value)}
              />
            </div>
            <div className="relative z-10 flex items-end gap-2">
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
            <div className="relative z-10">
              <Input
                label="Mot de passe maître (optionnel)"
                type="password"
                value={vaultPassword}
                onChange={(e) => setVaultPassword(e.target.value)}
                placeholder="Laisser vide pour ouverture libre"
              />
            </div>
            <div className="relative z-10 flex items-center justify-between gap-3 py-1">
              <span className="text-xs text-[var(--text-secondary)]">
                Se souvenir sur ce PC (Windows DPAPI)
              </span>
              <ToggleSwitch
                checked={rememberPc}
                ariaLabel="Se souvenir sur ce PC"
                onChange={setRememberPc}
              />
            </div>
            <Button
              variant="primary"
              disabled={busy}
              onClick={() => void handleCreateVault()}
              className="relative z-10 mt-auto w-full"
            >
              Créer et monter
            </Button>
          </div>

          <div className="lg-card rounded-[22px] p-6 flex flex-col gap-3.5">
            <div className="relative z-10 flex items-center gap-2 text-sm font-semibold text-[var(--text-primary)]">
              <FolderOpen className="w-4 h-4 text-sky-400" />
              Ouvrir un coffre existant
            </div>
            <p className="relative z-10 text-xs text-[var(--text-secondary)] leading-relaxed">
              Montez un coffre <code className="font-mono-code">.mvault</code> existant depuis votre
              disque local, un dossier cloud ou un partage réseau.
            </p>
            <div className="relative z-10 flex items-end gap-2">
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
            <div className="relative z-10 flex items-center justify-between gap-3 py-1">
              <span className="text-xs text-[var(--text-secondary)]">
                Monter en lecture seule
              </span>
              <ToggleSwitch
                checked={openReadOnly}
                ariaLabel="Monter en lecture seule"
                onChange={setOpenReadOnly}
              />
            </div>
            <div className="relative z-10 flex items-center justify-between gap-3 py-1">
              <span className="text-xs text-[var(--text-secondary)]">
                Se souvenir sur ce PC
              </span>
              <ToggleSwitch
                checked={openRemember}
                ariaLabel="Se souvenir sur ce PC"
                onChange={setOpenRemember}
              />
            </div>
            <Button
              variant="secondary"
              disabled={busy}
              onClick={() => void handleOpenExisting()}
              className="relative z-10 mt-auto w-full"
            >
              Ouvrir le coffre
            </Button>
          </div>
        </div>

        <p className="text-center text-[11px] text-[var(--text-muted)]">
          Importer depuis Malvision v1 ou sauvegarder un coffre ? Rendez-vous dans{" "}
          <span className="text-[var(--text-secondary)] font-medium">
            Réglages → Import / Export
          </span>
          .
        </p>
      </div>
    </div>
  );
}
