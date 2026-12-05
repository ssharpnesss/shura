import { test } from "node:test";
import assert from "node:assert/strict";
import { alive, modCard, modPill } from "../src/cards/module.ts";
import { t } from "../src/i18n.ts";
import type { ModCard, ModView } from "../src/types.ts";

const card = (c: Partial<ModCard> = {}): ModCard => ({
  title: "Биржа",
  icon: null,
  pill: null,
  value: null,
  sub: null,
  progress: null,
  rows: [],
  buttons: [],
  peek: false,
  ttl: null,
  ...c,
});
const view = (c: ModCard | null, at = 100, pressed: string[] = []): ModView => ({ id: "btc", card: c, at, pressed });

test("mod_card_escapes_text", () => {
  const html = modCard(view(card({ title: "<b>", value: "<i>x</i>", rows: [["<a>", "&"]] })), "<b>", 100);
  assert.doesNotMatch(html, /<b>|<i>x|<a>/);
  assert.match(html, /&#60;b&#62;/);
});

test("mod_card_shows_buttons_and_pressed", () => {
  const html = modCard(view(card({ buttons: [{ id: "off", label: "Выкл" }, { id: "up", label: "Up" }] }), 100, ["off"]), "Биржа", 100);
  assert.match(html, /data-act="mod" data-arg="btc\/off"/);
  assert.match(html, /data-arg="btc\/up"/);
  assert.match(html, /class="chip wait"[^>]*data-arg="btc\/off"/);
  assert.doesNotMatch(html, /class="chip wait"[^>]*data-arg="btc\/up"/);
});

test("mod_card_puts_buttons_in_head", () => {
  const rows: [string, string][] = Array.from({ length: 8 }, (_, i) => [`k${i}`, "v"]);
  const html = modCard(view(card({ value: "7", sub: "s", rows, buttons: [{ id: "go", label: "Go" }] })), "Биржа", 100);
  const head = html.slice(0, html.indexOf('<div class="m-body">'));
  assert.match(head, /data-arg="btc\/go"/);
});

test("mod_card_shows_value_sub_progress_rows", () => {
  const html = modCard(view(card({ icon: "₿", value: "$97", sub: "+2%", progress: 0.5, rows: [["ETH", "$3"]] })), "Биржа", 100);
  for (const s of ["₿", "Биржа", "$97", "+2%", "width:50%", "ETH", "$3"]) assert.ok(html.includes(s), s);
});

test("mod_card_waits_without_data", () => {
  assert.ok(modCard(undefined, "Биржа", 100).includes(t("mod.wait")));
  assert.ok(modCard(view(null), "Биржа", 100).includes(t("mod.wait")));
});

test("mod_card_says_stale_after_60s", () => {
  const ago = t("mod.ago", { n: 2 });
  assert.ok(!modCard(view(card()), "Биржа", 150).includes(t("mod.ago", { n: 0 })));
  assert.ok(modCard(view(card()), "Биржа", 100 + 125).includes(ago));
});

test("ttl_expires_card", () => {
  assert.equal(alive(view(card({ ttl: 10 })), 110), true);
  assert.equal(alive(view(card({ ttl: 10 })), 111), false);
  assert.equal(alive(view(card()), 1e9), true);
  assert.equal(alive(view(null), 100), false);
  assert.equal(alive(undefined, 100), false);
});

test("pill_falls_back_to_value_then_title", () => {
  assert.match(modPill(view(card({ icon: "₿", pill: "97k", value: "$97" })), 100), /₿.*97k/);
  assert.match(modPill(view(card({ value: "$97" })), 100), /\$97/);
  assert.match(modPill(view(card()), 100), /Биржа/);
  assert.equal(modPill(view(null), 100), "");
});
