import { test } from "node:test";
import assert from "node:assert/strict";
import { FRAMES, GRID, PALETTE, SPEED, frameAt, compactState } from "../src/shura.ts";
import type { Session, SessionStatus } from "../src/types.ts";

const STATES = ["Thinking", "Reading", "Editing", "Running", "Other", "Done", "Permission", "Limit", "Sleep"] as const;

test("frames_are_rectangular", () => {
  for (const s of STATES)
    for (const f of FRAMES[s]) {
      assert.equal(f.length, GRID.h, s);
      for (const row of f) assert.equal(row.length, GRID.w, `${s}: "${row}"`);
    }
});

test("frames_use_palette", () => {
  for (const s of STATES)
    for (const f of FRAMES[s])
      for (const ch of f.join("")) assert.ok(ch === "." || ch in PALETTE, `${s}: "${ch}"`);
});

test("every_state_animates", () => {
  for (const s of STATES) {
    assert.ok(FRAMES[s].length >= 2 && FRAMES[s].length <= 4, s);
    assert.ok(SPEED[s] > 0, s);
  }
  assert.deepEqual(Object.keys(FRAMES).sort(), [...STATES].sort());
});

test("frameAt_wraps", () => {
  assert.deepEqual(frameAt("Reading", FRAMES.Reading.length), FRAMES.Reading[0]);
  assert.ok(frameAt("Running", 1001));
});

const session = (status: SessionStatus): Session => ({
  id: status,
  cwd: "C:\\p",
  status,
  started: 0,
  last_event: 0,
  kind: "Other",
  action: "",
  last: null,
});

test("compactState_priority", () => {
  assert.equal(compactState([], false), "Sleep");
  assert.equal(compactState([], true), "Limit");
  assert.equal(compactState([session("Working")], false), null);
  assert.equal(compactState([session("Working")], true), null);
  assert.equal(compactState([session("WaitingUser")], true), "Done");
  assert.equal(compactState([session("WaitingUser"), session("WaitingPermission")], true), "Permission");
  assert.equal(compactState([session("Working"), session("WaitingUser")], false), "Done");
});
