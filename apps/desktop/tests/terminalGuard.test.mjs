import test from "node:test";
import assert from "node:assert/strict";
import {
  hasTerminalSizeChanged,
  shouldBlinkTerminalCursor,
} from "../src/utils/terminalGuard.ts";

test("shouldBlinkTerminalCursor only enables blink when focused, visible, and unobscured", () => {
  assert.equal(shouldBlinkTerminalCursor(true, false, false), true);
  assert.equal(shouldBlinkTerminalCursor(false, false, false), false);
  assert.equal(shouldBlinkTerminalCursor(true, true, false), false);
  assert.equal(shouldBlinkTerminalCursor(true, false, true), false);
  assert.equal(shouldBlinkTerminalCursor(false, true, true), false);
});

test("hasTerminalSizeChanged deduplicates identical dimensions and rejects invalid sizes", () => {
  assert.equal(hasTerminalSizeChanged(null, 0, 24), false);
  assert.equal(hasTerminalSizeChanged(null, 80, 0), false);
  assert.equal(hasTerminalSizeChanged(null, 80, 24), true);
  assert.equal(hasTerminalSizeChanged({ cols: 80, rows: 24 }, 80, 24), false);
  assert.equal(hasTerminalSizeChanged({ cols: 80, rows: 24 }, 81, 24), true);
  assert.equal(hasTerminalSizeChanged({ cols: 80, rows: 24 }, 80, 25), true);
});
