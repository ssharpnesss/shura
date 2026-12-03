import { test } from "node:test";
import assert from "node:assert/strict";
import { idle, left, pause, pomodoro, resume, start, tick, REST, WORK } from "../src/timer.ts";
import { arrange, GAP } from "../src/layout.ts";
import { clipboard, shelf, system } from "../src/cards/widgets.ts";
import type { State } from "../src/types.ts";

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

import { sky, hm } from "../src/cards/wx.ts";

test("sky_groups_wmo_codes", () => {
  assert.equal(sky(0), "sun");
  assert.equal(sky(3), "cloud");
  assert.equal(sky(45), "fog");
  assert.equal(sky(61), "rain");
  assert.equal(sky(81), "rain");
  assert.equal(sky(73), "snow");
  assert.equal(sky(86), "snow");
  assert.equal(sky(95), "storm");
});

test("hm_has_no_leading_zero_hour", () => {
  assert.equal(hm(new Date(2026, 11, 2, 7, 5)), "7:05");
  assert.equal(hm(new Date(2026, 11, 2, 23, 18)), "23:18");
});

import { clipClick, hideAll, shown } from "../src/cards/reveal.ts";

test("clip_reveals_then_copies_and_hides_again", () => {
  assert.equal(clipClick("pass"), "reveal");
  assert.equal(clipClick("pass"), "copy");
  assert.equal(clipClick("other"), "reveal");
  hideAll();
  assert.equal(shown.size, 0);
  assert.equal(clipClick("pass"), "reveal");
});

import { collapse } from "../src/cards/reveal.ts";
import { pickCard } from "../src/cards/order.ts";

test("only_collapsing_clipboard_hides_reveals", () => {
  hideAll();
  clipClick("secret");
  assert.equal(collapse("music"), false);
  assert.equal(clipClick("secret"), "copy");
  assert.equal(collapse("clipboard"), true);
  assert.equal(clipClick("secret"), "reveal");
});

test("disabled_card_stays_while_peeking_or_hovered", () => {
  assert.equal(pickCard(["a", "b"], "z", false), "a");
  assert.equal(pickCard(["a", "b"], "z", true), "z");
  assert.equal(pickCard(["a", "b"], "b", false), "b");
});

import { actionsFor } from "../src/cards/actions.ts";

test("actions_by_extension", () => {
  const ids = (name: string, dir = false) => actionsFor(name, dir).map((a) => a.id);
  assert.deepEqual(ids("ФОТО.JPG"), ["shrink", "png", "webp", "move"]);
  assert.deepEqual(ids("clip.mp4"), ["gif", "mp3", "move"]);
  assert.deepEqual(ids("song.flac"), ["mp3", "move"]);
  assert.deepEqual(ids("song.mp3"), ["move"]);
  assert.deepEqual(ids("shots", true), ["move"]);
  assert.deepEqual(ids("noext"), ["move"]);
});

import { translated } from "../src/cards/reveal.ts";

test("collapse_clears_translations", () => {
  translated.set("a", "b");
  collapse("clipboard");
  assert.equal(translated.size, 0);
});

test("toggles_hide_optional_buttons", () => {
  const base = {
    clips: ["secret"],
    shelf: [{ path: "C:\a.png", name: "a.png", dir: false }],
    sys: { cpu: 10, ram_used: 1, ram_total: 2, gpu: null, battery: null },
    translator: true,
    monitor_off: true,
    shelf_actions: true,
  } as unknown as State;
  shown.add("secret");
  const off = { ...base, translator: false, monitor_off: false, shelf_actions: false } as State;
  assert.match(clipboard(base), /data-act="tr"/);
  assert.doesNotMatch(clipboard(off), /data-act="tr"/);
  assert.match(shelf(base), /data-act="shelf-more"/);
  assert.doesNotMatch(shelf(off), /data-act="shelf-more"/);
  assert.match(system(base), /data-act="monitor-off"/);
  assert.doesNotMatch(system(off), /data-act="monitor-off"/);
  shown.clear();
});
