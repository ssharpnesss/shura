import { test } from "node:test";
import assert from "node:assert/strict";
import { FRAMES, GRID, PALETTE, SPEED, frameAt, compactState, pixelScale } from "../src/shura.ts";
import type { Session, SessionStatus } from "../src/types.ts";

const STATES = ["Thinking", "Reading", "Editing", "Running", "Other", "Done", "Permission", "Limit", "Sleep", "Music"] as const;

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
  assert.equal(compactState([], false, false), "Sleep");
  assert.equal(compactState([], true, false), "Limit");
  assert.equal(compactState([session("Working")], false, false), null);
  assert.equal(compactState([session("Working")], true, false), null);
  assert.equal(compactState([session("WaitingUser")], true, false), "Done");
  assert.equal(compactState([session("WaitingUser"), session("WaitingPermission")], true, false), "Permission");
  assert.equal(compactState([session("Working"), session("WaitingUser")], false, false), "Done");
  assert.equal(compactState([], false, true), "Music");
  assert.equal(compactState([], true, true), "Limit");
  assert.equal(compactState([session("WaitingUser")], false, true), "Done");
});

test("pixelScale_fits_capsule_at_any_dpr", () => {
  for (const dpr of [1, 1.25, 1.5, 1.75, 2, 2.25, 2.5, 3]) {
    const scale = pixelScale(dpr);
    assert.ok(Number.isInteger(scale) && scale >= 1, `dpr ${dpr}`);
    assert.ok((GRID.h * scale) / dpr <= 30, `dpr ${dpr}: ${(GRID.h * scale) / dpr}px tall`);
  }
});
