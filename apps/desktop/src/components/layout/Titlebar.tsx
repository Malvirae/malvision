import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Copy,
  Download,
  Lock,
  Minus,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  Search,
  Settings,
  Square,
  Sun,
  User,
  Users,
  X,
} from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import type { UiThemeMode, VaultSummary } from "../../types/models";

interface TitlebarProps {
  appVersion: string;
  vaults: VaultSummary[];
  themeMode: UiThemeMode;
  isPortable: boolean;
  minimal?: boolean;
  sidebarCollapsed: boolean;
  onToggleSidebar: () => void;
  onOpenPalette: () => void;
  onClickVault: (vault: VaultSummary) => void;
  onToggleTheme: () => void;
  onLockApp: () => void;
  onOpenSettings: () => void;
  availableUpdateVersion?: string | null;
  onOpenUpdateModal?: () => void;
}

export function Titlebar({
  appVersion,
  vaults,
  themeMode,
  isPortable,
  minimal = false,
  sidebarCollapsed,
  onToggleSidebar,
  onOpenPalette,
  onClickVault,
  onToggleTheme,
  onLockApp,
  onOpenSettings,
  availableUpdateVersion,
  onOpenUpdateModal,
}: TitlebarProps) {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    const win = getCurrentWindow();
    void win.isMaximized().then(setMaximized).catch(() => {});
    const unlisten = win.onResized(() => {
      void win.isMaximized().then(setMaximized).catch(() => {});
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  const appWindow = getCurrentWindow();
  const isLight = themeMode === "light";

  return (
    <header
      data-tauri-drag-region
      className="relative z-20 h-10 shrink-0 flex items-center justify-between px-1 select-none"
    >
      <div className="flex items-center gap-2 min-w-0" data-tauri-drag-region>
        {!minimal && (
          <button
            type="button"
            onClick={onToggleSidebar}
            title={
              sidebarCollapsed
                ? "Afficher l'arborescence (Ctrl+B)"
                : "Masquer l'arborescence (Ctrl+B)"
            }
            className="motion-fast lg-pill h-8 w-8 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:-translate-y-[1px] active:scale-[0.95] cursor-pointer shrink-0"
          >
            {sidebarCollapsed ? (
              <PanelLeftOpen className="w-3.5 h-3.5" />
            ) : (
              <PanelLeftClose className="w-3.5 h-3.5" />
            )}
          </button>
        )}

        <div className="lg-pill h-8 px-3 rounded-full flex items-center gap-2 pointer-events-none">
          <img src={malvisionLogo} alt="Malvision" className="w-4 h-4 object-contain" />
          <span className="text-[12.5px] font-semibold tracking-tight text-[var(--text-primary)]">
            Malvision
          </span>
          <span className="font-mono-code tabular-nums text-[10px] px-1.5 py-0.5 rounded-full bg-[var(--accent-soft)] text-[var(--accent-hover)] font-semibold">
            {appVersion}
          </span>
          {isPortable && (
            <span className="font-mono-code text-[9px] px-1.5 py-0.5 rounded-full bg-emerald-500/18 border border-emerald-400/35 text-emerald-400 font-semibold tracking-wider">
              PORTABLE
            </span>
          )}
        </div>

        {!minimal && (
          <div className="hidden lg:flex items-center gap-1.5">
            {vaults.map((v) => {
              const locked = v.status === "locked";
              const Icon = v.kind === "shared" ? Users : User;
              return (
                <button
                  key={v.id}
                  type="button"
                  onClick={() => onClickVault(v)}
                  title={`${v.name} (${v.kind === "shared" ? "Partagé" : "Perso"}) — ${v.status}`}
                  className={`motion-fast inline-flex items-center gap-1.5 h-7 px-3 rounded-full text-[11px] font-medium cursor-pointer hover:-translate-y-[1px] active:scale-[0.96] ${
                    locked
                      ? "bg-amber-500/16 border border-amber-400/40 text-amber-400 hover:bg-amber-500/24"
                      : "lg-pill text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  <span
                    className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                      locked
                        ? "bg-amber-400"
                        : "bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.7)]"
                    }`}
                  />
                  <Icon className="w-3 h-3 shrink-0 opacity-75" />
                  <span className="max-w-28 truncate">{v.name}</span>
                  {locked && <Lock className="w-2.5 h-2.5 shrink-0" />}
                </button>
              );
            })}
          </div>
        )}
      </div>

      {!minimal && (
        <button
          type="button"
          onClick={onOpenPalette}
          className="motion-fast lg-pill group flex items-center justify-between w-80 max-w-[36vw] h-8 px-3.5 rounded-full text-xs text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:-translate-y-[1px] active:scale-[0.98] cursor-pointer"
        >
          <span className="relative z-10 flex items-center gap-2 truncate">
            <Search className="w-3.5 h-3.5 shrink-0 text-[var(--accent-hover)]" />
            <span className="truncate">Rechercher, lancer ou diagnostiquer…</span>
          </span>
          <span className="relative z-10 flex items-center gap-1 shrink-0">
            <kbd>Ctrl</kbd>
            <kbd>K</kbd>
          </span>
        </button>
      )}

      <div className="flex items-center gap-2">
        {!minimal && availableUpdateVersion && onOpenUpdateModal && (
          <button
            type="button"
            onClick={onOpenUpdateModal}
            title={`Nouvelle version ${availableUpdateVersion} disponible`}
            className={`motion-fast h-8 px-3 rounded-full inline-flex items-center gap-1.5 text-[11px] font-semibold whitespace-nowrap shrink-0 bg-gradient-to-r from-emerald-500/24 via-indigo-500/26 to-cyan-500/24 border hover:brightness-110 hover:-translate-y-[1px] active:scale-[0.96] shadow-[0_0_16px_rgba(52,211,153,0.22)] cursor-pointer ${
              isLight
                ? "border-emerald-500/45 text-emerald-700"
                : "border-emerald-400/45 text-emerald-300"
            }`}
          >
            <Download className="w-3.5 h-3.5 shrink-0" />
            <span>Mise à jour v{availableUpdateVersion}</span>
          </button>
        )}

        {!minimal && (
          <div className="lg-pill h-8 px-1 rounded-full flex items-center gap-0.5">
            <button
              type="button"
              onClick={onLockApp}
              title="Verrouiller Malvision (Ctrl+Shift+L)"
              aria-label="Verrouiller Malvision"
              className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-amber-400 hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
            >
              <Lock className="w-3.5 h-3.5" />
            </button>

            <button
              type="button"
              onClick={onToggleTheme}
              title={
                isLight
                  ? "Thème : Clair (passer en Obsidienne)"
                  : "Thème : Obsidienne (passer en Clair)"
              }
              className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
            >
              <span className="relative w-3.5 h-3.5 flex items-center justify-center">
                <Moon
                  className={`w-3.5 h-3.5 absolute transition-[opacity,transform] duration-200 ${
                    isLight ? "opacity-0 rotate-90 scale-50" : "opacity-100 rotate-0 scale-100"
                  }`}
                />
                <Sun
                  className={`w-3.5 h-3.5 absolute text-amber-500 transition-[opacity,transform] duration-200 ${
                    isLight ? "opacity-100 rotate-0 scale-100" : "opacity-0 -rotate-90 scale-50"
                  }`}
                />
              </span>
            </button>

            <button
              type="button"
              onClick={onOpenSettings}
              title="Paramètres (Ctrl+,)"
              className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
            >
              <Settings className="w-3.5 h-3.5" />
            </button>
          </div>
        )}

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
            aria-label={maximized ? "Restaurer" : "Agrandir"}
            className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
          >
            {maximized ? <Copy className="w-3 h-3" /> : <Square className="w-3 h-3" />}
          </button>
          <button
            type="button"
            onClick={() => void appWindow.close()}
            aria-label="Fermer"
            className="motion-fast relative z-10 h-6 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-rose-600 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </header>
  );
}
