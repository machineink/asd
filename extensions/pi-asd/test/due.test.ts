import assert from "node:assert/strict";
import { test } from "node:test";
import { lasts } from "../src/due.ts";

test("the time left is short enough for a footer", () => {
  const min = 60_000;
  assert.equal(lasts(45 * min), "due in 45m");
  assert.equal(lasts(23 * 60 * min + 59 * min), "due in 23h");
  assert.equal(lasts(5 * 24 * 60 * min), "due in 5d");
  assert.equal(lasts(-90 * min), "late by 1h");
});
