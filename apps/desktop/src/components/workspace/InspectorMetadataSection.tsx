import { formatRelativeTime } from "../../lib/tree";
import type { MergedConnection } from "../../types/models";
import { PillBadge } from "../ui/Badge";

export function InspectorMetadataSection({ item }: { item: MergedConnection }) {
  return (
    <div className="py-3 border-b border-[var(--border-subtle)] flex flex-col gap-2 text-xs">
      <DetailRow label="Utilisateur" value={item.connection.username ?? "—"} mono />
      <DetailRow
        label="Identifiant"
        value={
          item.override_credential_id
            ? `${item.credential_name ?? "Perso"} (surcharge)`
            : item.credential_name ?? (item.has_inline_secret ? "Secret inline" : "—")
        }
      />
      <DetailRow label="Dernière session" value={formatRelativeTime(item.last_connected_at)} />
      <ProtocolDetails item={item} />
      {item.tag_names.length > 0 && (
        <div className="flex flex-wrap gap-1 pt-1">
          {item.tag_names.map((t) => (
            <PillBadge key={t}>#{t}</PillBadge>
          ))}
        </div>
      )}
    </div>
  );
}

function DetailRow({ label, value, mono = false }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="flex items-center justify-between gap-2">
      <span className="text-[var(--text-muted)] shrink-0">{label}</span>
      <span className={`text-[var(--text-primary)] truncate allow-select ${mono ? "font-mono-code" : ""}`}>
        {value}
      </span>
    </div>
  );
}

function ProtocolDetails({ item }: { item: MergedConnection }) {
  const cfg = item.connection.protocol_config;
  switch (cfg.type) {
    case "rdp":
      return (
        <>
          <DetailRow label="Domaine RDP" value={cfg.domain ?? "—"} mono />
          <DetailRow label="Gateway" value={cfg.gateway_host ?? "—"} mono />
          <DetailRow
            label="Affichage"
            value={cfg.multi_monitor ? "Multi-écrans" : cfg.dynamic_resolution ? "Dynamique" : "Fixe"}
          />
        </>
      );
    case "ssh":
      return (
        <>
          <DetailRow label="Jump Host" value={cfg.jump_host ?? "—"} mono />
          <DetailRow label="Tunnels" value={String(cfg.port_forwards.length)} mono />
        </>
      );
    case "file_transfer":
      return (
        <>
          <DetailRow label="Chemin initial" value={cfg.initial_remote_path ?? "/"} mono />
          <DetailRow label="Mode" value={cfg.passive_mode ? "Passif" : "Actif"} />
        </>
      );
    case "web":
      return <DetailRow label="URL" value={cfg.url} mono />;
    case "external_app":
      return <DetailRow label="ID distant" value={cfg.remote_id || item.connection.host} mono />;
  }
}
