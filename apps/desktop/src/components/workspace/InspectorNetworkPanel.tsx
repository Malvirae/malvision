import { Activity, Power, RefreshCw, X } from "lucide-react";
import type { HostProbeResult, MergedConnection, WolWatchState } from "../../types/models";
import { Button } from "../ui/Button";
import { StatusDot } from "../ui/StatusDot";

interface InspectorNetworkPanelProps {
  item: MergedConnection;
  probe?: HostProbeResult;
  wolWatch?: WolWatchState;
  onProbeOne: (connId: string) => void;
  onOpenNetworkDiag: (item: MergedConnection) => void;
  onWakeAndWait: (item: MergedConnection) => void;
  onCancelWake: (connId: string) => void;
}

export function InspectorNetworkPanel({
  item,
  probe,
  wolWatch,
  onProbeOne,
  onOpenNetworkDiag,
  onWakeAndWait,
  onCancelWake,
}: InspectorNetworkPanelProps) {
  const isP2p =
    item.connection.protocol === "anydesk" || item.connection.protocol === "rustdesk";

  return (
    <div className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2.5 text-xs">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <span className="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-secondary)]">
            Statut réseau
          </span>
          {!isP2p ? (
            <StatusDot probe={probe} showLatency size="md" />
          ) : (
            <span className="text-[11px] text-[var(--text-muted)]">P2P / ID</span>
          )}
        </div>
        {!isP2p && (
          <button
            type="button"
            onClick={() => onProbeOne(item.connection.id)}
            title="Vérifier le statut maintenant"
            className="p-1 rounded text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <RefreshCw
              className={`w-3.5 h-3.5 ${probe?.state === "checking" ? "animate-spin text-amber-400" : ""}`}
            />
          </button>
        )}
      </div>

      <Button
        variant="secondary"
        size="sm"
        icon={<Activity className="w-3.5 h-3.5 text-emerald-400 shrink-0" />}
        onClick={() => onOpenNetworkDiag(item)}
        className="w-full"
      >
        Diagnostic réseau
      </Button>

      {item.connection.wol &&
        (wolWatch?.waiting ? (
          <div className="flex items-center justify-between gap-2 rounded-md bg-sky-500/10 border border-sky-500/30 px-2.5 py-1.5">
            <span className="text-[11px] text-sky-300 truncate">
              Réveil en cours… {wolWatch.elapsedSecs}s
            </span>
            <Button
              size="xs"
              variant="ghost"
              icon={<X className="w-3 h-3 text-rose-400" />}
              onClick={() => onCancelWake(item.connection.id)}
            >
              Annuler
            </Button>
          </div>
        ) : (
          <Button
            variant="secondary"
            size="sm"
            icon={<Power className="w-3.5 h-3.5 text-sky-400 shrink-0" />}
            onClick={() => onWakeAndWait(item)}
            className="w-full"
          >
            Réveiller &amp; attendre
          </Button>
        ))}
    </div>
  );
}
