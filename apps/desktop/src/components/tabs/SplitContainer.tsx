import { useRef, type ReactNode } from "react";
import type { LayoutMode } from "../../hooks/useWorkspaceTabs";

interface SplitContainerProps {
  layoutMode: LayoutMode;
  splitRatio: number;
  focusedPaneIndex: 0 | 1;
  onRatioChange: (ratio: number) => void;
  onFocusPane: (paneIndex: 0 | 1) => void;
  primaryPane: ReactNode;
  secondaryPane: ReactNode;
}

export function SplitContainer({
  layoutMode,
  splitRatio,
  focusedPaneIndex,
  onRatioChange,
  onFocusPane,
  primaryPane,
  secondaryPane,
}: SplitContainerProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const draggingRef = useRef(false);

  if (layoutMode === "single") {
    return <div className="flex-1 min-w-0 min-h-0 flex flex-col">{primaryPane}</div>;
  }

  const isHorizontal = layoutMode === "split-horizontal";

  const startResize = () => {
    draggingRef.current = true;
    const onMove = (e: MouseEvent) => {
      if (!draggingRef.current || !containerRef.current) return;
      const rect = containerRef.current.getBoundingClientRect();
      const raw = isHorizontal
        ? (e.clientX - rect.left) / Math.max(1, rect.width)
        : (e.clientY - rect.top) / Math.max(1, rect.height);
      onRatioChange(Math.max(0.25, Math.min(0.75, raw)));
    };
    const onUp = () => {
      draggingRef.current = false;
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      requestAnimationFrame(() => window.dispatchEvent(new Event("resize")));
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const firstBasis = `${Math.round(splitRatio * 1000) / 10}%`;

  return (
    <div
      ref={containerRef}
      className={`flex-1 min-w-0 min-h-0 flex ${isHorizontal ? "flex-row" : "flex-col"}`}
    >
      <div
        onMouseDown={() => onFocusPane(0)}
        style={{ flexBasis: firstBasis }}
        className={`min-w-0 min-h-0 shrink-0 flex flex-col border ${
          focusedPaneIndex === 0 ? "border-[var(--accent-ring)]" : "border-transparent"
        }`}
      >
        {primaryPane}
      </div>

      <div
        onMouseDown={startResize}
        onDoubleClick={() => {
          onRatioChange(0.5);
          requestAnimationFrame(() => window.dispatchEvent(new Event("resize")));
        }}
        title="Glisser pour redimensionner — Double-clic pour 50/50"
        className={`shrink-0 bg-[var(--border-subtle)] hover:bg-[var(--accent)] transition-colors ${
          isHorizontal ? "w-1 cursor-col-resize h-full" : "h-1 cursor-row-resize w-full"
        }`}
      />

      <div
        onMouseDown={() => onFocusPane(1)}
        className={`flex-1 min-w-0 min-h-0 flex flex-col border ${
          focusedPaneIndex === 1 ? "border-[var(--accent-ring)]" : "border-transparent"
        }`}
      >
        {secondaryPane}
      </div>
    </div>
  );
}
