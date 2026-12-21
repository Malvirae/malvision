import test from "node:test";
import assert from "node:assert/strict";
import {
  createProbeBatcher,
  hasProbeResultChanged,
  mergeProbeStatuses,
} from "../src/utils/probeBatcher.ts";

function makeProbe(id, state, latency_ms, detail = null, checked_at = "2026-12-21T10:00:00Z") {
  return { connection_id: id, state, latency_ms, detail, checked_at };
}

test("mergeProbeStatuses preserves Map identity when no host changed", () => {
  const initial = new Map([
    ["a", makeProbe("a", "online", 10)],
    ["b", makeProbe("b", "offline", null, "Timeout")],
  ]);
  const sameRef = mergeProbeStatuses(initial, [
    makeProbe("a", "online", 10, null, "2026-12-21T10:05:00Z"),
    makeProbe("b", "offline", null, "Timeout", "2026-12-21T10:05:00Z"),
  ]);
  assert.equal(sameRef, initial);

  const updated = mergeProbeStatuses(initial, [makeProbe("a", "online", 15)]);
  assert.notEqual(updated, initial);
  assert.equal(updated.get("a")?.latency_ms, 15);
  assert.equal(hasProbeResultChanged(initial.get("a"), updated.get("a")), true);
});

test("createProbeBatcher coalesces multiple bursts into a single flush", async () => {
  const flushes = [];
  const batcher = createProbeBatcher((batch) => {
    flushes.push(batch);
  }, 40);

  batcher.push([makeProbe("a", "online", 10)]);
  batcher.push([makeProbe("a", "online", 12), makeProbe("b", "offline", null)]);
  assert.equal(flushes.length, 0);

  await new Promise((r) => setTimeout(r, 80));
  assert.equal(flushes.length, 1);
  assert.equal(flushes[0].length, 2);
  const byId = new Map(flushes[0].map((p) => [p.connection_id, p]));
  assert.equal(byId.get("a")?.latency_ms, 12);
  assert.equal(byId.get("b")?.state, "offline");
  batcher.dispose();
});
