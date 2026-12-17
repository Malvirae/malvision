import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  LayoutGrid,
  Lock,
  Minus,
  Moon,
  Rows3,
  Search,
  Settings,
  Square,
  Sun,
  Users,
  User,
  X,
  Copy,
  Monitor,
  PanelLeftClose,
  PanelLeftOpen,
} from "lucide-react";
import malvisionLogo from "../../assets/malvision-logo.png";
import type { UiDensity, UiThemeMode, VaultSummary } from "../../types/models";

interface TitlebarProps {
  vaults: VaultSummary[];
  themeMode: UiThemeMode;
  density: UiDensity;
  sidebarCollapsed: boolean;
  onToggleSidebar: () => void;
  onOpenPalette: () => void;
  onClickVault: (vault: VaultSummary) => void;
  onToggleDensity: () => void;
  onCycleTheme: () => void;
  onOpenSettings: () => void;
}

export function Titlebar({
  vaults,
  themeMode,
  density,
  sidebarCollapsed,
  onToggleSidebar,
  onOpenPalette,
  onClickVault,
  onToggleDensity,
  onCycleTheme,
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

  const ThemeIcon = themeMode === "dark" ? Moon : themeMode === "light" ? Sun : Monitor;
  const themeLabel =
    themeMode === "dark" ? "Obsidian" : themeMode === "light" ? "Clair" : "Système";

  return (
    <header
      data-tauri-drag-region
      className="h-10 shrink-0 flex items-center justify-between px-3 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] select-none"
    >
      <div className="flex items-center gap-2 min-w-0" data-tauri-drag-region>
        <button
          type="button"
          onClick={onToggleSidebar}
          title={sidebarCollapsed ? "Afficher l'arborescence (Ctrl+B)" : "Masquer l'arborescence (Ctrl+B)"}
          className="motion-fast h-7 w-7 rounded-md inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer shrink-0"
        >
          {sidebarCollapsed ? (
            <PanelLeftOpen className="w-4 h-4" />
          ) : (
            <PanelLeftClose className="w-4 h-4" />
          )}
        </button>
        <div className="flex items-center gap-2 pointer-events-none">
          <img
            src={malvisionLogo}
            alt="Malvision"
            className="w-5 h-5 rounded object-contain"
          />
          <span className="text-[13px] font-semibold tracking-tight text-[var(--text-primary)]">
            Malvision
          </span>
          <span className="font-mono-code text-[10px] px-1.5 py-0.5 rounded bg-[var(--accent-soft)] text-[var(--accent-hover)] font-semibold">
            2.0
          </span>
        </div>

        <div className="hidden lg:flex items-center gap-1 ml-1">
          {vaults.map((v) => {
            const locked = v.status === "locked";
            const Icon = v.kind === "shared" ? Users : User;
            return (
              <button
                key={v.id}
                type="button"
                onClick={() => onClickVault(v)}
                title={`${v.name} (${v.kind === "shared" ? "Partagé" : "Perso"}) — ${v.status}`}
                className={`motion-fast inline-flex items-center gap-1.5 h-6 px-2 rounded-full text-[11px] font-medium border cursor-pointer ${
                  locked
                    ? "bg-amber-500/10 border-amber-500/30 text-amber-400 hover:bg-amber-500/20"
                    : "bg-[var(--bg-surface)] border-[var(--border-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:border-[var(--border-strong)]"
                }`}
              >
                <Icon className="w-3 h-3 shrink-0" />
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
        className="motion-fast flex items-center justify-between w-80 max-w-[38vw] h-7 px-2.5 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] hover:border-[var(--border-strong)] text-xs text-[var(--text-muted)] hover:text-[var(--text-secondary)] cursor-pointer"
      >
        <span className="flex items-center gap-2 truncate">
          <Search className="w-3.5 h-3.5 shrink-0" />
          <span className="truncate">Rechercher, lancer ou exécuter…</span>
        </span>
        <span className="flex items-center gap-0.5 shrink-0">
          <kbd>Ctrl</kbd>
          <kbd>K</kbd>
        </span>
      </button>

      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={onToggleDensity}
          title={
            density === "comfortable"
              ? "Densité : Confort (cliquer pour Cockpit)"
              : "Densité : Cockpit (cliquer pour Confort)"
          }
          className="motion-fast h-7 px-2 rounded-md inline-flex items-center gap-1.5 text-[11px] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          {density === "comfortable" ? (
            <LayoutGrid className="w-3.5 h-3.5" />
          ) : (
            <Rows3 className="w-3.5 h-3.5" />
          )}
          <span className="hidden xl:inline">
            {density === "comfortable" ? "Confort" : "Cockpit"}
          </span>
        </button>

        <button
          type="button"
          onClick={onCycleTheme}
          title={`Thème : ${themeLabel}`}
          className="motion-fast h-7 w-7 rounded-md inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <ThemeIcon className="w-3.5 h-3.5" />
        </button>

        <button
          type="button"
          onClick={onOpenSettings}
          title="Paramètres (Ctrl+,)"
          className="motion-fast h-7 w-7 rounded-md inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <Settings className="w-3.5 h-3.5" />
        </button>

        <div className="w-px h-4 bg-[var(--border-subtle)] mx-1" />

        <button
          type="button"
          onClick={() => void appWindow.minimize()}
          aria-label="Réduire"
          className="motion-fast h-7 w-8 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <Minus className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={() => void appWindow.toggleMaximize()}
          aria-label={maximized ? "Restaurer" : "Agrandir"}
          className="motion-fast h-7 w-8 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          {maximized ? <Copy className="w-3 h-3" /> : <Square className="w-3 h-3" />}
        </button>
        <button
          type="button"
          onClick={() => void appWindow.close()}
          aria-label="Fermer"
          className="motion-fast h-7 w-8 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-rose-600 cursor-pointer"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </header>
  );
}
