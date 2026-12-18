import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, X } from "lucide-react";
import malvisionLogo from "../assets/malvision-logo.png";

interface InstallerTitlebarProps {
  title: string;
  version: string;
  busy: boolean;
}

export function InstallerTitlebar({ title, version, busy }: InstallerTitlebarProps) {
  const win = getCurrentWindow();

  return (
    <header
      data-tauri-drag-region
      className="relative z-20 h-11 shrink-0 flex items-center justify-between px-4 select-none"
    >
      <div className="flex items-center gap-2 pointer-events-none">
        <img src={malvisionLogo} alt="Malvision" className="w-4.5 h-4.5 object-contain" />
        <span className="text-[12.5px] font-semibold tracking-tight text-[var(--text-primary)]">
          {title}
        </span>
        <span className="font-mono-code text-[10px] px-2 py-0.5 rounded-full bg-[var(--accent-soft)] text-[var(--accent-hover)] border border-[var(--accent-ring)]/60 font-semibold">
          v{version}
        </span>
      </div>

      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={() => void win.minimize()}
          aria-label="Réduire"
          className="h-7 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-white/10 cursor-pointer transition-colors"
        >
          <Minus className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => void win.close()}
          aria-label="Fermer"
          className="h-7 w-7 rounded-full inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-rose-600 disabled:opacity-35 disabled:cursor-not-allowed cursor-pointer transition-colors"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </header>
  );
}
