export const PROBE_BATCH_INTERVAL_MS = 500;

export interface ProbeResultLike {
  connection_id: string;
  state: string;
  latency_ms: number | null;
  checked_at: string;
  detail: string | null;
}

export function hasProbeResultChanged<T extends ProbeResultLike>(
  prev: T | undefined,
  next: T,
): boolean {
  if (!prev) return true;
  return (
    prev.state !== next.state ||
    prev.latency_ms !== next.latency_ms ||
    prev.detail !== next.detail
  );
}

/**
 * Returns the exact same Map reference when no host probe status changed,
 * preventing unnecessary React re-renders across Sidebar, CockpitTable and cards.
 */
export function mergeProbeStatuses<T extends ProbeResultLike>(
  prev: Map<string, T>,
  updates: readonly T[],
): Map<string, T> {
  if (updates.length === 0) return prev;
  let next: Map<string, T> | null = null;
  for (const item of updates) {
    const existing = prev.get(item.connection_id);
    if (!hasProbeResultChanged(existing, item)) continue;
    if (!next) {
      next = new Map(prev);
    }
    next.set(item.connection_id, item);
  }
  return next ?? prev;
}

export interface ProbeBatcher<T extends ProbeResultLike> {
  push: (items: readonly T[]) => void;
  flushNow: () => void;
  dispose: () => void;
}

/**
 * Coalesces bursts of UP/DOWN probe events into at most one flush every `intervalMs` ms.
 */
export function createProbeBatcher<T extends ProbeResultLike>(
  onFlush: (batch: T[]) => void,
  intervalMs = PROBE_BATCH_INTERVAL_MS,
): ProbeBatcher<T> {
  const pending = new Map<string, T>();
  let timer: ReturnType<typeof setTimeout> | null = null;

  const flushNow = () => {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
    if (pending.size === 0) return;
    const batch = Array.from(pending.values());
    pending.clear();
    onFlush(batch);
  };

  const push = (items: readonly T[]) => {
    if (items.length === 0) return;
    for (const item of items) {
      pending.set(item.connection_id, item);
    }
    if (timer === null) {
      timer = setTimeout(flushNow, intervalMs);
    }
  };

  const dispose = () => {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
    pending.clear();
  };

  return { push, flushNow, dispose };
}
