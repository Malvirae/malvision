import { useCallback, useEffect, useRef, useState } from "react";
import { Star } from "lucide-react";
import type { QuickScopeFilter } from "../../lib/tree";
import type { VaultSummary } from "../../types/models";

interface SidebarScopeBarProps {
  scope: QuickScopeFilter;
  vaults: VaultSummary[];
  onChange: (next: QuickScopeFilter) => void;
}

export function SidebarScopeBar({ scope, vaults, onChange }: SidebarScopeBarProps) {
  const railRef = useRef<HTMLDivElement>(null);
  const [canScrollLeft, setCanScrollLeft] = useState(false);
  const [canScrollRight, setCanScrollRight] = useState(false);

  const unlockedVaults = vaults.filter((v) => v.status === "unlocked");
  const visibleVaults = unlockedVaults.length > 0 ? unlockedVaults : vaults;

  const updateScrollFade = useCallback(() => {
    const el = railRef.current;
    if (!el) return;
    setCanScrollLeft(el.scrollLeft > 1);
    setCanScrollRight(el.scrollLeft + el.clientWidth < el.scrollWidth - 1);
  }, []);

  useEffect(() => {
    const el = railRef.current;
    if (!el) return;
    updateScrollFade();

    const onScroll = () => updateScrollFade();
    const onWheel = (ev: WheelEvent) => {
      if (Math.abs(ev.deltaY) > 0 && el.scrollWidth > el.clientWidth) {
        ev.preventDefault();
        el.scrollLeft += ev.deltaY;
      }
    };
    const ro = new ResizeObserver(updateScrollFade);
    ro.observe(el);
    el.addEventListener("scroll", onScroll, { passive: true });
    el.addEventListener("wheel", onWheel, { passive: false });

    return () => {
      ro.disconnect();
      el.removeEventListener("scroll", onScroll);
      el.removeEventListener("wheel", onWheel);
    };
  }, [updateScrollFade, visibleVaults]);

  const maskImage =
    canScrollLeft && canScrollRight
      ? "linear-gradient(to right, transparent, black 14px, black calc(100% - 14px), transparent)"
      : canScrollRight
        ? "linear-gradient(to right, black calc(100% - 16px), transparent)"
        : canScrollLeft
          ? "linear-gradient(to right, transparent, black 16px)"
          : undefined;

  const activePillCls =
    "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)] shadow-[inset_0_1px_0_var(--glass-highlight)]";
  const idlePillCls =
    "border-[var(--border-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]";

  return (
    <div className="flex flex-nowrap items-center gap-1 h-8">
      <button
        type="button"
        onClick={() => onChange("all")}
        className={`motion-fast h-7 px-2.5 rounded-full text-xs font-medium border inline-flex items-center leading-none whitespace-nowrap shrink-0 cursor-pointer ${
          scope === "all" ? activePillCls : idlePillCls
        }`}
      >
        Tous
      </button>

      <button
        type="button"
        onClick={() => onChange(scope === "favorites" ? "all" : "favorites")}
        title="Favoris"
        aria-label="Filtrer par favoris"
        className={`motion-fast h-7 w-7 rounded-full border inline-flex items-center justify-center shrink-0 cursor-pointer ${
          scope === "favorites"
            ? "bg-amber-500/18 border-amber-400/45 text-amber-400 shadow-[inset_0_1px_0_var(--glass-highlight)]"
            : idlePillCls
        }`}
      >
        <Star
          className={`w-3.5 h-3.5 ${scope === "favorites" ? "fill-amber-400 text-amber-400" : ""}`}
        />
      </button>

      <div
        ref={railRef}
        style={{ maskImage, WebkitMaskImage: maskImage }}
        className="flex-1 min-w-0 flex flex-nowrap items-center gap-1 overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
      >
        {visibleVaults.map((v) => {
          const val: QuickScopeFilter = `vault:${v.id}`;
          const active = scope === val;
          return (
            <button
              key={v.id}
              type="button"
              title={v.name}
              onClick={() => onChange(active ? "all" : val)}
              className={`motion-fast h-7 px-2.5 rounded-full text-xs font-medium border inline-flex items-center leading-none whitespace-nowrap shrink-0 cursor-pointer ${
                active ? activePillCls : idlePillCls
              }`}
            >
              {v.name}
            </button>
          );
        })}
      </div>
    </div>
  );
}
