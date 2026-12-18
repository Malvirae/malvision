import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { api } from "../../lib/api";
import type {
  ExternalEditUploadedEvent,
  FileEntry,
  FileLogEntry,
  FileStatusEvent,
  HostKeyPromptInfo,
  SessionStatus,
  TransferProgressEvent,
} from "../../types/models";

export function useFileExplorerSession(
  sessionId: string,
  isObscured: boolean,
  remotePaneRef: RefObject<HTMLDivElement | null>,
  onNotify?: (title: string, tone: "info" | "success" | "error", detail?: string) => void,
) {
  const remotePathRef = useRef("/");
  const localPathRef = useRef("");
  const onNotifyRef = useRef(onNotify);
  onNotifyRef.current = onNotify;
  const autoConnectAttemptedForRef = useRef<string | null>(null);
  const inFlightConnectRef = useRef(false);

  const [status, setStatus] = useState<SessionStatus>("connecting");
  const [statusDetail, setStatusDetail] = useState<string | null>("Connexion en cours…");
  const [needsPassphrase, setNeedsPassphrase] = useState(false);
  const [needsPassword, setNeedsPassword] = useState(false);
  const [secretInput, setSecretInput] = useState("");
  const [hostKeyPrompt, setHostKeyPrompt] = useState<HostKeyPromptInfo | null>(null);

  const [drives, setDrives] = useState<string[]>([]);
  const [localPath, setLocalPath] = useState("");
  const [localEntries, setLocalEntries] = useState<FileEntry[]>([]);
  const [localLoading, setLocalLoading] = useState(false);

  const [remotePath, setRemotePath] = useState("/");
  const [remoteEntries, setRemoteEntries] = useState<FileEntry[]>([]);
  const [remoteLoading, setRemoteLoading] = useState(false);

  const [drawerOpen, setDrawerOpen] = useState(false);
  const [transfers, setTransfers] = useState<TransferProgressEvent[]>([]);
  const [logs, setLogs] = useState<FileLogEntry[]>([]);
  const [osDropOverRemote, setOsDropOverRemote] = useState(false);

  const notify = useCallback(
    (title: string, tone: "info" | "success" | "error", detail?: string) => {
      onNotifyRef.current?.(title, tone, detail);
    },
    [],
  );

  const loadLocalDir = useCallback(async (path: string) => {
    if (!path) return;
    setLocalLoading(true);
    try {
      const items = await api.filesListLocal(path);
      localPathRef.current = path;
      setLocalPath(path);
      setLocalEntries(items);
    } catch (err) {
      notify("Erreur dossier local", "error", String(err));
    } finally {
      setLocalLoading(false);
    }
  }, [notify]);

  const loadRemoteDir = useCallback(
    async (path: string) => {
      setRemoteLoading(true);
      try {
        const items = await api.filesListRemote(sessionId, path);
        remotePathRef.current = path;
        setRemotePath(path);
        setRemoteEntries(items);
      } catch (err) {
        notify("Erreur dossier distant", "error", String(err));
      } finally {
        setRemoteLoading(false);
      }
    },
    [notify, sessionId],
  );

  const startConnection = useCallback(
    async (passphrase: string | null, password: string | null) => {
      if (inFlightConnectRef.current) return;
      inFlightConnectRef.current = true;
      setStatus("connecting");
      setStatusDetail("Connexion au serveur…");
      setHostKeyPrompt(null);
      try {
        const res = await api.filesConnect(sessionId, passphrase, password);
        setStatus("connected");
        setStatusDetail(null);
        setNeedsPassphrase(false);
        setNeedsPassword(false);
        setSecretInput("");
        const driveList = await api.filesListLocalDrives().catch(() => []);
        setDrives(driveList);
        await Promise.all([
          loadLocalDir(localPathRef.current || res.initial_local_path),
          loadRemoteDir(res.initial_remote_path),
        ]);
      } catch (err) {
        setStatus("error");
        setStatusDetail(String(err));
      } finally {
        inFlightConnectRef.current = false;
      }
    },
    [loadLocalDir, loadRemoteDir, sessionId],
  );

  useEffect(() => {
    let mounted = true;
    const uProgress = listen<TransferProgressEvent>(`files:progress:${sessionId}`, (ev) => {
      if (!mounted) return;
      const p = ev.payload;
      setDrawerOpen((prev) => prev || p.status === "queued" || p.status === "running");
      setTransfers((prev) => {
        const idx = prev.findIndex((item) => item.transfer_id === p.transfer_id);
        if (idx >= 0) {
          const copy = [...prev];
          copy[idx] = p;
          return copy;
        }
        return [p, ...prev].slice(0, 100);
      });
    });

    const uLog = listen<FileLogEntry>(`files:log:${sessionId}`, (ev) => {
      if (mounted) setLogs((prev) => [...prev.slice(-400), ev.payload]);
    });

    const uHostKey = listen<HostKeyPromptInfo>(`files:hostkey:${sessionId}`, (ev) => {
      if (mounted) setHostKeyPrompt(ev.payload);
    });

    const uStatus = listen<FileStatusEvent>(`files:status:${sessionId}`, (ev) => {
      if (!mounted) return;
      setStatus(ev.payload.status);
      setStatusDetail(ev.payload.detail);
      setNeedsPassphrase(ev.payload.needs_passphrase);
      setNeedsPassword(ev.payload.needs_password);
    });

    const uExtEdit = listen<ExternalEditUploadedEvent>(
      `files:external-edit-uploaded:${sessionId}`,
      (ev) => {
        if (!mounted) return;
        notify("Modification externe synchronisée", "success", ev.payload.file_name);
        void loadRemoteDir(remotePathRef.current);
      },
    );

    void (async () => {
      const snap = await api.filesGetSnapshot(sessionId).catch(() => null);
      if (!mounted) return;
      if (snap) {
        setLogs(snap.logs);
        setHostKeyPrompt(snap.pending_host_key);
      }
      if (snap?.connected) {
        setStatus("connected");
        setStatusDetail(null);
        const driveList = await api.filesListLocalDrives().catch(() => []);
        if (!mounted) return;
        setDrives(driveList);
        await Promise.all([
          loadLocalDir(snap.initial_local_path),
          loadRemoteDir(snap.initial_remote_path),
        ]);
      } else if (snap && (snap.status === "error" || snap.status === "disconnected")) {
        setStatus(snap.status);
        setStatusDetail(snap.last_error);
        setNeedsPassphrase(snap.needs_passphrase);
        setNeedsPassword(snap.needs_password);
      } else if (autoConnectAttemptedForRef.current !== sessionId) {
        autoConnectAttemptedForRef.current = sessionId;
        await startConnection(null, null);
      }
    })();

    return () => {
      mounted = false;
      void uProgress.then((fn) => fn());
      void uLog.then((fn) => fn());
      void uHostKey.then((fn) => fn());
      void uStatus.then((fn) => fn());
      void uExtEdit.then((fn) => fn());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sessionId]);

  useEffect(() => {
    if (isObscured) return;
    const isOverRemote = (pos: { x: number; y: number }) => {
      const el = remotePaneRef.current;
      if (!el) return false;
      const rect = el.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return false;
      const scale = window.devicePixelRatio || 1;
      const lx = pos.x / scale;
      const ly = pos.y / scale;
      return lx >= rect.left && lx <= rect.right && ly >= rect.top && ly <= rect.bottom;
    };

    const unlistenDrop = getCurrentWebview().onDragDropEvent((ev) => {
      if (ev.payload.type === "over" || ev.payload.type === "enter") {
        setOsDropOverRemote(isOverRemote(ev.payload.position));
      } else if (ev.payload.type === "leave") {
        setOsDropOverRemote(false);
      } else if (ev.payload.type === "drop") {
        const hit = isOverRemote(ev.payload.position);
        setOsDropOverRemote(false);
        if (hit && ev.payload.paths.length > 0) {
          void api
            .filesUpload(sessionId, ev.payload.paths, remotePathRef.current)
            .then(() => loadRemoteDir(remotePathRef.current))
            .catch((err) => notify("Échec envoi Windows", "error", String(err)));
        }
      }
    });

    return () => {
      void unlistenDrop.then((fn) => fn());
    };
  }, [isObscured, loadRemoteDir, notify, remotePaneRef, sessionId]);

  return {
    localPathRef,
    remotePathRef,
    status,
    statusDetail,
    needsPassphrase,
    needsPassword,
    secretInput,
    setSecretInput,
    hostKeyPrompt,
    setHostKeyPrompt,
    drives,
    localPath,
    localEntries,
    localLoading,
    remotePath,
    remoteEntries,
    remoteLoading,
    drawerOpen,
    setDrawerOpen,
    transfers,
    setTransfers,
    logs,
    osDropOverRemote,
    notify,
    loadLocalDir,
    loadRemoteDir,
    startConnection,
  };
}
