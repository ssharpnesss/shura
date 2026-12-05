import { test } from "node:test";
import assert from "node:assert/strict";
import { sessions } from "../src/cards/sessions.ts";
import type { Ask, Session, State } from "../src/types.ts";

const sess = (id: string, started: number): Session => ({
  id,
  cwd: "C:/proj/" + id,
  status: "WaitingPermission",
  started,
  last_event: started,
  kind: "Thinking",
  action: "",
  last: null,
  title: null,
});

const ask = (id: number, session: string, always = true): Ask => ({ id, session, tool: "Bash", detail: "mkdir x", always });

const state = (ss: Session[], asks: Ask[]) => ({ sessions: ss, asks }) as unknown as State;

test("shows_buttons_for_oldest_ask", () => {
  const html = sessions(state([sess("a", 1), sess("b", 2)], [ask(3, "a"), ask(4, "b")]));
  assert.match(html, /Bash · mkdir x/);
  for (const c of ["Allow", "Always", "Deny"]) assert.match(html, new RegExp(`data-act="perm" data-arg="3:${c}"`));
  assert.doesNotMatch(html, /data-arg="4:/);
  assert.match(html, /ещё 1|1 more/);
});

test("no_always_button_without_suggestions", () => {
  const html = sessions(state([sess("a", 1)], [ask(3, "a", false)]));
  assert.match(html, /3:Allow/);
  assert.doesNotMatch(html, /3:Always/);
  assert.doesNotMatch(html, /ещё|more/);
});

test("asked_session_row_is_shown_even_if_not_among_last_three", () => {
  const ss = ["a", "b", "c", "d", "e"].map((id, i) => sess(id, i));
  const html = sessions(state(ss, [ask(7, "a")]));
  assert.ok(html.includes('title="C:/proj/a"'));
  assert.match(html, /7:Allow/);
  assert.equal((html.match(/class="session /g) ?? []).length, 3);
});

test("no_asks_no_buttons", () => {
  assert.doesNotMatch(sessions(state([sess("a", 1)], [])), /data-act="perm"/);
});

test("ask_of_missing_session_does_not_hide_next", () => {
  const html = sessions(state([sess("b", 1)], [ask(3, "gone"), ask(4, "b")]));
  assert.match(html, /4:Allow/);
  assert.doesNotMatch(html, /3:Allow/);
});
