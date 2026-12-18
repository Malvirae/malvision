import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Copy,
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
  vaults: VaultSummary[];
  themeMode: UiThemeMode;
  sidebarCollapsed: boolean;
  onToggleSidebar: () => void;
  onOpenPalette: () => void;
  onClickVault: (vault: VaultSummary) => void;
  onToggleTheme: () => void;
  onOpenSettings: () => void;
}

export function Titlebar({
  vaults,
  themeMode,
  sidebarCollapsed,
  onToggleSidebar,
  onOpenPalette,
  onClickVault,
  onToggleTheme,
  onOpenSettings,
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
      className="glass-rail h-11 shrink-0 flex items-center justify-between px-3 border-b border-[var(--border-subtle)] select-none z-20"
    >
      <div className="flex items-center gap-2 min-w-0" data-tauri-drag-region>
        <button
          type="button"
          onClick={onToggleSidebar}
          title={
            sidebarCollapsed
              ? "Afficher l'arborescence (Ctrl+B)"
              : "Masquer l'arborescence (Ctrl+B)"
          }
          className="motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer shrink-0"
        >
          {sidebarCollapsed ? (
            <PanelLeftOpen className="w-4 h-4" />
          ) : (
            <PanelLeftClose className="w-4 h-4" />
          )}
        </button>

        <div className="flex items-center gap-2 pointer-events-none">
          <div className="w-6 h-6 rounded-lg bg-[var(--accent-soft)] border border-[var(--accent-ring)] flex items-center justify-center shadow-[0_0_16px_rgba(99,102,241,0.22)]">
            <img src={malvisionLogo} alt="Malvision" className="w-4 h-4 object-contain" />
          </div>
          <span className="text-[13px] font-semibold tracking-tight text-[var(--text-primary)]">
            Malvision
          </span>
          <span className="font-mono-code text-[10px] px-1.5 py-0.5 rounded-md bg-[var(--accent-soft)] border border-[var(--accent-ring)] text-[var(--accent-hover)] font-semibold">
            2.0
          </span>
        </div>

        <div className="hidden lg:flex items-center gap-1.5 ml-2">
          {vaults.map((v) => {
            const locked = v.status === "locked";
            const Icon = v.kind === "shared" ? Users : User;
            return (
              <button
                key={v.id}
                type="button"
                onClick={() => onClickVault(v)}
                title={`${v.name} (${v.kind === "shared" ? "Partagé" : "Perso"}) — ${v.status}`}
                className={`motion-fast inline-flex items-center gap-1.5 h-6 px-2.5 rounded-full text-[11px] font-medium border cursor-pointer ${
                  locked
                    ? "bg-amber-500/12 border-amber-500/35 text-amber-400 hover:bg-amber-500/20"
                    : "glass-surface glass-surface-interactive text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                }`}
              >
                <span
                  className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                    locked ? "bg-amber-400" : "bg-emerald-400 shadow-[0_0_6px_rgba(52,211,153,0.55)]"
                  }`}
                />
                <Icon className="w-3 h-3 shrink-0 opacity-75" />
                <span className="max-w-28 truncate">{v.name}</span>
                {locked && <Lock className="w-2.5 h-2.5 shrink-0" />}
              </button>
            );
          })}
        </div>
      </div>

      <button
        type="button"
        onClick={onOpenPalette}
        className="motion-fast group flex items-center justify-between w-80 max-w-[38vw] h-7 px-3 rounded-lg glass-input hover:border-[var(--border-strong)] hover:shadow-[inset_0_1px_0_var(--glass-highlight)] text-xs text-[var(--text-muted)] hover:text-[var(--text-secondary)] cursor-pointer"
      >
        <span className="flex items-center gap-2 truncate">
          <Search className="w-3.5 h-3.5 shrink-0 group-hover:text-[var(--accent-hover)] transition-colors" />
          <span className="truncate">Rechercher, lancer ou diagnostiquer…</span>
        </span>
        <span className="flex items-center gap-1 shrink-0">
          <kbd>Ctrl</kbd>
          <kbd>K</kbd>
        </span>
      </button>

      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={onToggleTheme}
          title={
            isLight
              ? "Thème : Clair (passer en Obsidienne)"
              : "Thème : Obsidienne (passer en Clair)"
          }
          className="motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <span className="relative w-3.5 h-3.5 flex items-center justify-center">
            <Moon
              className={`w-3.5 h-3.5 absolute transition-all duration-200 ${
                isLight ? "opacity-0 rotate-90 scale-50" : "opacity-100 rotate-0 scale-100"
              }`}
            />
            <Sun
              className={`w-3.5 h-3.5 absolute text-amber-500 transition-all duration-200 ${
                isLight ? "opacity-100 rotate-0 scale-100" : "opacity-0 -rotate-90 scale-50"
              }`}
            />
          </span>
        </button>

        <button
          type="button"
          onClick={onOpenSettings}
          title="Paramètres (Ctrl+,)"
          className="motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <Settings className="w-3.5 h-3.5" />
        </button>

        <div className="w-px h-4 bg-[var(--border-subtle)] mx-1" />

        <button
          type="button"
          onClick={() => void appWindow.minimize()}
          aria-label="Réduire"
          className="motion-fast h-7 w-8 rounded-md inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <Minus className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={() => void appWindow.toggleMaximize()}
          aria-label={maximized ? "Restaurer" : "Agrandir"}
          className="motion-fast h-7 w-8 rounded-md inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          {maximized ? <Copy className="w-3 h-3" /> : <Square className="w-3 h-3" />}
        </button>
        <button
          type="button"
          onClick={() => void appWindow.close()}
          aria-label="Fermer"
          className="motion-fast h-7 w-8 rounded-md inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-rose-600 cursor-pointer"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </header>
  );
}
