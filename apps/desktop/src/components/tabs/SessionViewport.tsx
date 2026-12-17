import { useEffect, useRef, useState } from "react";
import {
  Code2,
  Columns2,
  Copy,
  Eraser,
  ExternalLink,
  KeyRound,
  Power,
  RefreshCw,
  Search,
  StickyNote,
  X,
} from "lucide-react";
import { formatHostPort } from "../../lib/protocols";
import type {
  MergedConnection,
  SessionTab,
  Snippet,
  TunnelStatusInfo,
  VaultSummary,
  ViewportBounds,
} from "../../types/models";
import { SshSnippetsDrawer } from "../ssh/SshSnippetsDrawer";
import { SshTerminalView, type SshTerminalHandle } from "../ssh/SshTerminalView";
import { SshTunnelsPopover } from "../ssh/SshTunnelsPopover";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { SessionNotesDrawer } from "./SessionNotesDrawer";
import { SessionWorkbenchBody } from "./SessionWorkbenchBody";

interface SessionViewportProps {
  session: SessionTab;
  connection: MergedConnection | null;
  vault?: VaultSummary;
  snippets: Snippet[];
  personalVaultId?: string;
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
  onCreateSshSnippet?: (name: string, command: string) => Promise<void>;
}

export function SessionViewport({
  session,
  connection,
  vault,
  snippets,
  personalVaultId,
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
  onCreateSshSnippet,
}: SessionViewportProps) {
  const surfaceRef = useRef<HTMLDivElement>(null);
  const sshRef = useRef<SshTerminalHandle>(null);

  const [bounds, setBounds] = useState<ViewportBounds>({
    x: 0,
    y: 0,
    width: 0,
    height: 0,
    visible: !isObscured,
  });
  const [drawer, setDrawer] = useState<"none" | "notes" | "snippets">("none");
  const [noteTab, setNoteTab] = useState<"personal" | "shared">("personal");
  const [personalDraft, setPersonalDraft] = useState("");
  const [sharedDraft, setSharedDraft] = useState("");
  const [savingNotes, setSavingNotes] = useState(false);
  const [tunnels, setTunnels] = useState<TunnelStatusInfo[]>([]);

  const isSsh = session.protocol === "ssh";

  useEffect(() => {
    if (!connection) return;
    setPersonalDraft(connection.personal_notes_markdown ?? "");
    setSharedDraft(connection.connection.notes_markdown);
  }, [connection]);

  useEffect(() => {
    if (isSsh) return;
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
  }, [isObscured, isSsh, onBoundsChange, session.session_id]);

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

  const statusTone =
    session.status === "connected"
      ? "emerald"
      : session.status === "error"
        ? "neutral"
        : "amber";
  const statusLabel =
    session.status === "connected"
      ? isSsh
        ? "Connecté"
        : "Prête"
      : session.status === "connecting"
        ? "Connexion…"
        : session.status === "error"
          ? "Erreur"
          : "Déconnecté";

  return (
    <div className="flex-1 min-w-0 min-h-0 flex flex-col bg-[var(--bg-app)]">
      <div className="h-9 shrink-0 px-2.5 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex items-center justify-between gap-2 overflow-x-auto">
        <div className="flex items-center gap-2 min-w-0">
          <ProtocolBadge protocol={session.protocol} compact />
          <span className="text-xs font-semibold text-[var(--text-primary)] truncate">
            {session.title}
          </span>
          <span className="font-mono-code text-[11px] text-[var(--text-muted)] truncate allow-select">
            {endpoint}
          </span>
          <PillBadge tone={statusTone}>{statusLabel}</PillBadge>
        </div>

        <div className="flex items-center gap-1 shrink-0">
          {isSsh && (
            <>
              <Button
                size="xs"
                variant={drawer === "snippets" ? "secondary" : "ghost"}
                icon={<Code2 className="w-3 h-3 text-emerald-400 shrink-0" />}
                onClick={() => setDrawer((d) => (d === "snippets" ? "none" : "snippets"))}
                title="Barre de Snippets SSH"
              >
                Snippets
              </Button>
              <SshTunnelsPopover tunnels={tunnels} />
              <Button
                size="xs"
                variant="ghost"
                icon={<Search className="w-3 h-3 shrink-0" />}
                onClick={() => sshRef.current?.toggleSearch()}
                title="Rechercher dans le terminal (Ctrl+Shift+F)"
              />
              <Button
                size="xs"
                variant="ghost"
                icon={<Eraser className="w-3 h-3 shrink-0" />}
                onClick={() => sshRef.current?.clear()}
                title="Effacer le terminal"
              />
            </>
          )}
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
            variant={drawer === "notes" ? "secondary" : "ghost"}
            icon={<StickyNote className="w-3 h-3 shrink-0" />}
            onClick={() => setDrawer((d) => (d === "notes" ? "none" : "notes"))}
            title="Notes rapides"
          >
            Notes
          </Button>
          <Button
            size="xs"
            variant="ghost"
            icon={<RefreshCw className="w-3 h-3 shrink-0" />}
            onClick={() => {
              if (isSsh) {
                sshRef.current?.reconnect(null);
              } else {
                onReconnect(session.session_id);
              }
            }}
            title={isSsh ? "Reconnecter SSH" : "Réinitialiser la session"}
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
        {isSsh ? (
          <SshTerminalView
            ref={sshRef}
            sessionId={session.session_id}
            onTunnelsChange={setTunnels}
          />
        ) : (
          <SessionWorkbenchBody
            surfaceRef={surfaceRef}
            session={session}
            connection={connection}
            vault={vault}
            endpoint={endpoint}
            bounds={bounds}
          />
        )}

        {drawer === "snippets" && isSsh && (
          <SshSnippetsDrawer
            snippets={snippets}
            personalVaultId={personalVaultId}
            onRunCommand={(cmd) => {
              const trimmed = cmd.replace(/\r?\n$/, "");
              sshRef.current?.sendText(`${trimmed}\r`);
            }}
            onPasteCommand={(cmd) => sshRef.current?.sendText(cmd)}
            onCreateSnippet={onCreateSshSnippet}
            onClose={() => {
              setDrawer("none");
              sshRef.current?.focus();
            }}
          />
        )}

        {drawer === "notes" && connection && (
          <SessionNotesDrawer
            noteTab={noteTab}
            personalDraft={personalDraft}
            sharedDraft={sharedDraft}
            isReadOnlyShared={isReadOnlyShared}
            savingNotes={savingNotes}
            onChangeTab={setNoteTab}
            onChangePersonal={setPersonalDraft}
            onChangeShared={setSharedDraft}
            onSave={() => void handleSaveNotes()}
          />
        )}
      </div>
    </div>
  );
}
