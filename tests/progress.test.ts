import { test } from "node:test";
import assert from "node:assert/strict";
import { clock, progress } from "../src/cards/progress.ts";

const m = (o: Partial<{ position: number; duration: number; updated: number; playing: boolean }>) => ({
  position: 10,
  duration: 100,
  updated: 0,
  playing: false,
  ...o,
});

test("unknown_duration", () => {
  assert.equal(progress(m({ duration: 0 }), 0), null);
});

test("paused_does_not_advance", () => {
  assert.deepEqual(progress(m({}), 60000), { pos: 10, dur: 100 });
});

test("playing_advances", () => {
  assert.deepEqual(progress(m({ playing: true }), 5000), { pos: 15, dur: 100 });
});

test("clamps", () => {
  assert.deepEqual(progress(m({ playing: true }), 10_000_000), { pos: 100, dur: 100 });
  assert.deepEqual(progress(m({ position: -3 }), 0), { pos: 0, dur: 100 });
});

test("clock_format", () => {
  assert.equal(clock(0), "0:00");
  assert.equal(clock(84.9), "1:24");
  assert.equal(clock(3725), "1:02:05");
});
