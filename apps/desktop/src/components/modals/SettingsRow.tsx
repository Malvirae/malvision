import type { ReactNode } from "react";

interface SettingsRowProps {
  title: string;
  description?: string;
  disabled?: boolean;
  children: ReactNode;
}

export function SettingsRow({
  title,
  description,
  disabled = false,
  children,
}: SettingsRowProps) {
  return (
    <div
      className={`py-3 border-b border-[var(--border-subtle)] last:border-b-0 flex items-center justify-between gap-4 ${
        disabled ? "opacity-55" : ""
      }`}
    >
      <div className="min-w-0 flex-1">
        <div className="text-xs font-medium text-[var(--text-primary)]">{title}</div>
        {description && (
          <p className="text-[11px] text-[var(--text-muted)] mt-0.5 leading-snug">
            {description}
          </p>
        )}
      </div>
      <div className="shrink-0 flex items-center">{children}</div>
    </div>
  );
}
