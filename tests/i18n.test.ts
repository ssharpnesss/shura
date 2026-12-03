import { test } from "node:test";
import assert from "node:assert/strict";
import { dict, plural, setLang, t } from "../src/i18n.ts";

test("plural_rules", () => {
  const f = { ru: ["строка", "строки", "строк"] as [string, string, string], en: ["line", "lines"] as [string, string] };
  setLang("ru");
  assert.deepEqual([1, 2, 5, 11, 21, 112].map((n) => plural(n, f)), ["строка", "строки", "строк", "строк", "строка", "строк"]);
  setLang("en");
  assert.deepEqual([1, 2, 0].map((n) => plural(n, f)), ["line", "lines", "lines"]);
});

test("t_falls_back_to_key_and_fills_vars", () => {
  setLang("en");
  assert.equal(t("no.such.key"), "no.such.key");
  dict.en["test.vars"] = "{n} of {total}";
  assert.equal(t("test.vars", { n: 2, total: 5 }), "2 of 5");
  delete dict.en["test.vars"];
});
