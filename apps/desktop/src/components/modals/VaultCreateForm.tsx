import { useState } from "react";
import { FolderOpen, ShieldCheck } from "lucide-react";
import { api, pickVaultSavePath } from "../../lib/api";
import type { VaultKind } from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { SegmentedControl } from "../ui/SegmentedControl";
import { ToggleSwitch } from "../ui/ToggleSwitch";

interface VaultCreateFormProps {
  onCreated: () => Promise<void>;
  onCancel: () => void;
  onToast: (title: string, tone: "info" | "success" | "warning" | "error", detail?: string) => void;
}

export function VaultCreateForm({ onCreated, onCancel, onToast }: VaultCreateFormProps) {
  const [kind, setKind] = useState<VaultKind>("shared");
  const [name, setName] = useState("");
  const [nameTouched, setNameTouched] = useState(false);
  const [path, setPath] = useState("");
  const [customPersonalPath, setCustomPersonalPath] = useState(false);
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [adminPassword, setAdminPassword] = useState("");
  const [adminConfirm, setAdminConfirm] = useState("");
  const [rememberPc, setRememberPc] = useState(true);
  const [busy, setBusy] = useState(false);

  const handleKindChange = (nextKind: VaultKind) => {
    setKind(nextKind);
    if (!nameTouched) {
      setName(nextKind === "personal" ? "Personnel" : "");
    } else if (nextKind === "shared" && name.trim() === "Personnel") {
      setName("");
      setNameTouched(false);
    } else if (nextKind === "personal" && !name.trim()) {
      setName("Personnel");
    }
    if (nextKind === "personal") {
      setCustomPersonalPath(false);
      setPath("");
      setAdminPassword("");
      setAdminConfirm("");
    }
  };

  const showPathInput = kind === "shared" || customPersonalPath;
  const canSubmit =
    !busy &&
    name.trim().length > 0 &&
    password.length >= 8 &&
    (kind === "personal" ? !customPersonalPath || path.trim().length > 0 : path.trim().length > 0);

  const handleCreate = async () => {
    if (password.length < 8) {
      onToast("Mot de passe trop court", "error", "Minimum 8 caractères requis.");
      return;
    }
    if (password !== confirmPassword) {
      onToast("Mots de passe différents", "error", "La confirmation ne correspond pas.");
      return;
    }
    if (kind === "shared" && adminPassword.trim().length > 0) {
      if (adminPassword.length < 8) {
        onToast("Code admin trop court", "error", "Minimum 8 caractères requis.");
        return;
      }
      if (adminPassword !== adminConfirm) {
        onToast("Codes admin différents", "error", "La confirmation admin ne correspond pas.");
        return;
      }
    }
    if (!canSubmit) return;

    setBusy(true);
    try {
      await api.createVault({
        path: showPathInput ? path.trim() : null,
        name: name.trim(),
        kind,
        password,
        admin_password: kind === "shared" && adminPassword.trim() ? adminPassword : null,
        remember_on_this_pc: rememberPc,
        color: null,
      });
      await onCreated();
      onToast("Coffre créé", "success", name.trim());
    } catch (err) {
      onToast("Erreur création coffre", "error", String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="rounded-2xl bg-[var(--bg-input)] border border-[var(--accent-ring)] p-3.5 flex flex-col gap-3">
      <div className="flex items-center justify-between gap-2">
        <span className="text-xs font-semibold text-[var(--text-primary)]">Nouveau coffre</span>
        <SegmentedControl
          value={kind}
          onChange={handleKindChange}
          options={[
            { value: "shared", label: "Partagé" },
            { value: "personal", label: "Personnel" },
          ]}
        />
      </div>

      <Input
        label="Nom du coffre"
        value={name}
        onChange={(e) => {
          setName(e.target.value);
          setNameTouched(true);
        }}
        placeholder={kind === "shared" ? "Équipe IT" : "Personnel"}
      />

      {showPathInput ? (
        <div className="flex items-end gap-2">
          <div className="flex-1 min-w-0">
            <Input
              label={
                kind === "shared"
                  ? "Emplacement du fichier partagé"
                  : "Emplacement personnalisé"
              }
              mono
              value={path}
              onChange={(e) => setPath(e.target.value)}
              placeholder={
                kind === "shared"
                  ? "Dossier réseau, NAS ou cloud…"
                  : "Choisir un fichier .mvault…"
              }
            />
          </div>
          <Button
            size="md"
            icon={<FolderOpen className="w-3.5 h-3.5" />}
            onClick={() =>
              void pickVaultSavePath(
                kind === "shared" ? "equipe.mvault" : "personnel-extra.mvault",
              ).then((p) => p && setPath(p))
            }
          >
            Parcourir
          </Button>
        </div>
      ) : (
        <div className="flex items-center justify-between gap-2 text-[11px] text-[var(--text-muted)] px-1">
          <span>Enregistré automatiquement sur cet ordinateur.</span>
          <button
            type="button"
            onClick={() => setCustomPersonalPath(true)}
            className="text-[var(--accent-hover)] hover:underline cursor-pointer shrink-0"
          >
            Choisir un emplacement personnalisé
          </button>
        </div>
      )}

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
        <Input
          label="Mot de passe maître (min. 8 car.)"
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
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

      {kind === "shared" && (
        <div className="rounded-xl bg-[var(--bg-surface)] border border-indigo-400/20 p-2.5 flex flex-col gap-2">
          <div className="flex items-center gap-1.5 text-[11px] font-medium text-[var(--text-primary)]">
            <ShieldCheck className="w-3.5 h-3.5 text-indigo-400 shrink-0" />
            Mot de passe Administrateur (garde-fou équipe, recommandé)
          </div>
          <p className="text-[10.5px] text-[var(--text-muted)]">
            Empêche un collègue de modifier le mot de passe du coffre partagé sans ce code admin.
          </p>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
            <Input
              label="Code admin (optionnel)"
              type="password"
              value={adminPassword}
              onChange={(e) => setAdminPassword(e.target.value)}
              placeholder="Laisser vide si non souhaité"
            />
            <Input
              label="Confirmation admin"
              type="password"
              value={adminConfirm}
              onChange={(e) => setAdminConfirm(e.target.value)}
              placeholder="••••••••"
            />
          </div>
        </div>
      )}

      <div className="flex items-center justify-between gap-3 px-1">
        <span className="text-xs text-[var(--text-secondary)]">
          Se souvenir sur ce PC au démarrage
        </span>
        <ToggleSwitch
          checked={rememberPc}
          ariaLabel="Se souvenir sur ce PC"
          onChange={setRememberPc}
        />
      </div>

      <div className="flex items-center justify-end gap-2">
        <Button size="sm" variant="ghost" onClick={onCancel}>
          Annuler
        </Button>
        <Button
          variant="primary"
          size="sm"
          disabled={!canSubmit}
          onClick={() => void handleCreate()}
        >
          Créer le coffre
        </Button>
      </div>
    </div>
  );
}
