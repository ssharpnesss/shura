import { test } from "node:test";
import assert from "node:assert/strict";
import { idle, left, pause, pomodoro, resume, start, tick, REST, WORK } from "../src/timer.ts";
import { arrange, GAP } from "../src/layout.ts";

test("timer_counts_down_and_finishes", () => {
  const t = start(60, 0);
  assert.equal(left(t, 0), 60);
  assert.equal(left(t, 30_500), 30);
  assert.equal(tick(t, 59_000).done, null);
  const end = tick(t, 60_000);
  assert.equal(end.done, "timer");
  assert.deepEqual(end.timer, idle());
});

test("pause_freezes_and_resume_continues", () => {
  const p = pause(start(60, 0), 10_000);
  assert.equal(left(p, 50_000), 50);
  assert.equal(tick(p, 100_000).done, null);
  const r = resume(p, 50_000);
  assert.equal(left(r, 50_000), 50);
  assert.equal(left(r, 70_000), 30);
});

test("pomodoro_alternates_work_and_rest", () => {
  const w = pomodoro(0);
  assert.equal(left(w, 0), WORK);
  const a = tick(w, WORK * 1000);
  assert.equal(a.done, "work");
  assert.equal(a.timer.phase, "rest");
  assert.equal(left(a.timer, WORK * 1000), REST);
  const b = tick(a.timer, (WORK + REST) * 1000);
  assert.equal(b.done, "rest");
  assert.equal(b.timer.phase, "work");
  assert.equal(b.timer.round, 2);
});

test("idle_timer_never_fires", () => {
  assert.equal(tick(idle(), 1e12).done, null);
  assert.equal(left(idle(), 0), 0);
});

test("pods_sit_beside_main_and_grow_outward", () => {
  const r = arrange(1000, { w: 200, h: 34 }, [{ w: 60, h: 34 }, { w: 80, h: 34 }], [{ w: 70, h: 34 }]);
  assert.deepEqual(r.main, { x: 400, y: 0, w: 200, h: 34 });
  assert.equal(r.left[0].x + r.left[0].w, 400 - GAP);
  assert.equal(r.left[1].x + r.left[1].w, r.left[0].x - GAP);
  assert.equal(r.right[0].x, 600 + GAP);
  const wide = arrange(1000, { w: 200, h: 34 }, [{ w: 380, h: 188 }], []);
  assert.equal(wide.left[0].x + wide.left[0].w, 400 - GAP);
});

import { enabled, stepCard } from "../src/cards/order.ts";

test("cards_follow_main_order_and_never_empty", () => {
  const all = ["sessions", "limits", "music", "clock"];
  assert.deepEqual(enabled(all, ["clock", "sessions"]), ["sessions", "clock"]);
  assert.deepEqual(enabled(all, []), all);
  assert.deepEqual(enabled(all, ["nope"]), all);
});

test("step_wraps_and_recovers", () => {
  assert.equal(stepCard(["a", "b"], "b", 1), "a");
  assert.equal(stepCard(["a", "b"], "a", -1), "b");
  assert.equal(stepCard(["a"], "a", 1), "a");
  assert.equal(stepCard(["a", "b"], "zzz", 1), "a");
});
