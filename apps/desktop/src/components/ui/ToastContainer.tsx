import type { CSSProperties } from "react";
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

const TONE_BAR: Record<ToastTone, string> = {
  info: "bg-[var(--accent)]",
  success: "bg-emerald-400",
  warning: "bg-amber-400",
  error: "bg-rose-400",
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
    <div className="fixed bottom-12 right-4 z-[70] flex flex-col gap-2.5 w-80 pointer-events-none">
      {toasts.map((toast) => {
        const Icon = TONE_ICON[toast.tone];
        return (
          <div
            key={toast.id}
            style={{ "--toast-duration": `${toast.durationMs}ms` } as CSSProperties}
            className="lg-menu toast-in pointer-events-auto relative overflow-hidden flex items-start gap-2.5 rounded-2xl px-3.5 py-3"
          >
            <Icon className={`relative z-10 w-4 h-4 mt-0.5 shrink-0 ${TONE_COLOR[toast.tone]}`} />
            <div className="relative z-10 flex-1 min-w-0 pb-0.5">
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
                  className="btn-primary-glass mt-2 h-6 px-3 rounded-full text-[11px] font-medium cursor-pointer"
                >
                  {toast.action.label}
                </button>
              )}
            </div>
            <button
              type="button"
              onClick={() => onDismiss(toast.id)}
              className="relative z-10 text-[var(--text-muted)] hover:text-[var(--text-primary)] cursor-pointer"
            >
              <X className="w-3.5 h-3.5" />
            </button>
            <span
              aria-hidden
              className={`toast-progress-bar absolute bottom-0 left-0 right-0 h-[2px] opacity-85 ${TONE_BAR[toast.tone]}`}
            />
          </div>
        );
      })}
    </div>
  );
}
