import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from "react";
import { api } from "../../lib/api";
import type { FileEntry } from "../../types/models";
import { SshHostKeyOverlay } from "../ssh/SshHostKeyOverlay";
import { FileAuthOverlay } from "./FileAuthOverlay";
import { FilePane } from "./FilePane";
import { FileTransferDrawer } from "./FileTransferDrawer";
import { joinRemotePath } from "./fileUtils";
import { RemoteTextEditorModal } from "./RemoteTextEditorModal";
import { useFileExplorerSession } from "./useFileExplorerSession";

export interface FileExplorerHandle {
  refresh: () => void;
  toggleDrawer: () => void;
  reconnect: () => void;
}

interface FileExplorerViewProps {
  sessionId: string;
  isObscured: boolean;
  onCloseSession?: () => void;
  onNotify?: (title: string, tone: "info" | "success" | "error", detail?: string) => void;
}

export const FileExplorerView = forwardRef<FileExplorerHandle, FileExplorerViewProps>(
  function FileExplorerView({ sessionId, isObscured, onCloseSession, onNotify }, ref) {
    const containerRef = useRef<HTMLDivElement>(null);
    const remotePaneRef = useRef<HTMLDivElement>(null);
    const [splitRatio, setSplitRatio] = useState(0.45);
    const [draggingSplit, setDraggingSplit] = useState(false);
    const [editorState, setEditorState] = useState<{
      open: boolean;
      remotePath: string;
      content: string;
    }>({ open: false, remotePath: "", content: "" });

    const s = useFileExplorerSession(sessionId, isObscured, remotePaneRef, onNotify);

    useImperativeHandle(
      ref,
      () => ({
        refresh: () => {
          void s.loadLocalDir(s.localPathRef.current);
          void s.loadRemoteDir(s.remotePathRef.current);
        },
        toggleDrawer: () => s.setDrawerOpen((o) => !o),
        reconnect: () => {
          void s.startConnection(
            s.needsPassphrase && s.secretInput ? s.secretInput : null,
            s.needsPassword && s.secretInput ? s.secretInput : null,
          );
        },
      }),
      [s],
    );

    useEffect(() => {
      if (!draggingSplit) return;
      const onMove = (e: globalThis.MouseEvent) => {
        const el = containerRef.current;
        if (!el) return;
        const rect = el.getBoundingClientRect();
        if (rect.width <= 0) return;
        const next = Math.max(0.22, Math.min(0.78, (e.clientX - rect.left) / rect.width));
        setSplitRatio(next);
      };
      const onUp = () => setDraggingSplit(false);
      window.addEventListener("mousemove", onMove);
      window.addEventListener("mouseup", onUp);
      return () => {
        window.removeEventListener("mousemove", onMove);
        window.removeEventListener("mouseup", onUp);
      };
    }, [draggingSplit]);

    const uploadLocalPaths = async (paths: string[]) => {
      if (paths.length === 0) return;
      try {
        await api.filesUpload(sessionId, paths, s.remotePathRef.current);
        await s.loadRemoteDir(s.remotePathRef.current);
      } catch (err) {
        s.notify("Erreur envoi", "error", String(err));
      }
    };

    const downloadRemoteEntries = async (entries: FileEntry[]) => {
      if (entries.length === 0 || !s.localPathRef.current) return;
      try {
        await api.filesDownload(
          sessionId,
          entries.map((e) => ({ path: e.path, is_dir: e.is_dir })),
          s.localPathRef.current,
        );
        await s.loadLocalDir(s.localPathRef.current);
      } catch (err) {
        s.notify("Erreur téléchargement", "error", String(err));
      }
    };

    const handleCopyPath = (entry: FileEntry) => {
      void navigator.clipboard.writeText(entry.path);
      s.notify("Chemin copié", "info", entry.path);
    };

    const showAuthOverlay = s.status !== "connected" && !s.hostKeyPrompt;

    return (
      <div className="relative flex-1 min-w-0 min-h-0 flex flex-col bg-[var(--bg-app)]">
        <div ref={containerRef} className="flex-1 min-w-0 min-h-0 flex">
          <div style={{ width: `${splitRatio * 100}%` }} className="min-w-0 min-h-0 flex">
            <FilePane
              side="local"
              title="Local"
              currentPath={s.localPath}
              entries={s.localEntries}
              loading={s.localLoading}
              drives={s.drives}
              onNavigate={(p) => void s.loadLocalDir(p)}
              onRefresh={() => void s.loadLocalDir(s.localPathRef.current)}
              onCreateFolder={async (name) => {
                try {
                  await api.filesLocalMkdir(s.localPathRef.current, name);
                  await s.loadLocalDir(s.localPathRef.current);
                } catch (err) {
                  s.notify("Impossible de créer le dossier", "error", String(err));
                }
              }}
              onRename={async (entry, newName) => {
                try {
                  await api.filesLocalRename(entry.path, newName);
                  await s.loadLocalDir(s.localPathRef.current);
                } catch (err) {
                  s.notify("Échec du renommage", "error", String(err));
                }
              }}
              onDelete={async (items) => {
                try {
                  await api.filesLocalDelete(items.map((i) => i.path));
                  await s.loadLocalDir(s.localPathRef.current);
                } catch (err) {
                  s.notify("Échec de la suppression", "error", String(err));
                }
              }}
              onTransfer={(items) => void uploadLocalPaths(items.map((i) => i.path))}
              onCopyPath={handleCopyPath}
              onDropFromOtherPane={(raw) => {
                try {
                  const parsed = JSON.parse(raw) as { side: string; entries: FileEntry[] };
                  if (parsed.side === "remote") void downloadRemoteEntries(parsed.entries);
                } catch {
                  // Ignore malformed payload.
                }
              }}
            />
          </div>

          <div
            onMouseDown={() => setDraggingSplit(true)}
            onDoubleClick={() => setSplitRatio(0.5)}
            className="w-1 shrink-0 bg-[var(--border-subtle)] hover:bg-[var(--accent)] cursor-col-resize transition-colors"
            title="Glisser pour ajuster · Double-clic pour 50/50"
          />

          <div className="flex-1 min-w-0 min-h-0 flex">
            <FilePane
              ref={remotePaneRef}
              side="remote"
              title="Distant"
              currentPath={s.remotePath}
              entries={s.remoteEntries}
              loading={s.remoteLoading}
              disabled={s.status !== "connected"}
              externalDropHighlight={s.osDropOverRemote}
              onNavigate={(p) => void s.loadRemoteDir(p)}
              onRefresh={() => void s.loadRemoteDir(s.remotePathRef.current)}
              onCreateFolder={async (name) => {
                try {
                  await api.filesRemoteMkdir(
                    sessionId,
                    joinRemotePath(s.remotePathRef.current, name),
                  );
                  await s.loadRemoteDir(s.remotePathRef.current);
                } catch (err) {
                  s.notify("Impossible de créer le dossier distant", "error", String(err));
                }
              }}
              onRename={async (entry, newName) => {
                try {
                  await api.filesRemoteRename(
                    sessionId,
                    entry.path,
                    joinRemotePath(s.remotePathRef.current, newName),
                  );
                  await s.loadRemoteDir(s.remotePathRef.current);
                } catch (err) {
                  s.notify("Échec du renommage distant", "error", String(err));
                }
              }}
              onDelete={async (items) => {
                try {
                  for (const item of items) {
                    await api.filesRemoteDelete(sessionId, item.path, item.is_dir);
                  }
                  await s.loadRemoteDir(s.remotePathRef.current);
                } catch (err) {
                  s.notify("Échec de la suppression distante", "error", String(err));
                }
              }}
              onTransfer={(items) => void downloadRemoteEntries(items)}
              onEditInline={async (entry) => {
                try {
                  const text = await api.filesReadRemoteText(sessionId, entry.path);
                  setEditorState({ open: true, remotePath: entry.path, content: text });
                } catch (err) {
                  s.notify("Impossible d'ouvrir l'éditeur", "error", String(err));
                }
              }}
              onEditExternal={async (entry) => {
                try {
                  await api.filesOpenExternalEditor(sessionId, entry.path);
                  s.notify(
                    "Fichier ouvert dans l'application Windows",
                    "info",
                    "Enregistrez dans l'éditeur externe pour ré-uploader automatiquement.",
                  );
                } catch (err) {
                  s.notify("Édition externe impossible", "error", String(err));
                }
              }}
              onCopyPath={handleCopyPath}
              onDropFromOtherPane={(raw) => {
                try {
                  const parsed = JSON.parse(raw) as { side: string; entries: FileEntry[] };
                  if (parsed.side === "local") {
                    void uploadLocalPaths(parsed.entries.map((e) => e.path));
                  }
                } catch {
                  // Ignore malformed payload.
                }
              }}
            />
          </div>
        </div>

        <FileTransferDrawer
          open={s.drawerOpen}
          transfers={s.transfers}
          logs={s.logs}
          onToggleOpen={() => s.setDrawerOpen((o) => !o)}
          onCancelTransfer={(id) => void api.filesCancelTransfer(sessionId, id)}
          onClearFinished={() =>
            s.setTransfers((prev) =>
              prev.filter((t) => t.status === "queued" || t.status === "running"),
            )
          }
        />

        {s.hostKeyPrompt && (
          <SshHostKeyOverlay
            prompt={s.hostKeyPrompt}
            onDecision={(accept, remember) => {
              s.setHostKeyPrompt(null);
              void api.filesRespondHostKey(sessionId, accept, remember);
            }}
          />
        )}

        {showAuthOverlay && (
          <FileAuthOverlay
            status={s.status}
            statusDetail={s.statusDetail}
            needsPassphrase={s.needsPassphrase}
            needsPassword={s.needsPassword}
            secretInput={s.secretInput}
            onSecretChange={s.setSecretInput}
            onReconnect={() =>
              void s.startConnection(
                s.needsPassphrase ? s.secretInput || null : null,
                !s.needsPassphrase ? s.secretInput || null : null,
              )
            }
            onCloseSession={onCloseSession}
          />
        )}

        <RemoteTextEditorModal
          open={editorState.open}
          remotePath={editorState.remotePath}
          initialContent={editorState.content}
          onClose={() => setEditorState((st) => ({ ...st, open: false }))}
          onSave={async (rPath, content) => {
            await api.filesWriteRemoteText(sessionId, rPath, content);
            s.notify("Fichier distant enregistré", "success", rPath);
            await s.loadRemoteDir(s.remotePathRef.current);
          }}
        />
      </div>
    );
  },
);
