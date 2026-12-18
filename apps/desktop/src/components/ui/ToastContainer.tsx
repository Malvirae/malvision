import { AlertTriangle, CheckCircle2, Info, X, XCircle } from "lucide-react";
import type { ToastItem, ToastTone } from "../../hooks/useToasts";

const TONE_ICON: Record<ToastTone, typeof Info> = {
  info: Info,
  success: CheckCircle2,
  warning: AlertTriangle,
  error: XCircle,
};

const TONE_COLOR: Record<ToastTone, string> = {
  info: "text-[var(--accent-hover)]",
  success: "text-emerald-400",
  warning: "text-amber-400",
  error: "text-rose-400",
};

export function ToastContainer({
  toasts,
  onDismiss,
}: {
  toasts: ToastItem[];
  onDismiss: (id: string) => void;
}) {
  if (toasts.length === 0) return null;

  return (
    <div className="fixed bottom-9 right-4 z-[70] flex flex-col gap-2 w-80 pointer-events-none">
      {toasts.map((toast) => {
        const Icon = TONE_ICON[toast.tone];
        return (
          <div
            key={toast.id}
            className="animate-modal-in pointer-events-auto flex items-start gap-2.5 rounded-lg bg-[var(--bg-elevated)] border border-[var(--border-strong)] px-3.5 py-2.5"
            style={{ boxShadow: "var(--shadow-popover)" }}
          >
            <Icon className={`w-4 h-4 mt-0.5 shrink-0 ${TONE_COLOR[toast.tone]}`} />
            <div className="flex-1 min-w-0">
              <div className="text-xs font-medium text-[var(--text-primary)]">{toast.title}</div>
              {toast.detail && (
                <div className="text-[11px] text-[var(--text-secondary)] mt-0.5 break-words">
                  {toast.detail}
                </div>
              )}
              {toast.action && (
                <button
                  type="button"
                  onClick={() => {
                    toast.action?.onClick();
                    onDismiss(toast.id);
                  }}
                  className="mt-1.5 h-6 px-2.5 rounded bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[11px] font-medium cursor-pointer"
                >
                  {toast.action.label}
                </button>
              )}
            </div>
            <button
              type="button"
              onClick={() => onDismiss(toast.id)}
              className="text-[var(--text-muted)] hover:text-[var(--text-primary)] cursor-pointer"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        );
      })}
    </div>
  );
}
