import { Activity, Lock, RefreshCw } from "lucide-react";
import type { UiDensity, VaultSummary } from "../../types/models";

interface StatusBarProps {
  vaults: VaultSummary[];
  connectionCount: number;
  onlineCount: number;
  offlineCount: number;
  isScanningProbes: boolean;
  onRefreshProbes: () => void;
  density: UiDensity;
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
  density,
  lastSyncAt,
  onRefreshSync,
}: StatusBarProps) {
  const unlockedCount = vaults.filter((v) => v.status === "unlocked").length;
  const lockedCount = vaults.filter((v) => v.status === "locked").length;
  const hasShared = vaults.some((v) => v.kind === "shared");

  return (
    <footer className="h-6 shrink-0 flex items-center justify-between px-3 border-t border-[var(--border-subtle)] bg-[var(--bg-sidebar)] text-[11px] text-[var(--text-muted)]">
      <div className="flex items-center gap-3">
        <span>
          {unlockedCount}/{vaults.length} coffre{vaults.length > 1 ? "s" : ""} actif
          {unlockedCount > 1 ? "s" : ""}
        </span>
        {lockedCount > 0 && (
          <span className="inline-flex items-center gap-1 text-amber-400">
            <Lock className="w-3 h-3" />
            {lockedCount} verrouillé{lockedCount > 1 ? "s" : ""}
          </span>
        )}
        <span>{connectionCount} connexions</span>
        <button
          type="button"
          onClick={onRefreshProbes}
          title="Actualiser toutes les sondes UP/DOWN"
          className="motion-fast inline-flex items-center gap-1.5 hover:text-[var(--text-primary)] cursor-pointer"
        >
          <Activity className={`w-3 h-3 ${isScanningProbes ? "animate-pulse text-amber-400" : "text-emerald-400"}`} />
          <span>
            <span className="text-emerald-400 font-mono-code">{onlineCount}</span> en ligne /{" "}
            <span className="text-rose-400 font-mono-code">{offlineCount}</span> hors ligne
          </span>
        </button>
        <span className="hidden sm:inline">
          Mode {density === "comfortable" ? "Confort" : "Cockpit"}
        </span>
      </div>

      <div className="flex items-center gap-3">
        {hasShared && (
          <button
            type="button"
            onClick={onRefreshSync}
            title="Synchroniser les coffres partagés maintenant"
            className="motion-fast inline-flex items-center gap-1 hover:text-[var(--text-primary)] cursor-pointer"
          >
            <RefreshCw className="w-3 h-3 text-emerald-400" />
            <span>
              Sync SMB {lastSyncAt.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
            </span>
          </button>
        )}
        <span className="hidden md:flex items-center gap-2">
          <span>
            <kbd>Ctrl</kbd> <kbd>K</kbd> Palette
          </span>
          <span>
            <kbd>Ctrl</kbd> <kbd>N</kbd> Connexion
          </span>
          <span>
            <kbd>Ctrl</kbd> <kbd>F</kbd> Filtrer
          </span>
        </span>
      </div>
    </footer>
  );
}
