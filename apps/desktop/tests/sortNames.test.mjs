import test from "node:test";
import assert from "node:assert/strict";
import { compareDisplayNames } from "../src/utils/sortNames.ts";

test("sorts symbols before digits before letters with natural numeric order", () => {
  const input = [
    "SRV-10",
    "Alpha",
    "01 - Infra",
    "_ZEBRA",
    "étoile",
    "SRV-2",
    "AA Client",
    "_ALOA INTRA",
    "Ecran",
    "!Urgent",
    "-Net",
    "#Core",
  ];
  const sorted = [...input].sort(compareDisplayNames);
  assert.deepEqual(sorted, [
    "!Urgent",
    "#Core",
    "-Net",
    "_ALOA INTRA",
    "_ZEBRA",
    "01 - Infra",
    "AA Client",
    "Alpha",
    "Ecran",
    "étoile",
    "SRV-2",
    "SRV-10",
  ]);
});

test("places underscore-prefixed items before A items and orders numbers naturally", () => {
  assert.ok(compareDisplayNames("_ZEBRA", "Alpha") < 0);
  assert.ok(compareDisplayNames("_ALOA INTRA", "AA Client") < 0);
  assert.ok(compareDisplayNames("SRV-2", "SRV-10") < 0);
  assert.ok(compareDisplayNames("ecole", "Élan") < 0);
});
