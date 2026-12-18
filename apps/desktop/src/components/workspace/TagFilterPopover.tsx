import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { ChevronDown, Hash } from "lucide-react";

export interface TagCountItem {
  name: string;
  count: number;
}

interface TagFilterPopoverProps {
  tagCounts: TagCountItem[];
  selectedTag: string | null;
  onSelectTag: (tag: string | null) => void;
}

export function TagFilterPopover({
  tagCounts,
  selectedTag,
  onSelectTag,
}: TagFilterPopoverProps) {
  const [open, setOpen] = useState(false);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ top: number; left: number }>({ top: 0, left: 0 });

  const updatePosition = useCallback(() => {
    const btn = buttonRef.current;
    const menu = menuRef.current;
    if (!btn) return;
    const btnRect = btn.getBoundingClientRect();
    const menuW = menu?.getBoundingClientRect().width || 224;
    const menuH = menu?.getBoundingClientRect().height || 200;
    const pad = 8;
    let top = btnRect.bottom + 8;
    if (top + menuH > window.innerHeight - pad && btnRect.top - menuH - 8 >= pad) {
      top = btnRect.top - menuH - 8;
    } else {
      top = Math.min(top, Math.max(pad, window.innerHeight - menuH - pad));
    }
    const left = Math.min(
      Math.max(pad, btnRect.right - menuW),
      Math.max(pad, window.innerWidth - menuW - pad),
    );
    setPos({ top, left });
  }, []);

  useLayoutEffect(() => {
    if (open) updatePosition();
  }, [open, tagCounts.length, updatePosition]);

  useEffect(() => {
    if (!open) return;
    const onDown = (ev: MouseEvent) => {
      const target = ev.target as Node;
      if (buttonRef.current?.contains(target) || menuRef.current?.contains(target)) {
        return;
      }
      setOpen(false);
    };
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === "Escape") setOpen(false);
    };
    const onResize = () => updatePosition();
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey);
    window.addEventListener("resize", onResize);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", onResize);
    };
  }, [open, updatePosition]);

  if (tagCounts.length === 0) return null;

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        onClick={() => setOpen((v) => !v)}
        title="Filtrer par tag"
        className={`motion-fast px-2.5 py-1 rounded-full text-[10.5px] font-medium cursor-pointer border inline-flex items-center gap-1 whitespace-nowrap shrink-0 ${
          selectedTag
            ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)] shadow-[0_0_12px_rgba(99,102,241,0.22)]"
            : "border-[var(--border-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]"
        }`}
      >
        <Hash className="w-3 h-3 shrink-0" />
        <span>{selectedTag ?? "Tags"}</span>
        <ChevronDown
          className={`w-3 h-3 opacity-70 transition-transform duration-150 ${
            open ? "rotate-180" : ""
          }`}
        />
      </button>

      {open &&
        createPortal(
          <div
            ref={menuRef}
            style={{ position: "fixed", top: pos.top, left: pos.left }}
            className="lg-menu glass-modal-in z-[9999] w-56 max-h-64 overflow-y-auto rounded-2xl p-1.5 flex flex-col gap-0.5 backdrop-blur-2xl"
          >
            {selectedTag && (
              <button
                type="button"
                onClick={() => {
                  onSelectTag(null);
                  setOpen(false);
                }}
                className="motion-fast w-full px-2.5 py-1.5 rounded-xl text-left text-[11px] text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
              >
                Tous les tags
              </button>
            )}
            {tagCounts.map((t) => {
              const active = selectedTag?.toLowerCase() === t.name.toLowerCase();
              return (
                <button
                  key={t.name}
                  type="button"
                  onClick={() => {
                    onSelectTag(active ? null : t.name);
                    setOpen(false);
                  }}
                  className={`motion-fast w-full px-2.5 py-1.5 rounded-xl text-left text-[11px] flex items-center justify-between gap-2 cursor-pointer ${
                    active
                      ? "bg-[var(--accent-soft)] text-[var(--accent-hover)] font-medium"
                      : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]"
                  }`}
                >
                  <span className="truncate">#{t.name}</span>
                  <span className="font-mono-code text-[10px] opacity-75 shrink-0">{t.count}</span>
                </button>
              );
            })}
          </div>,
          document.body,
        )}
    </>
  );
}
