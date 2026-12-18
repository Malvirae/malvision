import { Activity, Lock, RefreshCw } from "lucide-react";
import type { VaultSummary } from "../../types/models";

interface StatusBarProps {
  vaults: VaultSummary[];
  connectionCount: number;
  onlineCount: number;
  offlineCount: number;
  isScanningProbes: boolean;
  onRefreshProbes: () => void;
  lastSyncAt: Date;
  onRefreshSync: () => void;
}

export function StatusBar({
  vaults,
  connectionCount,
  onlineCount,
  offlineCount,
  isScanningProbes,
  onRefreshProbes,
  lastSyncAt,
  onRefreshSync,
}: StatusBarProps) {
  const unlockedCount = vaults.filter((v) => v.status === "unlocked").length;
  const lockedCount = vaults.filter((v) => v.status === "locked").length;
  const hasShared = vaults.some((v) => v.kind === "shared");

  return (
    <footer className="relative z-10 h-7 shrink-0 flex items-center justify-between px-1 text-[11px] text-[var(--text-muted)] select-none">
      <div className="lg-pill h-6 px-3 rounded-full flex items-center gap-3">
        <button
          type="button"
          onClick={onRefreshProbes}
          title="Actualiser toutes les sondes UP/DOWN"
          className="motion-fast relative z-10 inline-flex items-center gap-1.5 hover:text-[var(--text-primary)] cursor-pointer"
        >
          <Activity
            className={`w-3 h-3 ${isScanningProbes ? "animate-spin text-amber-400" : "text-emerald-400"}`}
          />
          <span>
            <span className="text-emerald-400 font-mono-code font-medium">{onlineCount} UP</span> ·{" "}
            <span className="text-rose-400 font-mono-code font-medium">{offlineCount} DOWN</span>
          </span>
        </button>
        <span className="opacity-35">·</span>
        <span className="relative z-10">
          {unlockedCount}/{vaults.length} coffre{vaults.length > 1 ? "s" : ""}
        </span>
        {lockedCount > 0 && (
          <span className="relative z-10 inline-flex items-center gap-1 text-amber-400">
            <Lock className="w-3 h-3" />
            {lockedCount}
          </span>
        )}
        <span className="relative z-10 hidden sm:inline">{connectionCount} connexions</span>
      </div>

      <div className="lg-pill h-6 px-3 rounded-full flex items-center gap-3">
        {hasShared && (
          <button
            type="button"
            onClick={onRefreshSync}
            title={`Dernière synchronisation des coffres à ${lastSyncAt.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" })} — cliquer pour actualiser`}
            className="motion-fast relative z-10 inline-flex items-center gap-1 hover:text-[var(--text-primary)] cursor-pointer"
          >
            <RefreshCw className="w-3 h-3 text-emerald-400" />
            <span>
              Synchro {lastSyncAt.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
            </span>
          </button>
        )}
        <span className="relative z-10 hidden md:flex items-center gap-2">
          <span>
            <kbd>Ctrl</kbd> <kbd>K</kbd> Palette
          </span>
          <span>
            <kbd>Ctrl</kbd> <kbd>N</kbd> Connexion
          </span>
        </span>
      </div>
    </footer>
  );
}
