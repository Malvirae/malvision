import { useCallback, useMemo, useState } from "react";
import { useSpotlight } from "../../hooks/useSpotlight";
import type { HostProbeResult, MergedConnection, VaultSummary } from "../../types/models";
import { CockpitTableRow } from "./CockpitTableRow";

interface CockpitTableProps {
  connections: MergedConnection[];
  probeStatuses: Map<string, HostProbeResult>;
  vaults: VaultSummary[];
  selectedConnectionId: string | null;
  selectedTag: string | null;
  onSelect: (id: string) => void;
  onLaunch: (item: MergedConnection) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onClickTag: (tag: string) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (id: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onContextMenu: (item: MergedConnection, x: number, y: number) => void;
}

export function CockpitTable({
  connections,
  probeStatuses,
  vaults,
  selectedConnectionId,
  selectedTag,
  onSelect,
  onLaunch,
  onToggleFavorite,
  onClickTag,
  onCopyHost,
  onCopyPassword,
  onSendWol,
  onContextMenu,
}: CockpitTableProps) {
  const spotlight = useSpotlight();
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [starPopId, setStarPopId] = useState<string | null>(null);

  const vaultNames = useMemo(
    () => new Map(vaults.map((v) => [v.id, v.name])),
    [vaults],
  );

  const markCopied = useCallback((key: string) => {
    setCopiedId(key);
    window.setTimeout(() => setCopiedId((cur) => (cur === key ? null : cur)), 1100);
  }, []);

  const handleToggleFav = useCallback(
    (id: string, current: boolean) => {
      setStarPopId(id);
      onToggleFavorite(id, current);
    },
    [onToggleFavorite],
  );

  const handleCopyHost = useCallback(
    (id: string, host: string) => {
      onCopyHost(host);
      markCopied(`host-${id}`);
    },
    [markCopied, onCopyHost],
  );

  const handleCopySecret = useCallback(
    (id: string) => {
      onCopyPassword(id);
      markCopied(`sec-${id}`);
    },
    [markCopied, onCopyPassword],
  );

  return (
    <div className="flex flex-col gap-1.5">
      <div className="grid grid-cols-12 items-center h-7 px-3.5 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
        <div className="col-span-1">Proto</div>
        <div className="col-span-3">Nom</div>
        <div className="col-span-3">Hôte : Port</div>
        <div className="col-span-2">Statut</div>
        <div className="col-span-1">Coffre</div>
        <div className="col-span-2 text-right">Actions</div>
      </div>

      {connections.map((item, idx) => {
        const id = item.connection.id;
        const copiedKey =
          copiedId === `host-${id}` ? "host" : copiedId === `sec-${id}` ? "sec" : null;
        return (
          <CockpitTableRow
            key={id}
            item={item}
            probe={probeStatuses.get(id)}
            vaultName={item.vault_name || vaultNames.get(item.source_vault_id) || "Coffre"}
            selected={selectedConnectionId === id}
            selectedTag={selectedTag}
            copiedKey={copiedKey}
            starPopped={starPopId === id}
            delayMs={Math.min(idx * 14, 180)}
            onMouseMove={spotlight.onMouseMove}
            onMouseLeave={spotlight.onMouseLeave}
            onSelect={onSelect}
            onLaunch={onLaunch}
            onToggleFavorite={handleToggleFav}
            onClickTag={onClickTag}
            onCopyHost={handleCopyHost}
            onCopyPassword={handleCopySecret}
            onSendWol={onSendWol}
            onContextMenu={onContextMenu}
          />
        );
      })}
    </div>
  );
}
