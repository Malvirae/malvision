import test from "node:test";
import assert from "node:assert/strict";
import {
  getExternalRemoteId,
  isExternalAppProtocol,
  shouldThrottleExternalLaunch,
} from "../src/utils/externalLaunchGuard.ts";

test("isExternalAppProtocol matches only anydesk and rustdesk", () => {
  assert.equal(isExternalAppProtocol("anydesk"), true);
  assert.equal(isExternalAppProtocol("rustdesk"), true);
  assert.equal(isExternalAppProtocol("rdp"), false);
  assert.equal(isExternalAppProtocol("ssh"), false);
  assert.equal(isExternalAppProtocol("web"), false);
});

test("getExternalRemoteId prefers external_app remote_id over host", () => {
  assert.equal(
    getExternalRemoteId({
      connection: {
        host: "fallback-host",
        protocol_config: { type: "external_app", remote_id: " 431 355 810 " },
      },
    }),
    "431 355 810",
  );
  assert.equal(
    getExternalRemoteId({
      connection: {
        host: "987654321",
        protocol_config: { type: "external_app", remote_id: "   " },
      },
    }),
    "987654321",
  );
});

test("shouldThrottleExternalLaunch blocks duplicate launches within 800ms per connection", () => {
  const map = new Map();
  assert.equal(shouldThrottleExternalLaunch(map, "conn-a", 1000, 800), false);
  assert.equal(shouldThrottleExternalLaunch(map, "conn-a", 1500, 800), true);
  assert.equal(shouldThrottleExternalLaunch(map, "conn-a", 1799, 800), true);
  assert.equal(shouldThrottleExternalLaunch(map, "conn-b", 1500, 800), false);
  assert.equal(shouldThrottleExternalLaunch(map, "conn-a", 1800, 800), false);
});
