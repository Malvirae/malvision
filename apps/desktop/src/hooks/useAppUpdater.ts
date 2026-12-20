import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import type { ToastAction, ToastTone } from "./useToasts";
import { api } from "../lib/api";
import type { UiSettings, UpdateCheckResultDto, UpdaterProgressEvent } from "../types/models";

interface UseAppUpdaterOptions {
  ready: boolean;
  settings: UiSettings;
  pushToast: (
    title: string,
    tone?: ToastTone,
    detail?: string,
    durationMs?: number,
    action?: ToastAction,
  ) => void;
}

export function useAppUpdater({ ready, settings, pushToast }: UseAppUpdaterOptions) {
  const [availableUpdate, setAvailableUpdate] = useState<UpdateCheckResultDto | null>(null);
  const [modalOpen, setModalOpen] = useState(false);
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState<UpdaterProgressEvent | null>(null);
  const [installError, setInstallError] = useState<string | null>(null);
  const autoCheckedRef = useRef(false);

  useEffect(() => {
    const unlisten = listen<UpdaterProgressEvent>("updater:progress", (ev) => {
      setProgress(ev.payload);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  const checkNow = useCallback(async (): Promise<UpdateCheckResultDto> => {
    setChecking(true);
    try {
      const res = await api.appCheckUpdates();
      if (res.status === "update_available") {
        setAvailableUpdate(res);
        setInstallError(null);
        setModalOpen(true);
      } else if (res.status === "up_to_date") {
        setAvailableUpdate(null);
      }
      return res;
    } finally {
      setChecking(false);
    }
  }, []);

  useEffect(() => {
    if (!ready || autoCheckedRef.current) return;
    if (!settings.auto_check_updates) return;

    autoCheckedRef.current = true;
    const timer = window.setTimeout(() => {
      void api
        .appCheckUpdates()
        .then((res) => {
          if (res.status === "update_available") {
            setAvailableUpdate(res);
            pushToast(
              `Mise à jour v${res.latest_version ?? ""} disponible`,
              "info",
              "Une nouvelle version de Malvision est prête sur GitHub Releases.",
              7500,
              { label: "Voir", onClick: () => setModalOpen(true) },
            );
          }
        })
        .catch(() => {
          // Vérification automatique silencieuse hors-ligne ou rate-limit GitHub.
        });
    }, 3000);

    return () => window.clearTimeout(timer);
  }, [ready, settings.auto_check_updates, pushToast]);

  const installUpdate = useCallback(async () => {
    if (!availableUpdate || installing) return;
    setInstalling(true);
    setInstallError(null);
    setProgress({
      downloaded_bytes: 0,
      total_bytes: availableUpdate.asset_size ?? 0,
      percent: 0,
      stage: "downloading",
    });
    try {
      await api.appDownloadAndInstallUpdate();
    } catch (err) {
      setInstallError(String(err));
      setInstalling(false);
      setProgress(null);
    }
  }, [availableUpdate, installing]);

  const closeModal = useCallback(() => {
    if (!installing) {
      setModalOpen(false);
    }
  }, [installing]);

  return {
    availableUpdate,
    modalOpen,
    setModalOpen,
    closeModal,
    checking,
    installing,
    progress,
    installError,
    checkNow,
    installUpdate,
  };
}
