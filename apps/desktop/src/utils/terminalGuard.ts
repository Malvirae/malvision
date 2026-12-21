export interface TerminalSize {
  cols: number;
  rows: number;
}

/**
 * Blinks the terminal cursor only when actively focused, unobscured, and visible.
 * Prevents idle timer wakeups and frame submissions for hidden/background SSH tabs.
 */
export function shouldBlinkTerminalCursor(
  focused: boolean,
  obscured: boolean,
  documentHidden: boolean,
): boolean {
  return focused && !obscured && !documentHidden;
}

/**
 * Returns true only when `(cols, rows)` are valid and changed compared to `prev`.
 */
export function hasTerminalSizeChanged(
  prev: TerminalSize | null,
  cols: number,
  rows: number,
): boolean {
  if (cols <= 0 || rows <= 0) return false;
  if (!prev) return true;
  return prev.cols !== cols || prev.rows !== rows;
}
