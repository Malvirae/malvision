import { useEffect, useRef, useState } from "react";
import { formatHostPort } from "../../lib/protocols";
import type {
  MergedConnection,
  SessionTab,
  Snippet,
  TunnelStatusInfo,
  VaultSummary,
  ViewportBounds,
} from "../../types/models";
import { FileExplorerView, type FileExplorerHandle } from "../files/FileExplorerView";
import { SshSnippetsDrawer } from "../ssh/SshSnippetsDrawer";
import { SshTerminalView, type SshTerminalHandle } from "../ssh/SshTerminalView";
import { SessionNotesDrawer } from "./SessionNotesDrawer";
import { SessionToolbar } from "./SessionToolbar";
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
  onNotify?: (title: string, tone: "info" | "success" | "error", detail?: string) => void;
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
  onNotify,
}: SessionViewportProps) {
  const surfaceRef = useRef<HTMLDivElement>(null);
  const sshRef = useRef<SshTerminalHandle>(null);
  const filesRef = useRef<FileExplorerHandle>(null);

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
  const isFiles =
    session.protocol === "sftp" ||
    session.protocol === "ftps" ||
    session.protocol === "ftp";

  useEffect(() => {
    if (!connection) return;
    setPersonalDraft(connection.personal_notes_markdown ?? "");
    setSharedDraft(connection.connection.notes_markdown);
  }, [connection]);

  useEffect(() => {
    if (isSsh || isFiles) return;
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
  }, [isFiles, isObscured, isSsh, onBoundsChange, session.session_id]);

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
      <SessionToolbar
        session={session}
        connection={connection}
        endpoint={endpoint}
        isSsh={isSsh}
        isFiles={isFiles}
        drawer={drawer}
        tunnels={tunnels}
        clipboardClearSecs={clipboardClearSecs}
        isDetached={isDetached}
        onToggleSnippets={() => setDrawer((d) => (d === "snippets" ? "none" : "snippets"))}
        onToggleSearch={() => sshRef.current?.toggleSearch()}
        onClearTerminal={() => sshRef.current?.clear()}
        onRefreshFiles={() => filesRef.current?.refresh()}
        onToggleTransfers={() => filesRef.current?.toggleDrawer()}
        onCopyHost={onCopyHost}
        onCopyPassword={onCopyPassword}
        onSendWol={onSendWol}
        onToggleNotes={() => setDrawer((d) => (d === "notes" ? "none" : "notes"))}
        onReconnect={() => {
          if (isSsh) {
            sshRef.current?.reconnect(null);
          } else if (isFiles) {
            filesRef.current?.reconnect();
          } else {
            onReconnect(session.session_id);
          }
        }}
        onSplitHorizontal={onSplitHorizontal}
        onDetach={onDetach}
        onClose={onClose}
      />

      <div className="flex-1 min-h-0 flex">
        {isSsh ? (
          <SshTerminalView
            ref={sshRef}
            sessionId={session.session_id}
            onTunnelsChange={setTunnels}
          />
        ) : isFiles ? (
          <FileExplorerView
            ref={filesRef}
            sessionId={session.session_id}
            isObscured={isObscured}
            onNotify={onNotify}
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
