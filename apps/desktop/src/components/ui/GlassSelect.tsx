import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Check, ChevronDown } from "lucide-react";

export interface GlassSelectOption {
  value: string;
  label: string;
  disabled?: boolean;
}

export interface GlassSelectProps {
  value: string;
  options: GlassSelectOption[];
  onChange: (value: string) => void;
  placeholder?: string;
  disabled?: boolean;
  size?: "xs" | "sm";
  align?: "start" | "end";
  minMenuWidth?: number;
  maxMenuWidth?: number;
  roundedFull?: boolean;
  mono?: boolean;
  title?: string;
  ariaLabel?: string;
  className?: string;
}

interface MenuCoords {
  left: number;
  top?: number;
  bottom?: number;
  width: number;
  maxHeight: number;
}

export function GlassSelect({
  value,
  options,
  onChange,
  placeholder = "Sélectionner…",
  disabled = false,
  size = "sm",
  align = "start",
  minMenuWidth,
  maxMenuWidth,
  roundedFull = false,
  mono = false,
  title,
  ariaLabel,
  className = "",
}: GlassSelectProps) {
  const [open, setOpen] = useState(false);
  const [highlighted, setHighlighted] = useState(-1);
  const [coords, setCoords] = useState<MenuCoords | null>(null);

  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const optionRefs = useRef<(HTMLButtonElement | null)[]>([]);

  const selected = useMemo(
    () => options.find((opt) => opt.value === value) ?? null,
    [options, value],
  );

  const findNextEnabled = useCallback(
    (start: number, step: 1 | -1) => {
      const len = options.length;
      if (len === 0) return -1;
      for (let i = 1; i <= len; i += 1) {
        const idx = (start + step * i + len * 2) % len;
        if (!options[idx]?.disabled) return idx;
      }
      return -1;
    },
    [options],
  );

  const updateCoords = useCallback(() => {
    const el = triggerRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const pad = 8;
    const capWidth = maxMenuWidth ?? 360;
    const width = Math.min(capWidth, vw - pad * 2, Math.max(rect.width, minMenuWidth ?? rect.width));
    const rawLeft = align === "end" ? rect.right - width : rect.left;
    const left = Math.max(pad, Math.min(rawLeft, vw - width - pad));

    const spaceBelow = vh - rect.bottom - pad;
    const spaceAbove = rect.top - pad;
    const estimated = Math.min(240, options.length * 30 + 10);
    const openUp = spaceBelow < Math.min(estimated, 160) && spaceAbove > spaceBelow;

    if (openUp) {
      setCoords({
        left,
        bottom: vh - rect.top + 4,
        width,
        maxHeight: Math.max(96, Math.min(240, spaceAbove - 4)),
      });
    } else {
      setCoords({
        left,
        top: rect.bottom + 4,
        width,
        maxHeight: Math.max(96, Math.min(240, spaceBelow - 4)),
      });
    }
  }, [align, maxMenuWidth, minMenuWidth, options.length]);

  useLayoutEffect(() => {
    if (!open) return;
    updateCoords();
    const curIdx = options.findIndex((o) => o.value === value && !o.disabled);
    setHighlighted(curIdx >= 0 ? curIdx : findNextEnabled(-1, 1));
  }, [findNextEnabled, open, options, updateCoords, value]);

  useEffect(() => {
    if (!open) return;
    const onMouseDown = (ev: MouseEvent) => {
      const target = ev.target as Node;
      if (triggerRef.current?.contains(target) || menuRef.current?.contains(target)) return;
      setOpen(false);
    };
    const onScroll = (ev: Event) => {
      if (menuRef.current?.contains(ev.target as Node)) return;
      setOpen(false);
    };
    const onResize = () => updateCoords();
    document.addEventListener("mousedown", onMouseDown);
    window.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", onResize);
    return () => {
      document.removeEventListener("mousedown", onMouseDown);
      window.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", onResize);
    };
  }, [open, updateCoords]);

  useEffect(() => {
    if (!open || highlighted < 0) return;
    optionRefs.current[highlighted]?.scrollIntoView({ block: "nearest" });
  }, [highlighted, open]);

  const selectIndex = (idx: number) => {
    const opt = options[idx];
    if (!opt || opt.disabled) return;
    onChange(opt.value);
    setOpen(false);
    triggerRef.current?.focus();
  };

  const handleKeyDown = (ev: React.KeyboardEvent<HTMLButtonElement>) => {
    if (disabled) return;
    if (!open) {
      if (ev.key === "ArrowDown" || ev.key === "ArrowUp" || ev.key === "Enter" || ev.key === " ") {
        ev.preventDefault();
        setOpen(true);
      }
      return;
    }
    if (ev.key === "Escape" || ev.key === "Tab") {
      setOpen(false);
      if (ev.key === "Escape") {
        ev.preventDefault();
        ev.stopPropagation();
        triggerRef.current?.focus();
      }
      return;
    }
    if (ev.key === "ArrowDown") {
      ev.preventDefault();
      setHighlighted((prev) => findNextEnabled(prev < 0 ? -1 : prev, 1));
    } else if (ev.key === "ArrowUp") {
      ev.preventDefault();
      setHighlighted((prev) => findNextEnabled(prev < 0 ? 0 : prev, -1));
    } else if (ev.key === "Enter" || ev.key === " ") {
      ev.preventDefault();
      if (highlighted >= 0) selectIndex(highlighted);
    }
  };

  const heightCls = size === "xs" ? "h-7 px-2.5 text-[11px]" : "h-8 px-2.5 text-xs";
  const radiusCls = roundedFull ? "rounded-full" : "rounded-xl";
  const fontCls = mono ? "font-mono-code" : "";

  return (
    <>
      <button
        ref={triggerRef}
        type="button"
        role="combobox"
        aria-expanded={open}
        aria-haspopup="listbox"
        aria-label={ariaLabel ?? title}
        title={title}
        disabled={disabled}
        onClick={() => !disabled && setOpen((v) => !v)}
        onKeyDown={handleKeyDown}
        className={`motion-fast glass-input inline-flex items-center justify-between gap-1.5 whitespace-nowrap focus:outline-none focus:border-[var(--accent)] disabled:opacity-50 disabled:cursor-not-allowed cursor-pointer ${heightCls} ${radiusCls} ${fontCls} ${
          selected ? "text-[var(--text-primary)]" : "text-[var(--text-muted)]"
        } ${className}`}
      >
        <span className="truncate">{selected?.label ?? placeholder}</span>
        <ChevronDown
          className={`w-3.5 h-3.5 shrink-0 text-[var(--text-muted)] transition-transform duration-150 ${
            open ? "rotate-180" : ""
          }`}
        />
      </button>

      {open &&
        coords &&
        createPortal(
          <div
            ref={menuRef}
            role="listbox"
            style={{
              position: "fixed",
              left: coords.left,
              top: coords.top,
              bottom: coords.bottom,
              width: coords.width,
              maxHeight: coords.maxHeight,
              zIndex: 9999,
            }}
            onMouseDown={(e) => e.stopPropagation()}
            className="lg-modal rounded-xl p-1 overflow-y-auto shadow-2xl border border-[var(--border-strong)]"
          >
            {options.length === 0 ? (
              <div className="px-2.5 py-2 text-[11px] text-[var(--text-muted)] text-center">
                Aucune option
              </div>
            ) : (
              options.map((opt, idx) => {
                const isSelected = opt.value === value;
                const isHighlighted = idx === highlighted;
                return (
                  <button
                    key={`${opt.value}-${idx}`}
                    ref={(node) => {
                      optionRefs.current[idx] = node;
                    }}
                    type="button"
                    role="option"
                    aria-selected={isSelected}
                    disabled={opt.disabled}
                    onMouseEnter={() => !opt.disabled && setHighlighted(idx)}
                    onClick={() => selectIndex(idx)}
                    className={`w-full px-2.5 py-1.5 rounded-lg flex items-center justify-between gap-2 text-left text-xs transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed ${fontCls} ${
                      isSelected
                        ? "bg-[var(--accent-soft)] text-[var(--accent-hover)] font-medium"
                        : isHighlighted
                          ? "bg-[var(--lg-card-hover-bg)] text-[var(--text-primary)]"
                          : "text-[var(--text-secondary)]"
                    }`}
                  >
                    <span className="truncate">{opt.label}</span>
                    {isSelected && <Check className="w-3.5 h-3.5 shrink-0" />}
                  </button>
                );
              })
            )}
          </div>,
          document.body,
        )}
    </>
  );
}
