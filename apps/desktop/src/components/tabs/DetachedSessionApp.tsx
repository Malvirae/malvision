import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ArrowDownLeft, Copy, Lock, Minus, Square, X } from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import { useTheme } from "../../hooks/useTheme";
import { useToasts } from "../../hooks/useToasts";
import { api } from "../../lib/api";
import { netApi } from "../../lib/netApi";
import { DEFAULT_UI_SETTINGS } from "../../lib/defaultSettings";
import type { SessionTab, UiSettings, WorkspaceSnapshot } from "../../types/models";
import { Button } from "../ui/Button";
import { ToastContainer } from "../ui/ToastContainer";
import { AmbientBackdrop } from "../layout/AmbientBackdrop";
import { SessionViewport } from "./SessionViewport";

interface DetachedSessionAppProps {
  sessionId: string;
}

export function DetachedSessionApp({ sessionId }: DetachedSessionAppProps) {
  const { toasts, pushToast, dismissToast } = useToasts();
  const [settings, setSettings] = useState<UiSettings>({
    ...DEFAULT_UI_SETTINGS,
    theme_mode: window.__MALVISION_INITIAL_THEME__ === "light" ? "light" : "dark",
  });
  const [sessions, setSessions] = useState<SessionTab[]>([]);
  const [workspace, setWorkspace] = useState<WorkspaceSnapshot | null>(null);
  const [isAppLocked, setIsAppLocked] = useState(false);
  const [maximized, setMaximized] = useState(false);

  useTheme(settings.theme_mode);

  const loadAll = useCallback(async () => {
    try {
      const [boot, ui, ws, list] = await Promise.all([
        api.getBootstrapState(),
        api.getUiSettings(),
        api.getWorkspace(),
        api.listSessions(),
      ]);
      setIsAppLocked(boot.is_app_locked);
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
    const unlistenLocked = listen("app:locked", () => {
      setIsAppLocked(true);
    });
    const unlistenUnlocked = listen("app:unlocked", () => {
      setIsAppLocked(false);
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
      void unlistenLocked.then((fn) => fn());
      void unlistenUnlocked.then((fn) => fn());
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
    if (isAppLocked) {
      void api.rdpSetVisibleSessions(windowLabel, []).catch(() => {});
      void api.webSetVisibleSessions(windowLabel, []).catch(() => {});
      return;
    }
    const rdpIds = session?.protocol === "rdp" ? [session.session_id] : [];
    const webIds = session?.protocol === "web" ? [session.session_id] : [];
    void api.rdpSetVisibleSessions(windowLabel, rdpIds).catch(() => {});
    void api.webSetVisibleSessions(windowLabel, webIds).catch(() => {});
  }, [isAppLocked, session?.protocol, session?.session_id, windowLabel]);

  return (
    <div className="obsidian-shell h-screen w-screen flex flex-col p-2.5 gap-2.5 text-[var(--text-primary)] overflow-hidden select-none cursor-default">
      <AmbientBackdrop />
      <header
        data-tauri-drag-region
        className="relative z-10 h-10 shrink-0 flex items-center justify-between px-1 select-none"
      >
        <div className="lg-pill h-8 px-3 rounded-full flex items-center gap-2 min-w-0">
          <img
            src={malvisionLogo}
            alt="Malvision"
            className="relative z-10 w-4 h-4 rounded object-contain"
          />
          <span className="relative z-10 text-xs font-semibold truncate">
            {session ? session.title : "Session détachée"}
          </span>
          {session && (
            <span className="relative z-10 font-mono-code text-[11px] text-[var(--text-muted)] truncate">
              {session.host}
              {session.port ? `:${session.port}` : ""}
            </span>
          )}
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <Button
            size="xs"
            variant="secondary"
            icon={<ArrowDownLeft className="w-3 h-3 text-[var(--accent-hover)]" />}
            onClick={() => void api.reattachSessionToMain(sessionId)}
          >
            Réattacher
          </Button>
          <div className="lg-pill h-8 px-1 rounded-full flex items-center gap-0.5">
            <button
              type="button"
              onClick={() => void appWindow.minimize()}
              aria-label="Réduire"
              className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
            >
              <Minus className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              onClick={() => void appWindow.toggleMaximize()}
              aria-label="Agrandir"
              className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
            >
              {maximized ? <Copy className="w-3 h-3" /> : <Square className="w-3 h-3" />}
            </button>
            <button
              type="button"
              onClick={() => void appWindow.close()}
              aria-label="Fermer"
              className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-rose-500 cursor-pointer"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      </header>

      <div className="lg-island relative z-10 flex-1 min-w-0 min-h-0 flex rounded-[22px] overflow-hidden">
        {isAppLocked ? (
          <div className="flex-1 flex flex-col items-center justify-center gap-3 p-6 text-center">
            <div className="h-12 w-12 rounded-2xl bg-indigo-500/18 border border-indigo-400/40 flex items-center justify-center">
              <Lock className="w-5 h-5 text-indigo-300" />
            </div>
            <div className="text-sm font-semibold text-[var(--text-primary)]">
              Malvision est verrouillé
            </div>
            <p className="text-xs text-[var(--text-secondary)] max-w-xs">
              Déverrouillez l&apos;application depuis la fenêtre principale pour reprendre cette session.
            </p>
          </div>
        ) : session ? (
        <SessionViewport
          session={session}
          connection={connection}
          vault={vault}
          vaults={workspace?.vaults ?? []}
          snippets={workspace?.snippets ?? []}
          personalVaultId={workspace?.vaults.find((v) => v.is_personal)?.id}
          clipboardClearSecs={settings.clipboard_clear_secs}
          isObscured={isAppLocked}
          isDetached
          onNotify={pushToast}
          onCreateSshSnippet={async (vaultId, name, command) => {
            const ws = await api.createSnippet({
              vault_id: vaultId,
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
            void netApi
              .wolWakeAndWait(item.connection.id)
              .then(() =>
                pushToast(
                  "Wake-on-LAN",
                  "info",
                  `Paquet Wake-on-LAN envoyé à ${item.connection.name} — attente du réveil en cours…`,
                ),
              )
              .catch((e) => pushToast("Échec Wake-on-LAN", "error", String(e)));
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
              is_favorite: item.is_favorite,
              is_pinned: false,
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
      </div>

      <ToastContainer toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
