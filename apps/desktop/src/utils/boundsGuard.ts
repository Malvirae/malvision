export interface RectLike {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface IntBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface SyncedBoundsState extends IntBounds {
  visible: boolean;
  windowLabel: string;
}

/**
 * Measures and integer-rounds a DOM rect for native Win32/WebView2 child positioning.
 * Returns null if the container is too small to host a native surface.
 */
export function measureRoundedBounds(
  rect: RectLike,
  scale = 1,
  minSize = 100,
): IntBounds | null {
  if (rect.width < 50 || rect.height < 50) return null;
  const factor = Number.isFinite(scale) && scale > 0 ? scale : 1;
  return {
    x: Math.round(rect.left * factor),
    y: Math.round(rect.top * factor),
    width: Math.max(minSize, Math.round(rect.width * factor)),
    height: Math.max(minSize, Math.round(rect.height * factor)),
  };
}

/**
 * Strict integer deduplication guard before invoking native `set_bounds` IPC.
 */
export function shouldSyncBounds(
  prev: SyncedBoundsState | null,
  next: SyncedBoundsState,
): boolean {
  if (!prev) {
    return next.visible;
  }
  if (prev.windowLabel !== next.windowLabel || prev.visible !== next.visible) {
    return true;
  }
  if (!next.visible) {
    return false;
  }
  return (
    prev.x !== next.x ||
    prev.y !== next.y ||
    prev.width !== next.width ||
    prev.height !== next.height
  );
}

/**
 * Deterministic key representing which native sessions should be visible in a window.
 */
export function makeVisibleSessionsKey(
  obscured: boolean,
  ids: readonly string[],
): string {
  if (obscured) return "obscured";
  if (ids.length === 0) return "";
  return ids.slice().sort().join(",");
}
