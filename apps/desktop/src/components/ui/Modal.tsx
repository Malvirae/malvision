import type { ReactNode } from "react";
import { X } from "lucide-react";

interface ModalProps {
  open: boolean;
  onClose: () => void;
  title: string;
  subtitle?: string;
  maxWidthClass?: string;
  footer?: ReactNode;
  children: ReactNode;
}

export function Modal({
  open,
  onClose,
  title,
  subtitle,
  maxWidthClass = "max-w-xl",
  footer,
  children,
}: ModalProps) {
  if (!open) return null;

  return (
    <div
      className="glass-backdrop-in fixed inset-0 z-50 flex items-center justify-center bg-black/45 backdrop-blur-md p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className={`lg-modal glass-modal-in w-full ${maxWidthClass} max-h-[88vh] flex flex-col rounded-[24px] overflow-hidden`}
      >
        <div className="relative z-10 flex items-start justify-between px-5 py-4 border-b border-[var(--border-subtle)]">
          <div>
            <h2 className="text-sm font-semibold text-[var(--text-primary)]">{title}</h2>
            {subtitle && (
              <p className="text-xs text-[var(--text-secondary)] mt-0.5">{subtitle}</p>
            )}
          </div>
          <button
            type="button"
            onClick={onClose}
            className="motion-fast p-1.5 rounded-full text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
        <div className="relative z-10 p-5 overflow-y-auto flex-1">{children}</div>
        {footer && (
          <div className="relative z-10 flex items-center justify-end gap-2 px-5 py-3.5 border-t border-[var(--border-subtle)]">
            {footer}
          </div>
        )}
      </div>
    </div>
  );
}
