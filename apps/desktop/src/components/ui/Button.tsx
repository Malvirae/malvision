import type { ButtonHTMLAttributes, ReactNode } from "react";

type Variant = "primary" | "secondary" | "ghost" | "danger";
type Size = "xs" | "sm" | "md";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: Size;
  icon?: ReactNode;
}

const VARIANT_CLASSES: Record<Variant, string> = {
  primary:
    "bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white border border-transparent shadow-sm",
  secondary:
    "bg-[var(--bg-surface)] hover:bg-[var(--bg-surface-hover)] text-[var(--text-primary)] border border-[var(--border-strong)]",
  ghost:
    "bg-transparent hover:bg-[var(--bg-surface-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] border border-transparent",
  danger:
    "bg-rose-500/15 hover:bg-rose-500/25 text-rose-400 border border-rose-500/30",
};

const SIZE_CLASSES: Record<Size, string> = {
  xs: "min-h-6 px-2 py-0.5 text-[11px] gap-1 rounded whitespace-nowrap",
  sm: "min-h-7 px-2.5 py-1 text-xs gap-1.5 rounded-md whitespace-nowrap",
  md: "min-h-8 px-3 py-1 text-[13px] gap-2 rounded-md whitespace-nowrap",
};

export function Button({
  variant = "secondary",
  size = "sm",
  icon,
  children,
  className = "",
  ...rest
}: ButtonProps) {
  return (
    <button
      {...rest}
      className={`motion-fast inline-flex items-center justify-center font-medium cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-ring)] ${VARIANT_CLASSES[variant]} ${SIZE_CLASSES[size]} ${className}`}
    >
      {icon}
      {children}
    </button>
  );
}
