import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AmbientBackdrop } from "./components/AmbientBackdrop";
import { InstallConfigView } from "./components/InstallConfigView";
import { InstallerTitlebar } from "./components/InstallerTitlebar";
import { ProgressView } from "./components/ProgressView";
import { SuccessView } from "./components/SuccessView";
import { UninstallConfirmView } from "./components/UninstallConfirmView";
import type { InstallOptions, InstallerContext, ProgressEvent } from "./types";

type Phase = "loading" | "config" | "running" | "done";

const INSTALL_STEPS = [
  "Arrêt des instances en cours",
  "Extraction des fichiers",
  "Installation du désinstalleur",
  "Configuration des raccourcis",
  "Enregistrement Windows",
];

const UNINSTALL_STEPS = [
  "Fermeture de Malvision",
  "Suppression des raccourcis",
  "Nettoyage du registre Windows",
  "Suppression des fichiers",
];

export function App() {
  const [ctx, setCtx] = useState<InstallerContext | null>(null);
  const [phase, setPhase] = useState<Phase>("loading");
  const [options, setOptions] = useState<InstallOptions>({
    install_dir: "",
    create_desktop_shortcut: true,
    create_start_menu_shortcut: true,
    start_with_windows: false,
  });
  const [removeUserData, setRemoveUserData] = useState(false);
  const [progress, setProgress] = useState<ProgressEvent>({
    percent: 0,
    step_label: "Préparation…",
    step_index: 0,
  });
  const [error, setError] = useState<string | null>(null);
  const [launchAfter, setLaunchAfter] = useState(true);
  const [finalInstallDir, setFinalInstallDir] = useState("");
  const autoStartedRef = useRef(false);

  const runInstallFlow = useCallback(
    async (currentCtx: InstallerContext, opts: InstallOptions) => {
      setError(null);
      setPhase("running");
      setProgress({ percent: 4, step_label: "Préparation de l'installation…", step_index: 0 });
      try {
        const res = await invoke<{ install_dir: string; installed_bytes: number }>("run_install", {
          options: opts,
        });
        setFinalInstallDir(res.install_dir);
        setPhase("done");
        if (currentCtx.auto_start_update) {
          window.setTimeout(() => {
            void invoke("launch_malvision_and_exit", { installDir: res.install_dir });
          }, 1100);
        }
      } catch (err) {
        setError(String(err));
        setPhase("config");
      }
    },
    [],
  );

  const runUninstallFlow = useCallback(
    async (targetDir: string, wipeData: boolean) => {
      setError(null);
      setPhase("running");
      setProgress({ percent: 5, step_label: "Préparation de la désinstallation…", step_index: 0 });
      try {
        await invoke("run_uninstall", {
          targetDir,
          removeUserData: wipeData,
        });
        setPhase("done");
      } catch (err) {
        setError(String(err));
        setPhase("config");
      }
    },
    [],
  );

  useEffect(() => {
    const unlisten = listen<ProgressEvent>("installer:progress", (ev) => {
      setProgress(ev.payload);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  useEffect(() => {
    void invoke<InstallerContext>("get_installer_context")
      .then((loaded) => {
        setCtx(loaded);
        const initOpts: InstallOptions = {
          install_dir: loaded.default_install_dir,
          create_desktop_shortcut: !loaded.is_upgrade,
          create_start_menu_shortcut: true,
          start_with_windows: loaded.start_with_windows,
        };
        setOptions(initOpts);
        setFinalInstallDir(loaded.default_install_dir);
        if (loaded.auto_start_update && !autoStartedRef.current) {
          autoStartedRef.current = true;
          void runInstallFlow(loaded, initOpts);
        } else {
          setPhase("config");
        }
      })
      .catch((err) => {
        setError(String(err));
        setPhase("config");
      });
  }, [runInstallFlow]);

  const handleFinish = () => {
    if (!ctx) return;
    if (ctx.mode === "uninstall") {
      void invoke("finish_uninstall_and_exit");
      return;
    }
    if (launchAfter) {
      void invoke("launch_malvision_and_exit", { installDir: finalInstallDir });
    } else {
      void getCurrentWindow().close();
    }
  };

  const isUninstall = ctx?.mode === "uninstall";
  const barTitle = isUninstall
    ? "Désinstallation de Malvision"
    : ctx?.mode === "update"
      ? "Mise à jour de Malvision"
      : "Malvision Setup";

  return (
    <div className="relative h-screen w-screen flex flex-col p-3 gap-2 overflow-hidden bg-[#05070D]">
      <AmbientBackdrop />
      <InstallerTitlebar
        title={barTitle}
        version={ctx?.version ?? "2.0.0"}
        busy={phase === "running"}
      />

      <main className="lg-island relative z-10 flex-1 min-h-0 rounded-[24px] p-6">
        {phase === "loading" || !ctx ? (
          <div className="h-full flex items-center justify-center text-xs text-[var(--text-secondary)]">
            {error ?? "Initialisation…"}
          </div>
        ) : phase === "config" && isUninstall ? (
          <UninstallConfirmView
            ctx={ctx}
            removeUserData={removeUserData}
            error={error}
            onToggleRemoveData={setRemoveUserData}
            onConfirm={() => void runUninstallFlow(ctx.default_install_dir, removeUserData)}
          />
        ) : phase === "config" ? (
          <InstallConfigView
            ctx={ctx}
            options={options}
            error={error}
            onChange={setOptions}
            onSubmit={() => void runInstallFlow(ctx, options)}
          />
        ) : phase === "running" ? (
          <ProgressView
            heading={
              isUninstall
                ? "Désinstallation en cours…"
                : ctx.is_upgrade
                  ? `Mise à jour vers Malvision ${ctx.version}…`
                  : `Installation de Malvision ${ctx.version}…`
            }
            percent={progress.percent}
            statusLabel={progress.step_label}
            steps={isUninstall ? UNINSTALL_STEPS : INSTALL_STEPS}
            activeStepIndex={progress.step_index}
          />
        ) : (
          <SuccessView
            isUninstall={isUninstall}
            isUpgrade={ctx.is_upgrade}
            version={ctx.version}
            installDir={finalInstallDir}
            launchAfter={launchAfter}
            autoLaunching={ctx.auto_start_update}
            onToggleLaunch={setLaunchAfter}
            onFinish={handleFinish}
          />
        )}
      </main>
    </div>
  );
}
