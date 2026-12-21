import { useCallback, useLayoutEffect, useRef, useState, type ReactNode } from "react";

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
  icon?: ReactNode;
  count?: number;
  title?: string;
}

export function SegmentedControl<T extends string>({
  value,
  options,
  onChange,
  size = "sm",
  fullWidth = false,
  className = "",
}: {
  value: T;
  options: SegmentOption<T>[];
  onChange: (next: T) => void;
  size?: "xs" | "sm";
  fullWidth?: boolean;
  className?: string;
}) {
  const containerRef = useRef<HTMLDivElement>(null);
  const btnRefs = useRef<Map<string, HTMLButtonElement>>(new Map());
  const [pill, setPill] = useState<{ left: number; width: number; ready: boolean }>({
    left: 0,
    width: 0,
    ready: false,
  });

  const measure = useCallback(() => {
    const container = containerRef.current;
    const activeBtn = btnRefs.current.get(value);
    if (!container || !activeBtn) return;
    const nextLeft = activeBtn.offsetLeft;
    const nextWidth = activeBtn.offsetWidth;
    setPill((prev) =>
      prev.ready && prev.left === nextLeft && prev.width === nextWidth
        ? prev
        : { left: nextLeft, width: nextWidth, ready: true },
    );
  }, [value]);

  useLayoutEffect(() => {
    measure();
    const container = containerRef.current;
    if (!container) return;
    const ro = new ResizeObserver(measure);
    ro.observe(container);
    return () => ro.disconnect();
  }, [measure, options.length]);

  const padCls = size === "xs" ? "px-2.5 py-1 text-[10.5px]" : "px-3 py-1 text-[11px]";

  return (
    <div
      ref={containerRef}
      className={`relative inline-flex items-center rounded-full glass-input p-0.5 gap-0.5 ${
        fullWidth ? "w-full" : ""
      } ${className}`}
    >
      {pill.ready && (
        <span
          aria-hidden
          style={{
            transform: `translateX(${pill.left - 2}px)`,
            width: `${pill.width}px`,
            background: "var(--lg-pill-slider-bg)",
            boxShadow: "var(--lg-pill-slider-shadow)",
            transition:
              "transform 320ms cubic-bezier(0.34, 1.45, 0.64, 1), width 320ms cubic-bezier(0.34, 1.45, 0.64, 1)",
          }}
          className="absolute top-0.5 bottom-0.5 left-0.5 rounded-full border border-[var(--glass-highlight)] pointer-events-none"
        />
      )}

      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            ref={(el) => {
              if (el) btnRefs.current.set(opt.value, el);
              else btnRefs.current.delete(opt.value);
            }}
            type="button"
            title={opt.title}
            onClick={() => onChange(opt.value)}
            className={`relative z-10 inline-flex items-center justify-center gap-1.5 rounded-full font-medium cursor-pointer whitespace-nowrap min-w-0 transition-colors duration-150 ${
              fullWidth ? "flex-1" : ""
            } ${padCls} ${
              active
                ? "text-[var(--text-primary)]"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            {opt.icon}
            <span className="truncate">{opt.label}</span>
            {typeof opt.count === "number" && (
              <span
                className={`font-mono-code text-[10px] ${
                  active ? "text-[var(--accent-hover)]" : "text-[var(--text-muted)]"
                }`}
              >
                {opt.count}
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
