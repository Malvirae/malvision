import { Component, type ErrorInfo, type ReactNode } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AlertTriangle, ArrowDownLeft, X } from "lucide-react";
import { api } from "../../lib/api";

interface DetachedErrorBoundaryProps {
  sessionId: string;
  children: ReactNode;
}

interface DetachedErrorBoundaryState {
  errorMessage: string | null;
}

export class DetachedErrorBoundary extends Component<
  DetachedErrorBoundaryProps,
  DetachedErrorBoundaryState
> {
  state: DetachedErrorBoundaryState = { errorMessage: null };

  static getDerivedStateFromError(error: unknown): DetachedErrorBoundaryState {
    return {
      errorMessage: error instanceof Error ? error.message : String(error),
    };
  }

  componentDidCatch(error: unknown, info: ErrorInfo) {
    console.error("Detached window render error:", error, info.componentStack);
  }

  private handleClose = () => {
    try {
      void getCurrentWindow()
        .close()
        .catch(() => window.close());
    } catch {
      window.close();
    }
  };

  render() {
    if (!this.state.errorMessage) {
      return this.props.children;
    }

    return (
      <div
        className="h-screen w-screen flex flex-col overflow-hidden"
        style={{ backgroundColor: "#090A0D", color: "#F3F4F6" }}
      >
        <header
          data-tauri-drag-region
          className="h-9 shrink-0 flex items-center justify-between px-3 border-b border-white/10 select-none"
          style={{ backgroundColor: "#0E1015" }}
        >
          <span className="text-xs font-semibold pointer-events-none">
            Malvision — Fenêtre détachée
          </span>
          <button
            type="button"
            onClick={this.handleClose}
            aria-label="Fermer"
            className="h-6 w-7 rounded inline-flex items-center justify-center text-zinc-400 hover:text-white hover:bg-rose-500 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </header>

        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-3">
          <div className="w-10 h-10 rounded-lg bg-rose-500/15 border border-rose-500/30 flex items-center justify-center">
            <AlertTriangle className="w-5 h-5 text-rose-400" />
          </div>
          <h2 className="text-sm font-semibold">Impossible d'afficher la session</h2>
          <p className="text-xs text-zinc-400 max-w-md break-words font-mono-code">
            {this.state.errorMessage}
          </p>
          <div className="flex items-center gap-2 mt-2">
            <button
              type="button"
              onClick={() => void api.reattachSessionToMain(this.props.sessionId)}
              className="px-3 py-1.5 rounded-md bg-indigo-500 hover:bg-indigo-600 text-white text-xs font-medium inline-flex items-center gap-1.5 cursor-pointer"
            >
              <ArrowDownLeft className="w-3.5 h-3.5" />
              Réattacher à la fenêtre principale
            </button>
            <button
              type="button"
              onClick={this.handleClose}
              className="px-3 py-1.5 rounded-md bg-white/10 hover:bg-white/15 text-xs font-medium cursor-pointer"
            >
              Fermer
            </button>
          </div>
        </div>
      </div>
    );
  }
}
