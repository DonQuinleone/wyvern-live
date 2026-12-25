import assert from "node:assert/strict";
import { test } from "node:test";
import type { Cue, Show } from "./types.ts";
import { bracket, does, level, places, readLevel, readTime, starts, time, readArgs, writeArgs } from "./words.ts";

const cue = (id: number, rest: object): Cue =>
  ({ id, number: String(id), name: "", start: "go", delay: 0, armed: true, again: "ignore", type: "memo", ...rest }) as Cue;

const of = (...cues: Cue[]) => places({ lists: [{ id: 1, name: "", cues }] } as unknown as Show);

test("times read back as they are written", () => {
  assert.equal(time(84), "1:24.0");
  assert.equal(time(59.96), "1:00.0");
  assert.equal(time(-7.04), "−0:07.0");
  assert.equal(time(3661.25, 2), "61:01.25");
  assert.equal(readTime("1:24.0"), 84);
  assert.equal(readTime("1:01:01.5"), 3661.5);
  assert.equal(readTime("12,5"), 12.5);
  for (const bad of ["", "abc", "1.5:20", "-3"]) assert.equal(readTime(bad), null, bad);
});

test("levels read back as they are written, within reach", () => {
  for (const db of [-60, -12.5, 0, 6]) assert.equal(readLevel(level(db)), db);
  assert.equal(readLevel("40"), 12);
  assert.equal(readLevel("-99 dB"), -60);
  assert.equal(readLevel("loud"), null);
});

test("each row says what starts it", () => {
  const inside = [cue(5, { delay: 3 }), cue(6, {})];
  const all = of(
    cue(1, { start: "with" }),
    cue(2, { start: "after", delay: 1, gap: 0.5 }),
    cue(4, { type: "group", mode: "timeline", cues: inside }),
  );
  const said = [...all.values()].map((p) => starts(p, all));
  assert.deepEqual(said, [
    { how: "GO", wait: 0 },
    { how: "After 1", wait: 1.5 },
    { how: "GO", wait: 0 },
    { how: "With 4", wait: 3 },
    { how: "With 4", wait: 0 },
  ]);
  assert.deepEqual([...all.values()].map(bracket), ["first", "last", "", "", ""]);
});

test("a fade says what will change", () => {
  const all = of(
    cue(1, { type: "audio", file: "/show/wind.wav" }),
    cue(2, { type: "fade", target: 1, over: 4, main: -18, routes: [], opacity: null, relative: false, stop: true }),
    cue(3, { type: "fade", target: 1, over: 0.5, main: 3, routes: [], opacity: null, relative: true, stop: false }),
  );
  assert.equal(does(all.get(2)!.cue, all), "wind to −18.0 dB over 4 s, then stop");
  assert.equal(does(all.get(3)!.cue, all), "wind by +3.0 dB over 0.5 s");
});

test("OSC values survive being written and read", () => {
  const args = [1, -0.5, "word", "two words", "12", ""];
  assert.deepEqual(readArgs(writeArgs(args)), args);
  assert.equal(readArgs('"open'), null);
  assert.deepEqual(readArgs(""), []);
});
