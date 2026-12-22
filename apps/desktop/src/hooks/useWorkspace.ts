import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../lib/api";
import type { BootstrapState, UiSettings, WorkspaceSnapshot } from "../types/models";
import type { ToastTone } from "./useToasts";

const EMPTY_WORKSPACE: WorkspaceSnapshot = {
  vaults: [],
  folders: [],
  connections: [],
  credentials: [],
  tags: [],
  snippets: [],
  recent_connections: [],
};

export function useWorkspace(
  pushToast: (title: string, tone?: ToastTone, detail?: string) => void,
) {
  const [bootstrap, setBootstrap] = useState<BootstrapState | null>(null);
  const [workspace, setWorkspace] = useState<WorkspaceSnapshot>(EMPTY_WORKSPACE);
  const [isAppLocked, setIsAppLocked] = useState(false);
  const [loading, setLoading] = useState(true);
  const [lastSyncAt, setLastSyncAt] = useState<Date>(new Date());

  const reloadAll = useCallback(async () => {
    const [boot, ws] = await Promise.all([
      api.getBootstrapState(),
      api.getWorkspace(),
    ]);
    setBootstrap(boot);
    setWorkspace(ws);
    setIsAppLocked(boot.is_app_locked);
    setLastSyncAt(new Date());
  }, []);

  useEffect(() => {
    let active = true;
    reloadAll()
      .catch((err) => {
        if (active) pushToast("Erreur d'initialisation", "error", String(err));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [reloadAll, pushToast]);

  useEffect(() => {
    const unlistenExternal = listen<string[]>("vaults:external-change", async () => {
      try {
        const ws = await api.getWorkspace();
        setWorkspace(ws);
        setLastSyncAt(new Date());
        pushToast("Coffre partagé synchronisé", "info", "Modifications distantes chargées.");
      } catch (err) {
        pushToast("Erreur synchronisation", "error", String(err));
      }
    });

    const unlistenAppLocked = listen<string>("app:locked", async (ev) => {
      setIsAppLocked(true);
      void api.rdpSetVisibleSessions("main", []).catch(() => {});
      void api.webSetVisibleSessions("main", []).catch(() => {});
      try {
        await reloadAll();
        const reason = ev.payload;
        if (reason === "windows_lock") {
          pushToast(
            "Malvision verrouillé (Win+L)",
            "warning",
            "Session Windows verrouillée — presse-papiers purgé.",
          );
        } else if (reason === "system_suspend") {
          pushToast(
            "Malvision verrouillé (mise en veille)",
            "warning",
            "Système mis en veille — presse-papiers purgé.",
          );
        } else if (reason === "console_disconnect" || reason === "remote_disconnect") {
          pushToast(
            "Malvision verrouillé (session déconnectée)",
            "warning",
            "Session console/distante déconnectée — presse-papiers purgé.",
          );
        } else if (reason === "idle" || reason === "idle_timeout") {
          pushToast(
            "Malvision verrouillé après inactivité",
            "warning",
            "Délai d'inactivité dépassé — presse-papiers purgé.",
          );
        } else {
          pushToast("Malvision verrouillé", "warning");
        }
      } catch {
        // ignore
      }
    });

    const unlistenAppUnlocked = listen("app:unlocked", async () => {
      setIsAppLocked(false);
      try {
        await reloadAll();
      } catch {
        // ignore
      }
    });

    const unlistenLocked = listen("vaults:locked", async () => {
      try {
        await reloadAll();
      } catch {
        // ignore
      }
    });

    const unlistenVaultsChanged = listen("vaults:changed", async () => {
      try {
        await reloadAll();
      } catch {
        // ignore
      }
    });

    const unlistenWorkspace = listen("workspace:changed", async () => {
      try {
        const ws = await api.getWorkspace();
        setWorkspace(ws);
        setLastSyncAt(new Date());
      } catch {
        // ignore
      }
    });

    const unlistenSettings = listen<UiSettings>("settings:changed", (ev) => {
      setBootstrap((prev) => (prev ? { ...prev, ui_settings: ev.payload } : prev));
    });

    return () => {
      void unlistenExternal.then((fn) => fn());
      void unlistenAppLocked.then((fn) => fn());
      void unlistenAppUnlocked.then((fn) => fn());
      void unlistenLocked.then((fn) => fn());
      void unlistenVaultsChanged.then((fn) => fn());
      void unlistenWorkspace.then((fn) => fn());
      void unlistenSettings.then((fn) => fn());
    };
  }, [pushToast, reloadAll]);

  const applyWorkspace = useCallback((ws: WorkspaceSnapshot) => {
    setWorkspace(ws);
    setLastSyncAt(new Date());
    setBootstrap((prev) => (prev ? { ...prev, vaults: ws.vaults } : prev));
  }, []);

  const updateUiSettings = useCallback(
    async (next: UiSettings) => {
      setBootstrap((prev) => (prev ? { ...prev, ui_settings: next } : prev));
      try {
        const saved = await api.updateUiSettings(next);
        setBootstrap((prev) => (prev ? { ...prev, ui_settings: saved } : prev));
      } catch (err) {
        pushToast("Échec sauvegarde paramètres", "error", String(err));
      }
    },
    [pushToast],
  );

  const lockApplication = useCallback(() => {
    void api.rdpSetVisibleSessions("main", []).catch(() => {});
    void api.webSetVisibleSessions("main", []).catch(() => {});
    void api
      .lockAllVaults()
      .then((ws) => {
        applyWorkspace(ws);
        setIsAppLocked(true);
      })
      .catch((err) => pushToast("Erreur verrouillage", "error", String(err)));
  }, [applyWorkspace, pushToast]);

  return {
    bootstrap,
    setBootstrap,
    workspace,
    isAppLocked,
    setIsAppLocked,
    lockApplication,
    applyWorkspace,
    reloadAll,
    loading,
    lastSyncAt,
    updateUiSettings,
  };
}
