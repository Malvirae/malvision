import test from "node:test";
import assert from "node:assert/strict";
import {
  makeVisibleSessionsKey,
  measureRoundedBounds,
  shouldSyncBounds,
} from "../src/utils/boundsGuard.ts";

test("measureRoundedBounds rounds scaled coordinates and rejects tiny containers", () => {
  assert.equal(
    measureRoundedBounds({ left: 10, top: 10, width: 49, height: 200 }, 1),
    null,
  );
  assert.equal(
    measureRoundedBounds({ left: 10, top: 10, width: 200, height: 40 }, 1.25),
    null,
  );
  assert.deepEqual(
    measureRoundedBounds({ left: 10.2, top: 20.6, width: 300.4, height: 200.5 }, 1.25),
    { x: 13, y: 26, width: 376, height: 251 },
  );
  assert.deepEqual(
    measureRoundedBounds({ left: 0, top: 0, width: 60, height: 60 }, 1, 100),
    { x: 0, y: 0, width: 100, height: 100 },
  );
});

test("shouldSyncBounds deduplicates identical integer states and initial hidden sync", () => {
  assert.equal(
    shouldSyncBounds(null, { x: 0, y: 0, width: 100, height: 100, visible: false, windowLabel: "main" }),
    false,
  );
  const first = { x: 10, y: 20, width: 800, height: 600, visible: true, windowLabel: "main" };
  assert.equal(shouldSyncBounds(null, first), true);
  assert.equal(shouldSyncBounds(first, { ...first }), false);
  assert.equal(shouldSyncBounds(first, { ...first, x: 11 }), true);
  assert.equal(shouldSyncBounds(first, { ...first, windowLabel: "detached-1" }), true);

  const hidden = { ...first, visible: false };
  assert.equal(shouldSyncBounds(first, hidden), true);
  assert.equal(shouldSyncBounds(hidden, { ...hidden, x: 99, y: 99 }), false);
  assert.equal(shouldSyncBounds(hidden, first), true);
});

test("makeVisibleSessionsKey is deterministic regardless of order", () => {
  assert.equal(makeVisibleSessionsKey(true, ["a", "b"]), "obscured");
  assert.equal(makeVisibleSessionsKey(false, []), "");
  assert.equal(makeVisibleSessionsKey(false, ["b", "a"]), "a,b");
  assert.equal(makeVisibleSessionsKey(false, ["a", "b"]), "a,b");
});
