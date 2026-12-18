import { Lock, Monitor, RefreshCw } from "lucide-react";
import type { NativeMstscLaunchResult } from "../../types/models";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

interface NativeMstscCardProps {
  launch: NativeMstscLaunchResult | null;
  error: string | null;
  busy: boolean;
  onSwitchEmbedded: () => void;
  onRelaunch: () => void;
}

export function NativeMstscCard({
  launch,
  error,
  busy,
  onSwitchEmbedded,
  onRelaunch,
}: NativeMstscCardProps) {
  return (
    <div className="flex-1 min-w-0 min-h-0 flex items-center justify-center p-6 bg-[var(--bg-app)]">
      <div
        className="w-full max-w-lg rounded-xl bg-[var(--bg-surface)] border border-[var(--border-strong)] p-6 flex flex-col gap-4 text-xs"
        style={{ boxShadow: "var(--shadow-popover)" }}
      >
        <div className="flex items-start gap-3">
          <div className="w-9 h-9 rounded-lg bg-sky-500/15 text-sky-400 flex items-center justify-center shrink-0">
            <Monitor className="w-5 h-5" />
          </div>
          <div className="min-w-0">
            <h3 className="text-sm font-semibold text-[var(--text-primary)]">
              Session RDP multi-écrans ouverte dans Windows (mstsc)
            </h3>
            <p className="text-[11px] text-[var(--text-secondary)] mt-1 leading-relaxed">
              Le client natif Windows gère tous vos écrans, DPI mixtes et barres des tâches sans limitation ActiveX.
            </p>
          </div>
        </div>

        {launch && (
          <div className="flex flex-wrap items-center gap-2 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3">
            <span className="font-mono-code text-[11px] text-[var(--text-primary)]">
              {launch.host}:{launch.port} · PID {launch.pid}
            </span>
            {launch.credential_injected && (
              <PillBadge tone="emerald">
                <Lock className="w-3 h-3 shrink-0" />
                Identifiant éphémère CredMan
              </PillBadge>
            )}
          </div>
        )}

        {error && (
          <div className="rounded-lg bg-rose-500/10 border border-rose-500/30 p-3 text-rose-300">
            {error}
          </div>
        )}

        <div className="flex items-center justify-end gap-2 pt-1 flex-wrap">
          <Button size="sm" variant="secondary" disabled={busy} onClick={onSwitchEmbedded}>
            Basculer en mode intégré (1 écran)
          </Button>
          <Button
            size="sm"
            variant="primary"
            disabled={busy}
            icon={<RefreshCw className="w-3.5 h-3.5" />}
            onClick={onRelaunch}
          >
            Relancer en multi-écrans
          </Button>
        </div>
      </div>
    </div>
  );
}
