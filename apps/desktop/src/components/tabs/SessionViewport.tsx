import { useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { formatHostPort } from "../../lib/protocols";
import type {
  MergedConnection,
  SessionTab,
  Snippet,
  TunnelStatusInfo,
  VaultSummary,
} from "../../types/models";
import { ExternalSessionView } from "../external/ExternalSessionView";
import { FileExplorerView, type FileExplorerHandle } from "../files/FileExplorerView";
import { RdpSessionView, type RdpSessionHandle } from "../rdp/RdpSessionView";
import { SshSnippetsDrawer } from "../ssh/SshSnippetsDrawer";
import { SshTerminalView, type SshTerminalHandle } from "../ssh/SshTerminalView";
import { WebSessionView } from "../web/WebSessionView";
import { SessionNotesDrawer } from "./SessionNotesDrawer";
import { SessionToolbar } from "./SessionToolbar";

interface SessionViewportProps {
  session: SessionTab;
  connection: MergedConnection | null;
  vault?: VaultSummary;
  vaults: VaultSummary[];
  snippets: Snippet[];
  personalVaultId?: string;
  clipboardClearSecs: number;
  isObscured: boolean;
  isDetached?: boolean;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onReconnect: (sessionId: string) => void;
  onSplitHorizontal?: (sessionId: string) => void;
  onDetach?: (sessionId: string) => void;
  onClose: (sessionId: string) => void;
  onSavePersonalNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onSaveSharedNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onCreateSshSnippet?: (vaultId: string, name: string, command: string) => Promise<void>;
  onOpenSettings?: () => void;
  onNotify?: (title: string, tone: "info" | "success" | "error", detail?: string) => void;
}

export function SessionViewport({
  session,
  connection,
  vault,
  vaults,
  snippets,
  personalVaultId,
  clipboardClearSecs,
  isObscured,
  isDetached = false,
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
  onOpenSettings,
  onNotify,
}: SessionViewportProps) {
  const sshRef = useRef<SshTerminalHandle>(null);
  const filesRef = useRef<FileExplorerHandle>(null);
  const rdpRef = useRef<RdpSessionHandle>(null);

  const [drawer, setDrawer] = useState<"none" | "notes" | "snippets">("none");
  const [noteTab, setNoteTab] = useState<"personal" | "shared">("personal");
  const [personalDraft, setPersonalDraft] = useState("");
  const [sharedDraft, setSharedDraft] = useState("");
  const [savingNotes, setSavingNotes] = useState(false);
  const [tunnels, setTunnels] = useState<TunnelStatusInfo[]>([]);

  const windowLabel = useMemo(() => {
    try {
      return getCurrentWindow().label;
    } catch {
      return "main";
    }
  }, []);

  const isSsh = session.protocol === "ssh";
  const isFiles =
    session.protocol === "sftp" ||
    session.protocol === "ftps" ||
    session.protocol === "ftp";
  const isRdp = session.protocol === "rdp";
  const isWeb = session.protocol === "web";
  const isExternal = session.protocol === "anydesk" || session.protocol === "rustdesk";

  useEffect(() => {
    if (!connection) return;
    setPersonalDraft(connection.personal_notes_markdown ?? "");
    setSharedDraft(connection.connection.notes_markdown);
  }, [connection]);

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

  const webConfig =
    connection?.connection.protocol_config.type === "web"
      ? connection.connection.protocol_config
      : null;
  const rdpConfig =
    connection?.connection.protocol_config.type === "rdp"
      ? connection.connection.protocol_config
      : null;

  return (
    <div className="flex-1 min-w-0 min-h-0 flex flex-col bg-transparent">
      <SessionToolbar
        session={session}
        connection={connection}
        endpoint={endpoint}
        isSsh={isSsh}
        isFiles={isFiles}
        isRdp={isRdp}
        drawer={drawer}
        tunnels={tunnels}
        clipboardClearSecs={clipboardClearSecs}
        isDetached={isDetached}
        onToggleSnippets={() => setDrawer((d) => (d === "snippets" ? "none" : "snippets"))}
        onToggleSearch={() => sshRef.current?.toggleSearch()}
        onClearTerminal={() => sshRef.current?.clear()}
        onRefreshFiles={() => filesRef.current?.refresh()}
        onToggleTransfers={() => filesRef.current?.toggleDrawer()}
        onRdpAction={(action) => rdpRef.current?.sendAction(action)}
        onCopyHost={onCopyHost}
        onCopyPassword={onCopyPassword}
        onSendWol={onSendWol}
        onToggleNotes={() => setDrawer((d) => (d === "notes" ? "none" : "notes"))}
        onReconnect={() => {
          if (isSsh) {
            sshRef.current?.reconnect(null);
          } else if (isFiles) {
            filesRef.current?.reconnect();
          } else if (isRdp) {
            rdpRef.current?.reconnect();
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
            isObscured={isObscured}
            onTunnelsChange={setTunnels}
            onCloseSession={() => onClose(session.session_id)}
          />
        ) : isFiles ? (
          <FileExplorerView
            ref={filesRef}
            sessionId={session.session_id}
            isObscured={isObscured}
            onCloseSession={() => onClose(session.session_id)}
            onNotify={onNotify}
          />
        ) : isRdp ? (
          <div className="flex-1 min-w-0 min-h-0 flex p-2">
            <RdpSessionView
              ref={rdpRef}
              sessionId={session.session_id}
              windowLabel={windowLabel}
              defaultMultiMonitor={Boolean(rdpConfig?.multi_monitor)}
              isObscured={isObscured}
              onCloseSession={() => onClose(session.session_id)}
              onNotify={onNotify}
            />
          </div>
        ) : isWeb ? (
          <div className="flex-1 min-w-0 min-h-0 flex p-2">
            <WebSessionView
              sessionId={session.session_id}
              windowLabel={windowLabel}
              initialUrl={webConfig?.url || `https://${session.host}`}
              isolatedSession={webConfig?.isolated_session ?? true}
              ignoreCertErrors={webConfig?.ignore_cert_errors ?? false}
              isObscured={isObscured}
              onNotify={onNotify}
            />
          </div>
        ) : isExternal ? (
          <ExternalSessionView
            session={session}
            connection={connection}
            clipboardClearSecs={clipboardClearSecs}
            onCopyPassword={onCopyPassword}
            onOpenSettings={onOpenSettings}
            onNotify={onNotify}
          />
        ) : null}

        {drawer === "snippets" && isSsh && (
          <SshSnippetsDrawer
            snippets={snippets}
            vaults={vaults}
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
