import { useEffect, useRef, useState } from "react";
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
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDown = (ev: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(ev.target as Node)) {
        setOpen(false);
      }
    };
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === "Escape") setOpen(false);
    };
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey);
    };
  }, [open]);

  if (tagCounts.length === 0) return null;

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        title="Filtrer par tag"
        className={`motion-fast px-2.5 py-1 rounded-full text-[10.5px] font-medium cursor-pointer border inline-flex items-center gap-1 ${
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

      {open && (
        <div className="lg-menu glass-modal-in absolute right-0 top-full mt-1.5 z-40 w-52 max-h-64 overflow-y-auto rounded-2xl p-1.5 flex flex-col gap-0.5">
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
        </div>
      )}
    </div>
  );
}
