import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import type { ToastAction, ToastTone } from "./useToasts";
import { api } from "../lib/api";
import type {
  AppInfoDto,
  UiSettings,
  UpdateCheckResultDto,
  UpdaterProgressEvent,
} from "../types/models";

interface UseAppUpdaterOptions {
  ready: boolean;
  viewState: "onboarding" | "locked" | "cockpit";
  canAutoOpenModal: boolean;
  settings: UiSettings;
  updateUiSettings: (next: UiSettings) => Promise<void>;
  pushToast: (
    title: string,
    tone?: ToastTone,
    detail?: string,
    durationMs?: number,
    action?: ToastAction,
  ) => void;
}

export function useAppUpdater({
  ready,
  viewState,
  canAutoOpenModal,
  settings,
  updateUiSettings,
  pushToast,
}: UseAppUpdaterOptions) {
  const [availableUpdate, setAvailableUpdate] = useState<UpdateCheckResultDto | null>(null);
  const [modalOpen, setModalOpen] = useState(false);
  const [whatsNewOpen, setWhatsNewOpen] = useState(false);
  const [appInfo, setAppInfo] = useState<AppInfoDto | null>(null);
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState<UpdaterProgressEvent | null>(null);
  const [installError, setInstallError] = useState<string | null>(null);

  const autoCheckedRef = useRef(false);
  const dismissedForSessionRef = useRef(false);
  const whatsNewEvaluatedRef = useRef(false);
  const canAutoOpenRef = useRef(canAutoOpenModal);
  canAutoOpenRef.current = canAutoOpenModal;

  useEffect(() => {
    const unlisten = listen<UpdaterProgressEvent>("updater:progress", (ev) => {
      setProgress(ev.payload);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  useEffect(() => {
    if (!ready) return;
    void api.appGetInfo().then(setAppInfo).catch(() => {});
  }, [ready]);

  useEffect(() => {
    if (!ready || !appInfo || whatsNewEvaluatedRef.current) return;
    const current = appInfo.version;
    if (viewState === "onboarding") {
      whatsNewEvaluatedRef.current = true;
      if (settings.last_seen_version !== current) {
        void updateUiSettings({ ...settings, last_seen_version: current });
      }
      return;
    }
    if (viewState === "cockpit") {
      whatsNewEvaluatedRef.current = true;
      if (settings.last_seen_version !== current) {
        setWhatsNewOpen(true);
      }
    }
  }, [ready, appInfo, viewState, settings, updateUiSettings]);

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
            if (canAutoOpenRef.current && !dismissedForSessionRef.current) {
              setModalOpen(true);
            } else {
              pushToast(
                `Mise à jour v${res.latest_version ?? ""} disponible`,
                "info",
                "Une nouvelle version de Malvision est prête sur GitHub Releases.",
                8500,
                { label: "Voir les nouveautés", onClick: () => setModalOpen(true) },
              );
            }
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
      dismissedForSessionRef.current = true;
      setModalOpen(false);
    }
  }, [installing]);

  const closeWhatsNew = useCallback(() => {
    setWhatsNewOpen(false);
    const current = appInfo?.version;
    if (current && settings.last_seen_version !== current) {
      void updateUiSettings({ ...settings, last_seen_version: current });
    }
  }, [appInfo, settings, updateUiSettings]);

  const openWhatsNew = useCallback(() => setWhatsNewOpen(true), []);

  return {
    availableUpdate,
    modalOpen,
    setModalOpen,
    closeModal,
    whatsNewOpen,
    openWhatsNew,
    closeWhatsNew,
    appVersion: appInfo?.version ?? "2.0.10",
    currentReleaseNotes: appInfo?.release_notes ?? "",
    releasesUrl: appInfo?.releases_url ?? "https://github.com/Malvirae/malvision/releases",
    checking,
    installing,
    progress,
    installError,
    checkNow,
    installUpdate,
  };
}
