import { useEffect, useRef, useState } from "react";
import {
  Columns2,
  Copy,
  ExternalLink,
  KeyRound,
  MonitorCheck,
  Power,
  RefreshCw,
  Save,
  StickyNote,
  X,
} from "lucide-react";
import { formatHostPort, getProtocolMeta } from "../../lib/protocols";
import type {
  MergedConnection,
  SessionTab,
  VaultSummary,
  ViewportBounds,
} from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { Button } from "../ui/Button";

interface SessionViewportProps {
  session: SessionTab;
  connection: MergedConnection | null;
  vault?: VaultSummary;
  clipboardClearSecs: number;
  isObscured: boolean;
  isDetached?: boolean;
  onBoundsChange?: (sessionId: string, bounds: ViewportBounds) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onReconnect: (sessionId: string) => void;
  onSplitHorizontal?: (sessionId: string) => void;
  onDetach?: (sessionId: string) => void;
  onClose: (sessionId: string) => void;
  onSavePersonalNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onSaveSharedNotes: (item: MergedConnection, notes: string) => Promise<void>;
}

export function SessionViewport({
  session,
  connection,
  vault,
  clipboardClearSecs,
  isObscured,
  isDetached = false,
  onBoundsChange,
  onCopyHost,
  onCopyPassword,
  onSendWol,
  onReconnect,
  onSplitHorizontal,
  onDetach,
  onClose,
  onSavePersonalNotes,
  onSaveSharedNotes,
}: SessionViewportProps) {
  const surfaceRef = useRef<HTMLDivElement>(null);
  const [bounds, setBounds] = useState<ViewportBounds>({
    x: 0,
    y: 0,
    width: 0,
    height: 0,
    visible: !isObscured,
  });
  const [notesOpen, setNotesOpen] = useState(false);
  const [noteTab, setNoteTab] = useState<"personal" | "shared">("personal");
  const [personalDraft, setPersonalDraft] = useState("");
  const [sharedDraft, setSharedDraft] = useState("");
  const [savingNotes, setSavingNotes] = useState(false);

  useEffect(() => {
    if (!connection) return;
    setPersonalDraft(connection.personal_notes_markdown ?? "");
    setSharedDraft(connection.connection.notes_markdown);
  }, [connection]);

  useEffect(() => {
    const el = surfaceRef.current;
    if (!el) return;

    const measure = () => {
      const rect = el.getBoundingClientRect();
      const next: ViewportBounds = {
        x: Math.round(rect.left),
        y: Math.round(rect.top),
        width: Math.round(rect.width),
        height: Math.round(rect.height),
        visible: !isObscured && rect.width > 0 && rect.height > 0,
      };
      setBounds(next);
      onBoundsChange?.(session.session_id, next);
    };

    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    window.addEventListener("resize", measure);
    return () => {
      ro.disconnect();
      window.removeEventListener("resize", measure);
    };
  }, [isObscured, onBoundsChange, session.session_id]);

  const meta = getProtocolMeta(session.protocol);
  const endpoint = formatHostPort(session.host, session.protocol, session.port);
  const isReadOnlyShared = Boolean(vault?.is_read_only);

  const handleSaveNotes = async () => {
    if (!connection) return;
    setSavingNotes(true);
    try {
      if (noteTab === "personal") {
        await onSavePersonalNotes(connection, personalDraft);
      } else {
        await onSaveSharedNotes(connection, sharedDraft);
      }
    } finally {
      setSavingNotes(false);
    }
  };

  return (
    <div className="flex-1 min-w-0 min-h-0 flex flex-col bg-[var(--bg-app)]">
      <div className="h-9 shrink-0 px-2.5 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex items-center justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <ProtocolBadge protocol={session.protocol} compact />
          <span className="text-xs font-semibold text-[var(--text-primary)] truncate">
            {session.title}
          </span>
          <span className="font-mono-code text-[11px] text-[var(--text-muted)] truncate allow-select">
            {endpoint}
          </span>
          <PillBadge tone={session.status === "connected" ? "emerald" : "amber"}>
            {session.status === "connected" ? "Prête" : session.status}
          </PillBadge>
        </div>

        <div className="flex items-center gap-1 shrink-0">
          <Button
            size="xs"
            variant="ghost"
            icon={<Copy className="w-3 h-3 shrink-0" />}
            onClick={() => onCopyHost(session.host)}
            title="Copier l'hôte"
          >
            Hôte
          </Button>
          <Button
            size="xs"
            variant="ghost"
            icon={<KeyRound className="w-3 h-3 shrink-0" />}
            onClick={() => onCopyPassword(session.connection_id)}
            title={`Copier le secret (${clipboardClearSecs}s)`}
          >
            Secret
          </Button>
          {connection?.connection.wol && (
            <Button
              size="xs"
              variant="ghost"
              icon={<Power className="w-3 h-3 text-sky-400 shrink-0" />}
              onClick={() => onSendWol(connection)}
              title={`Wake-on-LAN (${connection.connection.wol.mac})`}
            >
              WoL
            </Button>
          )}
          <Button
            size="xs"
            variant={notesOpen ? "secondary" : "ghost"}
            icon={<StickyNote className="w-3 h-3 shrink-0" />}
            onClick={() => setNotesOpen((v) => !v)}
            title="Notes rapides"
          >
            Notes
          </Button>
          <Button
            size="xs"
            variant="ghost"
            icon={<RefreshCw className="w-3 h-3 shrink-0" />}
            onClick={() => onReconnect(session.session_id)}
            title="Réinitialiser la session"
          />
          {!isDetached && onSplitHorizontal && (
            <Button
              size="xs"
              variant="ghost"
              icon={<Columns2 className="w-3 h-3 shrink-0" />}
              onClick={() => onSplitHorizontal(session.session_id)}
              title="Split côte à côte"
            />
          )}
          {!isDetached && onDetach && (
            <Button
              size="xs"
              variant="ghost"
              icon={<ExternalLink className="w-3 h-3 shrink-0" />}
              onClick={() => onDetach(session.session_id)}
              title="Détacher dans une fenêtre dédiée"
            />
          )}
          <Button
            size="xs"
            variant="ghost"
            icon={<X className="w-3 h-3 text-rose-400 shrink-0" />}
            onClick={() => onClose(session.session_id)}
            title="Fermer la session"
          />
        </div>
      </div>

      <div className="flex-1 min-h-0 flex">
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
              pour le branchement des moteurs natifs (RDP MsTscAx, SSH/SFTP, WebView2 et clients
              externes en Phases 6 à 8).
            </div>
          </div>
        </div>

        {notesOpen && connection && (
          <aside className="w-64 shrink-0 border-l border-[var(--border-subtle)] bg-[var(--bg-sidebar)] p-3 flex flex-col gap-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
                Notes rapides
              </span>
              <Button
                size="xs"
                variant="ghost"
                disabled={savingNotes || (noteTab === "shared" && isReadOnlyShared)}
                icon={<Save className="w-3 h-3 shrink-0" />}
                onClick={() => void handleSaveNotes()}
              >
                Enregistrer
              </Button>
            </div>
            <div className="inline-flex rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] p-0.5 text-[11px]">
              <button
                type="button"
                onClick={() => setNoteTab("personal")}
                className={`flex-1 px-2 py-0.5 rounded cursor-pointer whitespace-nowrap ${
                  noteTab === "personal"
                    ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                Perso
              </button>
              <button
                type="button"
                onClick={() => setNoteTab("shared")}
                className={`flex-1 px-2 py-0.5 rounded cursor-pointer whitespace-nowrap ${
                  noteTab === "shared"
                    ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)] font-medium"
                    : "text-[var(--text-secondary)]"
                }`}
              >
                Partagées
              </button>
            </div>
            <textarea
              readOnly={noteTab === "shared" && isReadOnlyShared}
              value={noteTab === "personal" ? personalDraft : sharedDraft}
              onChange={(e) =>
                noteTab === "personal"
                  ? setPersonalDraft(e.target.value)
                  : setSharedDraft(e.target.value)
              }
              className="flex-1 min-h-0 w-full p-2 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] focus:border-[var(--accent)] focus:outline-none text-xs text-[var(--text-primary)] resize-none"
            />
          </aside>
        )}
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
