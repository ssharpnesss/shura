import { test } from "node:test";
import assert from "node:assert/strict";
import { update } from "../src/cards/update.ts";
import { setLang, t } from "../src/i18n.ts";
import type { State } from "../src/types.ts";

const st = (u: State["update"]) => ({ update: u }) as State;

test("update_card_offers_version", () => {
  setLang("ru");
  const h = update(st({ version: "0.2.0", busy: false, error: null }));
  assert.match(h, /0\.2\.0/);
  assert.match(h, /<button[^>]*data-act="update"[^>]*>/);
  assert.doesNotMatch(h, /disabled/);
  assert.match(h, new RegExp(t("upd.go")));
});

test("update_card_busy_disables_button", () => {
  setLang("en");
  const h = update(st({ version: "0.2.0", busy: true, error: null }));
  assert.match(h, /<button[^>]*disabled[^>]*>/);
  assert.match(h, new RegExp(t("upd.busy")));
});

test("update_card_shows_error", () => {
  const h = update(st({ version: "0.2.0", busy: false, error: "bad <sig>" }));
  assert.match(h, /bad &#60;sig&#62;/);
  assert.doesNotMatch(h, /disabled/);
});

test("update_card_without_update_is_empty", () => {
  assert.doesNotMatch(update(st(null)), /data-act="update"/);
});
