import assert from "node:assert/strict";
import { test } from "node:test";
import { lengthOf, splice, where, type Segment } from "./playing.ts";

const vamp: Segment[] = [
  { from: 0, to: 200, times: 1 },
  { from: 200, to: 500, times: null },
  { from: 500, to: 1000, times: 1 },
];

test("a film runs on into its loop and jumps back at the end of each pass", () => {
  assert.deepEqual(where(vamp, 0), { frame: 0, jump: { after: 500, to: 200 } });
  assert.deepEqual(where(vamp, 499), { frame: 499, jump: { after: 500, to: 200 } });
  assert.deepEqual(where(vamp, 500), { frame: 200, jump: { after: 800, to: 200 } });
  assert.equal(lengthOf(vamp), Infinity);
});

test("leaving the loop runs on without a jump", () => {
  const left = splice(vamp, 1100, [vamp[2]!]);
  assert.deepEqual(where(left, 850), { frame: 250, jump: null });
  assert.deepEqual(where(left, 1100), { frame: 500, jump: null });
  assert.equal(lengthOf(left), 1600);
  assert.equal(where(left, 1600), null);
});

test("a plan can be cut short", () => {
  assert.equal(lengthOf(splice(vamp, 350, [])), 350);
  assert.equal(where(splice(vamp, 350, []), 350), null);
});
