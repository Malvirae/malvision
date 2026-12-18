import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ArrowDownLeft, Copy, Minus, Square, X } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { useTheme } from "../../hooks/useTheme";
import { useToasts } from "../../hooks/useToasts";
import { api } from "../../lib/api";
import type { SessionTab, UiSettings, WorkspaceSnapshot } from "../../types/models";
import { Button } from "../ui/Button";
import { ToastContainer } from "../ui/ToastContainer";
import { SessionViewport } from "./SessionViewport";

interface DetachedSessionAppProps {
  sessionId: string;
}

export function DetachedSessionApp({ sessionId }: DetachedSessionAppProps) {
  const { toasts, pushToast, dismissToast } = useToasts();
  const [settings, setSettings] = useState<UiSettings>({
    theme_mode: window.__MALVISION_INITIAL_THEME__ ?? "dark",
    density: "comfortable",
    sidebar_width: 296,
    close_to_tray: false,
    lock_on_tray_minimize: false,
    start_minimized: false,
    clipboard_clear_secs: 20,
    confirm_exit_active_sessions: true,
    anydesk_path: null,
    rustdesk_path: null,
    allow_rustdesk_cli_password: false,
    rdp_default_keyboard_hook: "fullscreen_only",
  });
  const [sessions, setSessions] = useState<SessionTab[]>([]);
  const [workspace, setWorkspace] = useState<WorkspaceSnapshot | null>(null);
  const [maximized, setMaximized] = useState(false);

  useTheme(settings.theme_mode, settings.density);

  const loadAll = useCallback(async () => {
    try {
      const [ui, ws, list] = await Promise.all([
        api.getUiSettings(),
        api.getWorkspace(),
        api.listSessions(),
      ]);
      setSettings(ui);
      setWorkspace(ws);
      setSessions(list);
    } catch (err) {
      pushToast("Erreur chargement fenêtre", "error", String(err));
    }
  }, [pushToast]);

  useEffect(() => {
    void loadAll();
    const unlistenSessions = listen<SessionTab[]>("sessions:changed", (ev) => {
      setSessions(ev.payload);
    });
    const unlistenSettings = listen<UiSettings>("settings:changed", (ev) => {
      setSettings(ev.payload);
    });
    const unlistenWs = listen("workspace:changed", () => {
      void api.getWorkspace().then(setWorkspace).catch(() => {});
    });

    const win = getCurrentWindow();
    void win.isMaximized().then(setMaximized).catch(() => {});
    const unlistenResize = win.onResized(() => {
      void win.isMaximized().then(setMaximized).catch(() => {});
    });

    return () => {
      void unlistenSessions.then((fn) => fn());
      void unlistenSettings.then((fn) => fn());
      void unlistenWs.then((fn) => fn());
      void unlistenResize.then((fn) => fn());
    };
  }, [loadAll]);

  const session = sessions.find((s) => s.session_id === sessionId) ?? null;
  const connection =
    workspace?.connections.find((c) => c.connection.id === session?.connection_id) ?? null;
  const vault = workspace?.vaults.find((v) => v.id === session?.vault_id);
  const appWindow = getCurrentWindow();
  const windowLabel = appWindow.label;

  useEffect(() => {
    const rdpIds = session?.protocol === "rdp" ? [session.session_id] : [];
    const webIds = session?.protocol === "web" ? [session.session_id] : [];
    void api.rdpSetVisibleSessions(windowLabel, rdpIds).catch(() => {});
    void api.webSetVisibleSessions(windowLabel, webIds).catch(() => {});
  }, [session?.protocol, session?.session_id, windowLabel]);

  return (
    <div className="h-screen w-screen flex flex-col bg-[var(--bg-app)] text-[var(--text-primary)] overflow-hidden">
      <header
        data-tauri-drag-region
        className="h-9 shrink-0 flex items-center justify-between px-3 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] select-none"
      >
        <div className="flex items-center gap-2 min-w-0 pointer-events-none">
          <img src={malvisionLogo} alt="Malvision" className="w-4 h-4 rounded object-contain" />
          <span className="text-xs font-semibold truncate">
            {session ? session.title : "Session détachée"}
          </span>
          {session && (
            <span className="font-mono-code text-[11px] text-[var(--text-muted)] truncate">
              {session.host}
              {session.port ? `:${session.port}` : ""}
            </span>
          )}
        </div>

        <div className="flex items-center gap-1.5 shrink-0">
          <Button
            size="xs"
            variant="secondary"
            icon={<ArrowDownLeft className="w-3 h-3 text-[var(--accent-hover)]" />}
            onClick={() => void api.reattachSessionToMain(sessionId)}
          >
            Réattacher
          </Button>
          <div className="w-px h-4 bg-[var(--border-subtle)] mx-0.5" />
          <button
            type="button"
            onClick={() => void appWindow.minimize()}
            aria-label="Réduire"
            className="motion-fast h-6 w-7 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <Minus className="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            onClick={() => void appWindow.toggleMaximize()}
            aria-label="Agrandir"
            className="motion-fast h-6 w-7 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            {maximized ? <Copy className="w-3 h-3" /> : <Square className="w-3 h-3" />}
          </button>
          <button
            type="button"
            onClick={() => void appWindow.close()}
            aria-label="Fermer"
            className="motion-fast h-6 w-7 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-rose-500 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      </header>

      {session ? (
        <SessionViewport
          session={session}
          connection={connection}
          vault={vault}
          snippets={workspace?.snippets ?? []}
          personalVaultId={workspace?.vaults.find((v) => v.is_personal)?.id}
          clipboardClearSecs={settings.clipboard_clear_secs}
          isObscured={false}
          isDetached
          onNotify={pushToast}
          onCreateSshSnippet={async (name, command) => {
            const pv = workspace?.vaults.find((v) => v.is_personal)?.id;
            if (!pv) return;
            const ws = await api.createSnippet({
              vault_id: pv,
              name,
              description: "",
              command,
              protocol_filter: "ssh",
              tags: [],
            });
            setWorkspace(ws);
            pushToast("Snippet SSH créé", "success", name);
          }}
          onCopyHost={(host) => {
            void navigator.clipboard.writeText(host);
            pushToast("Hôte copié", "success", host);
          }}
          onCopyPassword={(connId) =>
            void api
              .copySecretToClipboard({ kind: "connection_secret", connection_id: connId })
              .then((r) =>
                pushToast("Secret copié", "success", `Effacement dans ${r.clear_after_secs} s.`),
              )
              .catch((e) => pushToast("Aucun secret", "warning", String(e)))
          }
          onSendWol={(item) => {
            if (!item.connection.wol) return;
            void api
              .sendWakeOnLan(item.connection.wol)
              .then((r) => pushToast("Wake-on-LAN envoyé", "success", r.targets.join(", ")))
              .catch((e) => pushToast("Échec WoL", "error", String(e)));
          }}
          onReconnect={(id) =>
            void api.reconnectSession(id).catch((e) => pushToast("Erreur", "error", String(e)))
          }
          onClose={() => void appWindow.close()}
          onSavePersonalNotes={async (item, notes) => {
            const personalId =
              workspace?.vaults.find((v) => v.is_personal)?.id ?? item.source_vault_id;
            void personalId;
            const ws = await api.upsertPersonalOverride({
              target_kind: "connection",
              target_id: item.connection.id,
              is_favorite: item.is_favorite || item.is_pinned,
              is_pinned: item.is_favorite || item.is_pinned,
              override_credential_id: item.override_credential_id,
              personal_notes_markdown: notes,
              custom_color: item.custom_color,
            });
            setWorkspace(ws);
            pushToast("Notes personnelles enregistrées", "success");
          }}
          onSaveSharedNotes={async (item, notes) => {
            const ws = await api.updateConnection({
              id: item.connection.id,
              folder_id: item.connection.folder_id,
              credential_id: item.connection.credential_id,
              name: item.connection.name,
              protocol: item.connection.protocol,
              host: item.connection.host,
              port: item.connection.port,
              username: item.connection.username,
              protocol_config: item.connection.protocol_config,
              wol: item.connection.wol,
              tags: item.connection.tags,
              icon: item.connection.icon,
              color: item.connection.color,
              notes_markdown: notes,
              is_priority: item.connection.is_priority,
              secret_patch: { mode: "keep" },
            });
            setWorkspace(ws);
            pushToast("Notes partagées enregistrées", "success");
          }}
        />
      ) : (
        <div className="flex-1 flex items-center justify-center text-xs text-[var(--text-muted)]">
          Session introuvable ou fermée.
        </div>
      )}

      <ToastContainer toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
