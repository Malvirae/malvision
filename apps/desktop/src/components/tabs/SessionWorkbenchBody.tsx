import type { RefObject } from "react";
import { MonitorCheck } from "lucide-react";
import { getProtocolMeta } from "../../lib/protocols";
import type {
  MergedConnection,
  SessionTab,
  VaultSummary,
  ViewportBounds,
} from "../../types/models";
import { PillBadge } from "../ui/Badge";

interface SessionWorkbenchBodyProps {
  surfaceRef: RefObject<HTMLDivElement | null>;
  session: SessionTab;
  connection: MergedConnection | null;
  vault?: VaultSummary;
  endpoint: string;
  bounds: ViewportBounds;
}

export function SessionWorkbenchBody({
  surfaceRef,
  session,
  connection,
  vault,
  endpoint,
  bounds,
}: SessionWorkbenchBodyProps) {
  const meta = getProtocolMeta(session.protocol);

  return (
    <div
      ref={surfaceRef}
      className="flex-1 min-w-0 min-h-0 flex flex-col items-center justify-center p-6 relative overflow-auto"
      style={{
        background: `radial-gradient(circle at 50% 25%, ${meta.softBg}, transparent 55%)`,
      }}
    >
      <div className="w-full max-w-xl rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-5 flex flex-col gap-4 shadow-sm">
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <div
              className="w-10 h-10 rounded-lg flex items-center justify-center shrink-0 border border-[var(--border-subtle)]"
              style={{ backgroundColor: meta.softBg, color: meta.accent }}
            >
              <MonitorCheck className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <div className="flex items-center gap-2">
                <h3 className="text-sm font-semibold text-[var(--text-primary)] truncate">
                  {session.title}
                </h3>
                <PillBadge tone={vault?.kind === "shared" ? "neutral" : "indigo"}>
                  {vault?.name ?? "Coffre"}
                </PillBadge>
              </div>
              <p className="font-mono-code text-xs text-[var(--text-secondary)] mt-0.5 truncate allow-select">
                {endpoint}
              </p>
            </div>
          </div>
          <PillBadge tone="indigo">{meta.label}</PillBadge>
        </div>

        <div className="grid grid-cols-2 gap-2.5 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 text-xs">
          <InfoCell label="Utilisateur" value={session.username ?? "Non défini"} mono />
          <InfoCell
            label="Identifiant"
            value={
              connection?.override_credential_id
                ? `${connection.credential_name ?? "Perso"} (surcharge)`
                : connection?.credential_name ??
                  (connection?.has_inline_secret ? "Secret inline" : "Aucun")
            }
          />
          <InfoCell
            label="Conteneur natif"
            value={`${bounds.width} × ${bounds.height} px`}
            mono
          />
          <InfoCell
            label="Visibilité airspace"
            value={bounds.visible ? "Visible (actif)" : "Masqué (modale/overlay)"}
          />
        </div>

        <div className="rounded-lg border border-dashed border-[var(--border-strong)] bg-[var(--bg-sidebar)]/60 px-3.5 py-3 text-xs text-[var(--text-secondary)] leading-relaxed">
          <strong className="text-[var(--text-primary)]">Workbench de session prêt :</strong>{" "}
          les coordonnées réelles du viewport et les états d'occlusion sont suivis en temps réel
          pour le branchement des moteurs natifs (RDP MsTscAx, SFTP/FTP, WebView2 et clients
          externes en Phases 7 et 8).
        </div>
      </div>
    </div>
  );
}

function InfoCell({ label, value, mono = false }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="min-w-0">
      <div className="text-[10px] uppercase tracking-wider text-[var(--text-muted)]">{label}</div>
      <div className={`text-[var(--text-primary)] truncate mt-0.5 ${mono ? "font-mono-code" : ""}`}>
        {value}
      </div>
    </div>
  );
}
