import { useEffect, useState } from "react";
import { Check, ClipboardCopy, FolderOpen, RefreshCw } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import type { ToastTone } from "../../hooks/useToasts";
import { api } from "../../lib/api";
import type { AppInfoDto, UiSettings, UpdateCheckResultDto } from "../../types/models";
import { Button } from "../ui/Button";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { SettingsRow } from "./SettingsRow";

interface SettingsAboutSectionProps {
  draft: UiSettings;
  onChange: (next: UiSettings) => void;
  dataDir: string;
  isPortable: boolean;
  onCheckUpdatesNow?: (feedUrlOverride: string) => Promise<UpdateCheckResultDto>;
  onToast?: (title: string, tone?: ToastTone, detail?: string) => void;
}

export function SettingsAboutSection({
  draft,
  onChange,
  dataDir,
  isPortable,
  onCheckUpdatesNow,
  onToast,
}: SettingsAboutSectionProps) {
  const [info, setInfo] = useState<AppInfoDto | null>(null);
  const [updateResult, setUpdateResult] = useState<UpdateCheckResultDto | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [copiedDiag, setCopiedDiag] = useState(false);

  useEffect(() => {
    void api.appGetInfo().then(setInfo).catch(() => {});
  }, []);

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    setUpdateError(null);
    try {
      const feed = draft.update_feed_url.trim();
      const res = onCheckUpdatesNow
        ? await onCheckUpdatesNow(feed)
        : await api.appCheckUpdates(feed || null);
      setUpdateResult(res);
    } catch (err) {
      setUpdateResult(null);
      setUpdateError(String(err));
      onToast?.("Erreur vérification mise à jour", "error", String(err));
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleCopyDiagnostics = async () => {
    try {
      const report = await api.appExportDiagnostics();
      await navigator.clipboard.writeText(report);
      setCopiedDiag(true);
      onToast?.(
        "Diagnostic anonymisé copié",
        "success",
        "Aucun hôte, IP, utilisateur ni secret inclus.",
      );
      window.setTimeout(() => setCopiedDiag(false), 1800);
    } catch (err) {
      onToast?.("Erreur export diagnostic", "error", String(err));
    }
  };

  const portableActive = info?.is_portable ?? isPortable;

  return (
    <div className="flex flex-col">
      <div className="pb-4 border-b border-[var(--border-subtle)] flex items-center justify-between gap-3">
        <div className="flex items-center gap-3 min-w-0">
          <div className="lg-card h-11 w-11 rounded-2xl flex items-center justify-center shrink-0">
            <img src={malvisionLogo} alt="Malvision" className="w-6 h-6 object-contain" />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="text-sm font-semibold text-[var(--text-primary)]">
                Malvision {info?.version ?? "2.0.0"}
              </span>
              <span
                className={`font-mono-code text-[10px] px-2 py-0.5 rounded-full font-semibold border ${
                  portableActive
                    ? "bg-emerald-500/15 border-emerald-400/35 text-emerald-400"
                    : "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                }`}
              >
                {portableActive ? "Portable" : "Installé"}
              </span>
            </div>
            <p className="text-[11px] text-[var(--text-muted)] mt-0.5">
              Clean Slate · Zero-Trust XChaCha20-Poly1305 · {info?.rust_target ?? "x86_64-windows"}
            </p>
          </div>
        </div>
      </div>

      <SettingsRow
        title="Dossier de données locales"
        description={info?.data_dir ?? dataDir}
      >
        <Button
          size="xs"
          variant="secondary"
          icon={<FolderOpen className="w-3 h-3" />}
          onClick={() =>
            void api
              .appOpenDataDir()
              .catch((e) => onToast?.("Impossible d'ouvrir le dossier", "error", String(e)))
          }
        >
          Ouvrir le dossier
        </Button>
      </SettingsRow>

      <SettingsRow
        title="Vérifier automatiquement les mises à jour au lancement"
        description="Vérification silencieuse (SHA-256 + Ed25519 si configuré) sans interruption hors-ligne."
      >
        <ToggleSwitch
          checked={draft.auto_check_updates}
          onChange={(next) => onChange({ ...draft, auto_check_updates: next })}
          ariaLabel="Vérifier automatiquement les mises à jour au lancement"
        />
      </SettingsRow>

      <div className="py-3 border-b border-[var(--border-subtle)] flex flex-col gap-2">
        <div className="flex items-center justify-between gap-3">
          <div className="min-w-0">
            <div className="text-xs font-medium text-[var(--text-primary)]">
              Source des mises à jour (URL HTTPS ou partage réseau latest.json)
            </div>
            <p className="text-[11px] text-[var(--text-muted)] mt-0.5 leading-snug">
              Ex.{" "}
              <span className="font-mono-code">https://…/latest.json</span> ou{" "}
              <span className="font-mono-code">\\serveur\partage\malvision\latest.json</span>
            </p>
          </div>
          <Button
            size="xs"
            variant="secondary"
            disabled={checkingUpdate}
            icon={<RefreshCw className={`w-3 h-3 ${checkingUpdate ? "animate-spin" : ""}`} />}
            onClick={() => void handleCheckUpdates()}
          >
            Vérifier maintenant
          </Button>
        </div>
        <input
          type="text"
          value={draft.update_feed_url}
          onChange={(e) => onChange({ ...draft, update_feed_url: e.target.value })}
          placeholder="https://github.com/.../releases/latest/download/latest.json"
          className="glass-input h-8 px-3 rounded-xl text-[11px] font-mono-code text-[var(--text-primary)] w-full"
        />
        {updateResult && (
          <div
            className={`px-3 py-2 rounded-xl border text-[11px] ${
              updateResult.status === "update_available"
                ? "bg-emerald-500/12 border-emerald-400/35 text-emerald-300"
                : "bg-[var(--bg-input)] border-[var(--border-subtle)] text-[var(--text-secondary)]"
            }`}
          >
            {updateResult.message}
          </div>
        )}
        {updateError && (
          <div className="px-3 py-2 rounded-xl bg-rose-500/12 border border-rose-400/35 text-[11px] text-rose-300">
            {updateError}
          </div>
        )}
      </div>

      <SettingsRow
        title="Diagnostic technique anonymisé"
        description="Copie un rapport JSON sans aucune IP, aucun hôte, aucun identifiant ni mot de passe."
      >
        <Button
          size="xs"
          variant="secondary"
          icon={
            copiedDiag ? (
              <Check className="w-3 h-3 text-emerald-400" />
            ) : (
              <ClipboardCopy className="w-3 h-3" />
            )
          }
          onClick={() => void handleCopyDiagnostics()}
        >
          {copiedDiag ? "Copié !" : "Copier le diagnostic"}
        </Button>
      </SettingsRow>
    </div>
  );
}
