import { ExternalLink, Sparkles, X } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { api } from "../../lib/api";
import { Button } from "../ui/Button";
import { PatchNotesView } from "../ui/PatchNotesView";

interface WhatsNewModalProps {
  open: boolean;
  version: string;
  notes: string;
  releasesUrl: string;
  onClose: () => void;
}

export function WhatsNewModal({
  open,
  version,
  notes,
  releasesUrl,
  onClose,
}: WhatsNewModalProps) {
  if (!open) return null;

  return (
    <div
      className="glass-backdrop-in fixed inset-0 z-[66] flex items-center justify-center bg-black/50 backdrop-blur-md p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="lg-modal glass-modal-in w-[580px] max-w-[92vw] max-h-[84vh] rounded-[26px] overflow-hidden flex flex-col">
        <div className="relative z-10 px-6 py-4 border-b border-[var(--border-subtle)] flex items-center justify-between gap-3 bg-gradient-to-r from-indigo-500/14 via-purple-500/10 to-cyan-500/10">
          <div className="flex items-center gap-3.5 min-w-0">
            <div className="lg-card h-12 w-12 rounded-2xl flex items-center justify-center shrink-0">
              <img src={malvisionLogo} alt="Malvision" className="w-7 h-7 object-contain" />
            </div>
            <div className="min-w-0">
              <div className="flex items-center gap-2 flex-wrap">
                <Sparkles className="w-4 h-4 text-amber-300 shrink-0" />
                <h2 className="text-[15px] font-semibold tracking-tight text-[var(--text-primary)]">
                  Hey, bienvenue dans Malvision {version} !
                </h2>
              </div>
              <p className="text-[11.5px] text-[var(--text-secondary)] mt-0.5">
                Voici ce qui est neuf dans cette version
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer"
            className="motion-fast p-1.5 rounded-full text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer shrink-0"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="relative z-10 flex-1 min-h-0 overflow-y-auto px-6 py-4">
          <div className="lg-card rounded-2xl p-4">
            <PatchNotesView markdown={notes} />
          </div>
        </div>

        <div className="relative z-10 px-6 py-3.5 border-t border-[var(--border-subtle)] flex items-center justify-between gap-3 shrink-0">
          <button
            type="button"
            onClick={() => void api.appOpenExternalUrl(releasesUrl).catch(() => {})}
            className="inline-flex items-center gap-1.5 text-[11px] text-[var(--text-muted)] hover:text-[var(--accent-hover)] cursor-pointer transition-colors"
          >
            <ExternalLink className="w-3 h-3" />
            Voir sur GitHub
          </button>

          <Button variant="primary" icon={<Sparkles className="w-3.5 h-3.5" />} onClick={onClose}>
            Super, c&apos;est parti !
          </Button>
        </div>
      </div>
    </div>
  );
}
