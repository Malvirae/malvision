import { useLayoutEffect, useState, type RefObject } from "react";

interface ViewportPos {
  left: number;
  top: number;
}

const PAD = 8;

export function useViewportMenuPosition(
  open: boolean,
  anchorX: number,
  anchorY: number,
  menuRef: RefObject<HTMLDivElement | null>,
): ViewportPos {
  const [pos, setPos] = useState<ViewportPos>({ left: anchorX, top: anchorY });

  useLayoutEffect(() => {
    if (!open) return;
    const el = menuRef.current;
    if (!el) {
      setPos({ left: Math.max(PAD, anchorX), top: Math.max(PAD, anchorY) });
      return;
    }
    const rect = el.getBoundingClientRect();
    const maxLeft = Math.max(PAD, window.innerWidth - rect.width - PAD);
    const maxTop = Math.max(PAD, window.innerHeight - rect.height - PAD);
    setPos({
      left: Math.min(Math.max(PAD, anchorX), maxLeft),
      top: Math.min(Math.max(PAD, anchorY), maxTop),
    });
  }, [open, anchorX, anchorY, menuRef]);

  return pos;
}
