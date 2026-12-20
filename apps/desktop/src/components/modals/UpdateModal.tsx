import { ArrowRight, Download, ExternalLink, ShieldCheck, X } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { api } from "../../lib/api";
import type { UpdateCheckResultDto, UpdaterProgressEvent } from "../../types/models";
import { Button } from "../ui/Button";

interface UpdateModalProps {
  open: boolean;
  update: UpdateCheckResultDto | null;
  installing: boolean;
  progress: UpdaterProgressEvent | null;
  error: string | null;
  onClose: () => void;
  onInstall: () => void;
}

function formatBytes(bytes: number | null | undefined): string {
  if (!bytes || bytes <= 0) return "Taille inconnue";
  const mb = bytes / (1024 * 1024);
  if (mb >= 1) return `${mb.toFixed(1)} Mo`;
  return `${Math.round(bytes / 1024)} Ko`;
}

function formatDate(iso: string | null | undefined): string | null {
  if (!iso) return null;
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return null;
  return d.toLocaleDateString("fr-FR", { day: "2-digit", month: "long", year: "numeric" });
}

function stageLabel(stage: string): string {
  switch (stage) {
    case "downloading":
      return "Téléchargement depuis GitHub Releases…";
    case "verifying":
      return "Vérification cryptographique SHA-256…";
    case "installing":
      return "Préparation de l'installation par-dessus…";
    case "relaunching":
      return "Redémarrage de Malvision…";
    default:
      return "Préparation…";
  }
}

export function UpdateModal({
  open,
  update,
  installing,
  progress,
  error,
  onClose,
  onInstall,
}: UpdateModalProps) {
  if (!open || !update) return null;

  const formattedDate = formatDate(update.pub_date);
  const pct = progress ? Math.max(0, Math.min(100, progress.percent)) : 0;

  return (
    <div
      className="glass-backdrop-in fixed inset-0 z-[65] flex items-center justify-center bg-black/50 backdrop-blur-md p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget && !installing) onClose();
      }}
    >
      <div className="lg-modal glass-modal-in w-[540px] max-w-[92vw] rounded-[24px] overflow-hidden flex flex-col">
        <div className="relative z-10 px-5 py-4 border-b border-[var(--border-subtle)] flex items-center justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <div className="lg-card h-11 w-11 rounded-2xl flex items-center justify-center shrink-0">
              <img src={malvisionLogo} alt="Malvision" className="w-6 h-6 object-contain" />
            </div>
            <div className="min-w-0">
              <h2 className="text-sm font-semibold text-[var(--text-primary)]">
                Nouvelle version disponible
              </h2>
              <div className="flex items-center gap-2 mt-0.5 flex-wrap">
                <span className="font-mono-code text-[11px] text-[var(--text-muted)]">
                  v{update.current_version}
                </span>
                <ArrowRight className="w-3 h-3 text-[var(--accent-hover)]" />
                <span className="font-mono-code text-[11px] font-semibold px-2 py-0.5 rounded-full bg-emerald-500/18 border border-emerald-400/35 text-emerald-400">
                  v{update.latest_version}
                </span>
                <span className="font-mono-code text-[10px] px-2 py-0.5 rounded-full bg-[var(--accent-soft)] border border-[var(--accent-ring)] text-[var(--accent-hover)]">
                  {update.is_portable_asset ? "Portable (données conservées)" : "Installeur par-dessus"}
                </span>
              </div>
            </div>
          </div>

          <button
            type="button"
            disabled={installing}
            onClick={onClose}
            className="motion-fast p-1.5 rounded-full text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] disabled:opacity-35 cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="relative z-10 px-5 py-4 flex flex-col gap-3.5">
          <div className="flex items-center justify-between text-[11px] text-[var(--text-muted)]">
            <span>{formattedDate ? `Publiée le ${formattedDate}` : "Publication GitHub"}</span>
            <span className="flex items-center gap-1.5 font-mono-code">
              <ShieldCheck className="w-3.5 h-3.5 text-emerald-400" />
              {formatBytes(update.asset_size)} · SHA-256
            </span>
          </div>

          <div className="lg-card rounded-2xl p-3.5 max-h-52 overflow-y-auto allow-select">
            <div className="text-[11px] font-medium text-[var(--text-secondary)] mb-1.5">
              Notes de version
            </div>
            <div className="text-xs text-[var(--text-primary)] whitespace-pre-wrap leading-relaxed">
              {update.release_notes?.trim() || "Améliorations de stabilité et de sécurité."}
            </div>
          </div>

          {installing && progress && (
            <div className="lg-card rounded-2xl p-3.5 flex flex-col gap-2">
              <div className="flex items-center justify-between text-[11px]">
                <span className="text-[var(--text-primary)] font-medium">
                  {stageLabel(progress.stage)}
                </span>
                <span className="font-mono-code text-[var(--accent-hover)] font-semibold">
                  {pct}%
                </span>
              </div>
              <div className="h-2.5 rounded-full bg-white/10 border border-white/10 overflow-hidden p-0.5">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-[#4F46E5] via-[#6366F1] to-[#22D3EE] transition-all duration-200"
                  style={{ width: `${Math.max(4, pct)}%` }}
                />
              </div>
              {progress.stage === "downloading" && progress.total_bytes > 0 && (
                <div className="font-mono-code text-[10px] text-[var(--text-muted)] text-right">
                  {formatBytes(progress.downloaded_bytes)} / {formatBytes(progress.total_bytes)}
                </div>
              )}
            </div>
          )}

          {error && (
            <div className="rounded-xl px-3 py-2 text-[11px] bg-rose-500/15 border border-rose-400/35 text-rose-300">
              {error}
            </div>
          )}
        </div>

        <div className="relative z-10 px-5 py-3.5 border-t border-[var(--border-subtle)] flex items-center justify-between gap-2">
          {update.html_url ? (
            <button
              type="button"
              onClick={() => void api.appOpenExternalUrl(update.html_url).catch(() => {})}
              className="inline-flex items-center gap-1.5 text-[11px] text-[var(--text-muted)] hover:text-[var(--accent-hover)] cursor-pointer transition-colors"
            >
              <ExternalLink className="w-3 h-3" />
              Voir la release sur GitHub
            </button>
          ) : (
            <span />
          )}

          <div className="flex items-center gap-2">
            <Button variant="ghost" disabled={installing} onClick={onClose}>
              Plus tard
            </Button>
            <Button
              variant="primary"
              disabled={installing}
              icon={<Download className="w-3.5 h-3.5" />}
              onClick={onInstall}
            >
              {installing ? "Installation en cours…" : "Télécharger et installer"}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
