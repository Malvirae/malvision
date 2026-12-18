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
  const [feedUrlUsed, setFeedUrlUsed] = useState<string | null>(null);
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

  const checkNow = useCallback(
    async (feedUrlOverride?: string): Promise<UpdateCheckResultDto> => {
      setChecking(true);
      const override = feedUrlOverride !== undefined ? feedUrlOverride.trim() : undefined;
      try {
        const res = await api.appCheckUpdates(override ?? null);
        if (res.status === "update_available") {
          setAvailableUpdate(res);
          setFeedUrlUsed(override && override.length > 0 ? override : settings.update_feed_url);
          setInstallError(null);
          setModalOpen(true);
        } else if (res.status === "up_to_date") {
          setAvailableUpdate(null);
        }
        return res;
      } finally {
        setChecking(false);
      }
    },
    [settings.update_feed_url],
  );

  useEffect(() => {
    if (!ready || autoCheckedRef.current) return;
    if (!settings.auto_check_updates || settings.update_feed_url.trim().length === 0) return;

    autoCheckedRef.current = true;
    const feed = settings.update_feed_url.trim();
    const timer = window.setTimeout(() => {
      void api
        .appCheckUpdates(feed)
        .then((res) => {
          if (res.status === "update_available") {
            setAvailableUpdate(res);
            setFeedUrlUsed(feed);
            pushToast(
              `Mise à jour v${res.latest_version ?? ""} disponible`,
              "info",
              "Une nouvelle version de Malvision est prête à être installée.",
              7500,
              { label: "Voir", onClick: () => setModalOpen(true) },
            );
          }
        })
        .catch(() => {
          // Vérification automatique silencieuse en cas d'erreur réseau ou hors-ligne.
        });
    }, 3000);

    return () => window.clearTimeout(timer);
  }, [ready, settings.auto_check_updates, settings.update_feed_url, pushToast]);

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
      const override = feedUrlUsed && feedUrlUsed.trim().length > 0 ? feedUrlUsed.trim() : null;
      await api.appDownloadAndInstallUpdate(override);
    } catch (err) {
      setInstallError(String(err));
      setInstalling(false);
      setProgress(null);
    }
  }, [availableUpdate, feedUrlUsed, installing]);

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
