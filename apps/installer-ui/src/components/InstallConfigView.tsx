import { open } from "@tauri-apps/plugin-dialog";
import { ArrowRight, FolderOpen, Sparkles } from "lucide-react";
import malvisionLogo from "../assets/malvision-logo.png";
import type { InstallOptions, InstallerContext } from "../types";
import { ToggleSwitch } from "./ToggleSwitch";

interface InstallConfigViewProps {
  ctx: InstallerContext;
  options: InstallOptions;
  error: string | null;
  onChange: (next: InstallOptions) => void;
  onSubmit: () => void;
}

export function InstallConfigView({
  ctx,
  options,
  error,
  onChange,
  onSubmit,
}: InstallConfigViewProps) {
  const handleBrowse = async () => {
    const selected = await open({
      title: "Choisir le dossier d'installation de Malvision",
      directory: true,
      multiple: false,
      defaultPath: options.install_dir,
    });
    if (typeof selected === "string" && selected.trim()) {
      onChange({ ...options, install_dir: selected });
    }
  };

  const title = ctx.is_upgrade ? "Mettre à jour Malvision" : "Installer Malvision";
  const cta = ctx.is_upgrade
    ? `Mettre à jour vers ${ctx.version}`
    : `Installer Malvision ${ctx.version}`;

  return (
    <div className="panel-in flex-1 min-h-0 flex flex-col justify-between gap-4">
      <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-4 pr-0.5">
        <div className="flex items-center gap-3.5">
          <div className="lg-card h-13 w-13 rounded-2xl flex items-center justify-center shrink-0">
            <img src={malvisionLogo} alt="Malvision" className="w-8 h-8 object-contain" />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <h1 className="text-[19px] font-semibold tracking-tight text-[var(--text-primary)]">
                {title}
              </h1>
              {ctx.is_upgrade && ctx.existing_version ? (
                <span className="font-mono-code text-[10px] px-2 py-0.5 rounded-full bg-emerald-500/18 border border-emerald-400/35 text-emerald-300 font-semibold">
                  v{ctx.existing_version} → v{ctx.version}
                </span>
              ) : (
                <span className="font-mono-code text-[10px] px-2 py-0.5 rounded-full bg-[var(--accent-soft)] border border-[var(--accent-ring)] text-[var(--accent-hover)] font-semibold">
                  v{ctx.version}
                </span>
              )}
            </div>
            <p className="text-xs text-[var(--text-secondary)] mt-0.5 flex items-center gap-1.5">
              <Sparkles className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
              {ctx.is_upgrade
                ? "Vos coffres chiffrés et paramètres locaux seront intégralement conservés."
                : "Gestionnaire de connexions Zero-Trust · Installation propre Windows x64."}
            </p>
          </div>
        </div>

        <div className="lg-card rounded-2xl p-3.5 flex flex-col gap-2">
          <label className="text-[11px] font-medium text-[var(--text-secondary)]">
            Dossier d&apos;installation
          </label>
          <div className="flex items-center gap-2">
            <input
              type="text"
              value={options.install_dir}
              onChange={(e) => onChange({ ...options, install_dir: e.target.value })}
              className="glass-input flex-1 h-9 px-3 rounded-xl text-xs font-mono-code"
            />
            <button
              type="button"
              onClick={() => void handleBrowse()}
              className="btn-secondary-glass h-9 px-3 rounded-xl text-xs font-medium inline-flex items-center gap-1.5 shrink-0 cursor-pointer"
            >
              <FolderOpen className="w-3.5 h-3.5" />
              Parcourir
            </button>
          </div>
        </div>

        <div className="lg-card rounded-2xl px-4 py-1 divide-y divide-[var(--border-subtle)]">
          <div className="py-2.5 flex items-center justify-between gap-3">
            <div>
              <div className="text-xs font-medium text-[var(--text-primary)]">
                Raccourci sur le Bureau
              </div>
              <div className="text-[10.5px] text-[var(--text-muted)]">
                Accès rapide depuis le bureau Windows
              </div>
            </div>
            <ToggleSwitch
              checked={options.create_desktop_shortcut}
              onChange={(next) => onChange({ ...options, create_desktop_shortcut: next })}
              ariaLabel="Raccourci sur le Bureau"
            />
          </div>

          <div className="py-2.5 flex items-center justify-between gap-3">
            <div>
              <div className="text-xs font-medium text-[var(--text-primary)]">
                Menu Démarrer
              </div>
              <div className="text-[10.5px] text-[var(--text-muted)]">
                Ajoute Malvision dans tous les programmes Windows
              </div>
            </div>
            <ToggleSwitch
              checked={options.create_start_menu_shortcut}
              onChange={(next) => onChange({ ...options, create_start_menu_shortcut: next })}
              ariaLabel="Menu Démarrer"
            />
          </div>

          <div className="py-2.5 flex items-center justify-between gap-3">
            <div>
              <div className="text-xs font-medium text-[var(--text-primary)]">
                Lancer au démarrage
              </div>
              <div className="text-[10.5px] text-[var(--text-muted)]">
                Ouvre Malvision automatiquement avec votre session Windows
              </div>
            </div>
            <ToggleSwitch
              checked={options.start_with_windows}
              onChange={(next) => onChange({ ...options, start_with_windows: next })}
              ariaLabel="Lancer au démarrage"
            />
          </div>
        </div>

        {error && (
          <div className="rounded-xl px-3 py-2 text-[11px] bg-rose-500/15 border border-rose-400/35 text-rose-200">
            {error}
          </div>
        )}
      </div>

      <div className="shrink-0 flex items-center justify-between pt-3 border-t border-[var(--border-subtle)]">
        <span className="text-[10.5px] text-[var(--text-muted)]">
          Éditeur : Malvirae · Aucun composant tiers requis
        </span>
        <button
          type="button"
          onClick={onSubmit}
          className="btn-primary-glass h-9 px-5 rounded-xl text-xs font-semibold inline-flex items-center gap-2 cursor-pointer"
        >
          <span>{cta}</span>
          <ArrowRight className="w-3.5 h-3.5" />
        </button>
      </div>
    </div>
  );
}
