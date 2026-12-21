import test from "node:test";
import assert from "node:assert/strict";
import { shouldFocusPaletteInput } from "../src/utils/focusGuard.ts";

test("focuses palette input when open and focus is outside palette (e.g. body or native RDP)", () => {
  assert.equal(shouldFocusPaletteInput(true, false, false), true);
});

test("does not steal focus when palette is closed or focus is already inside palette", () => {
  assert.equal(shouldFocusPaletteInput(false, false, false), false);
  assert.equal(shouldFocusPaletteInput(true, true, true), false);
  assert.equal(shouldFocusPaletteInput(true, false, true), false);
});
