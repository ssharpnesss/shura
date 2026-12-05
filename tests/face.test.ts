import { test } from "node:test";
import assert from "node:assert/strict";
import { clockText, face } from "../src/cards/face.ts";
import type { ClockCfg } from "../src/types.ts";

const at = (h: number, m: number) => new Date(2026, 0, 1, h, m);
const cfg = (style: ClockCfg["style"], h12 = false): ClockCfg => ({ style, color: "#ff3b30", h12 });
const count = (html: string, re: RegExp) => (html.match(re) ?? []).length;

test("clock_text_24h_and_12h", () => {
  assert.deepEqual(clockText(at(9, 5), false), { text: "9:05", ampm: "" });
  assert.deepEqual(clockText(at(13, 7), true), { text: "01:07", ampm: "PM" });
  assert.deepEqual(clockText(at(0, 30), true), { text: "12:30", ampm: "AM" });
  assert.deepEqual(clockText(at(12, 0), true), { text: "12:00", ampm: "PM" });
});

test("plain_face_shows_text_and_color", () => {
  const html = face(cfg("plain"), at(9, 5), "pod");
  assert.match(html, /9:05/);
  assert.match(html, /--clk:#ff3b30/);
  assert.doesNotMatch(html, /AM|PM/);
});

test("flip_face_has_a_card_per_digit_and_ampm_in_12h", () => {
  assert.equal(count(face(cfg("flip"), at(9, 5), "card"), /class="fl[ "]/g), 3);
  const h12 = face(cfg("flip", true), at(13, 7), "card");
  assert.equal(count(h12, /class="fl[ "]/g), 4);
  assert.match(h12, /PM/);
});

test("led_face_lights_the_right_dots", () => {
  // "1" lights 10 dots of its 5x7 grid, the colon 2.
  assert.equal(count(face(cfg("led"), at(1, 11), "pod"), /<i class="on">/g), 32);
});

test("seg_face_lights_the_right_segments", () => {
  // "8" lights all 7 segments, "1" two.
  assert.equal(count(face(cfg("seg"), at(8, 18), "card"), /class="on"/g), 7 + 2 + 7);
});

test("flip_animates_only_changed_digits", () => {
  face(cfg("flip"), at(10, 59), "pod");
  const next = face(cfg("flip"), at(11, 0), "pod");
  assert.equal(count(next, /class="fl go"/g), 3);
  // Same minute: identical HTML, so a re-render does not cut the animation.
  assert.equal(face(cfg("flip"), at(11, 0), "pod"), next);
  assert.equal(count(face(cfg("flip"), at(11, 1), "pod"), /class="fl go"/g), 1);
  const card = face(cfg("flip"), at(11, 1), "card");
  face(cfg("flip"), at(11, 5), "pod");
  assert.equal(face(cfg("flip"), at(11, 1), "card"), card, "card keeps its own last value");
});
