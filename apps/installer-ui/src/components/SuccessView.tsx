import { CheckCircle2 } from "lucide-react";
import { ToggleSwitch } from "./ToggleSwitch";

interface SuccessViewProps {
  isUninstall: boolean;
  isUpgrade: boolean;
  version: string;
  installDir: string;
  launchAfter: boolean;
  autoLaunching: boolean;
  onToggleLaunch: (next: boolean) => void;
  onFinish: () => void;
}

export function SuccessView({
  isUninstall,
  isUpgrade,
  version,
  installDir,
  launchAfter,
  autoLaunching,
  onToggleLaunch,
  onFinish,
}: SuccessViewProps) {
  const title = isUninstall
    ? "Malvision a été désinstallé"
    : isUpgrade
      ? `Malvision ${version} est prêt`
      : "Installation terminée";
  const subtitle = isUninstall
    ? "L'application et les raccourcis ont été supprimés proprement."
    : autoLaunching
      ? "Redémarrage automatique de Malvision…"
      : `Malvision a été installé dans ${installDir}.`;

  return (
    <div className="panel-in flex-1 min-h-0 flex flex-col justify-between gap-4">
      <div className="flex-1 min-h-0 flex flex-col items-center justify-center text-center gap-4">
        <div className="check-pop-in w-16 h-16 rounded-full bg-emerald-500/18 border border-emerald-400/45 flex items-center justify-center shadow-[0_0_32px_rgba(52,211,153,0.35)]">
          <CheckCircle2 className="w-9 h-9 text-emerald-300" />
        </div>
        <div>
          <h1 className="text-[20px] font-semibold tracking-tight text-[var(--text-primary)]">
            {title}
          </h1>
          <p className="text-xs text-[var(--text-secondary)] mt-1.5 max-w-md break-words">
            {subtitle}
          </p>
        </div>

        {!isUninstall && !autoLaunching && (
          <div className="lg-card rounded-2xl px-4 py-3 flex items-center justify-between gap-6 w-full max-w-sm mt-1">
            <span className="text-xs font-medium text-[var(--text-primary)]">
              Lancer Malvision maintenant
            </span>
            <ToggleSwitch
              checked={launchAfter}
              onChange={onToggleLaunch}
              ariaLabel="Lancer Malvision maintenant"
            />
          </div>
        )}
      </div>

      <div className="shrink-0 flex items-center justify-end pt-3 border-t border-[var(--border-subtle)]">
        <button
          type="button"
          onClick={onFinish}
          className="btn-primary-glass h-9 px-6 rounded-xl text-xs font-semibold cursor-pointer"
        >
          Terminer
        </button>
      </div>
    </div>
  );
}
