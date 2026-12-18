import { getCurrentWindow } from "@tauri-apps/api/window";
import { AlertTriangle, Trash2 } from "lucide-react";
import malvisionLogo from "../assets/malvision-logo.png";
import type { InstallerContext } from "../types";
import { ToggleSwitch } from "./ToggleSwitch";

interface UninstallConfirmViewProps {
  ctx: InstallerContext;
  removeUserData: boolean;
  error: string | null;
  onToggleRemoveData: (next: boolean) => void;
  onConfirm: () => void;
}

export function UninstallConfirmView({
  ctx,
  removeUserData,
  error,
  onToggleRemoveData,
  onConfirm,
}: UninstallConfirmViewProps) {
  const win = getCurrentWindow();

  return (
    <div className="panel-in flex-1 min-h-0 flex flex-col justify-between gap-4">
      <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-4 pr-0.5">
        <div className="flex items-center gap-3.5">
          <div className="lg-card h-13 w-13 rounded-2xl flex items-center justify-center shrink-0">
            <img src={malvisionLogo} alt="Malvision" className="w-8 h-8 object-contain" />
          </div>
          <div>
            <h1 className="text-[19px] font-semibold tracking-tight text-[var(--text-primary)]">
              Désinstaller Malvision
            </h1>
            <p className="text-xs text-[var(--text-secondary)] mt-0.5">
              Supprime l&apos;application, les raccourcis et l&apos;entrée Windows.
            </p>
          </div>
        </div>

        <div className="lg-card rounded-2xl p-4 flex flex-col gap-1.5">
          <span className="text-[11px] text-[var(--text-muted)] font-medium">
            Dossier qui sera supprimé
          </span>
          <span className="font-mono-code text-xs text-[var(--text-primary)] break-all">
            {ctx.default_install_dir}
          </span>
        </div>

        <div className="lg-card rounded-2xl px-4 py-3.5 flex items-start justify-between gap-4">
          <div className="min-w-0">
            <div className="text-xs font-medium text-[var(--text-primary)]">
              Supprimer aussi mes coffres et réglages locaux
            </div>
            <p className="text-[10.5px] text-[var(--text-muted)] mt-1 leading-relaxed">
              Laissez désactivé pour conserver vos coffres chiffrés et préférences dans{" "}
              <span className="font-mono-code text-[var(--text-secondary)]">
                {ctx.user_data_dir}
              </span>
              .
            </p>
            {removeUserData && (
              <div className="mt-2.5 flex items-center gap-2 text-[11px] text-amber-300 bg-amber-500/12 border border-amber-400/30 rounded-xl px-2.5 py-1.5">
                <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
                <span>Action irréversible : les coffres locaux seront effacés définitivement.</span>
              </div>
            )}
          </div>
          <ToggleSwitch
            checked={removeUserData}
            onChange={onToggleRemoveData}
            ariaLabel="Supprimer aussi mes coffres et réglages locaux"
          />
        </div>

        {error && (
          <div className="rounded-xl px-3 py-2 text-[11px] bg-rose-500/15 border border-rose-400/35 text-rose-200">
            {error}
          </div>
        )}
      </div>

      <div className="shrink-0 flex items-center justify-end gap-2.5 pt-3 border-t border-[var(--border-subtle)]">
        <button
          type="button"
          onClick={() => void win.close()}
          className="btn-secondary-glass h-9 px-4 rounded-xl text-xs font-medium cursor-pointer"
        >
          Annuler
        </button>
        <button
          type="button"
          onClick={onConfirm}
          className="btn-danger-glass h-9 px-5 rounded-xl text-xs font-semibold inline-flex items-center gap-2 cursor-pointer"
        >
          <Trash2 className="w-3.5 h-3.5" />
          Désinstaller Malvision
        </button>
      </div>
    </div>
  );
}
