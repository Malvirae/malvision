import type { ButtonHTMLAttributes, ReactNode } from "react";

type Variant = "primary" | "secondary" | "ghost" | "danger";
type Size = "xs" | "sm" | "md";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: Size;
  icon?: ReactNode;
}

const VARIANT_CLASSES: Record<Variant, string> = {
  primary: "btn-primary-glass",
  secondary: "btn-secondary-glass",
  ghost: "btn-ghost-glass",
  danger:
    "bg-rose-500/18 hover:bg-rose-500/28 text-rose-400 border border-rose-500/35 shadow-[inset_0_1px_0_rgba(255,255,255,0.12)] active:scale-[0.96]",
};

const SIZE_CLASSES: Record<Size, string> = {
  xs: "min-h-6 px-2.5 py-0.5 text-[11px] gap-1 rounded-full whitespace-nowrap",
  sm: "min-h-7 px-3 py-1 text-xs gap-1.5 rounded-full whitespace-nowrap",
  md: "min-h-8 px-3.5 py-1 text-[13px] gap-2 rounded-xl whitespace-nowrap",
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
