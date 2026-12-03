import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const nsh = readFileSync(new URL("../src-tauri/windows/hooks.nsh", import.meta.url), "utf8");

function macro(name: string): string {
  const m = nsh.match(new RegExp(`!macro ${name}\\r?\\n([\\s\\S]*?)!macroend`));
  assert.ok(m, `${name} not found`);
  return m[1];
}

// PREUNINSTALL runs before the "shura is running" check, which can abort the uninstall.
test("hooks_removed_only_after_uninstall_cannot_be_cancelled", () => {
  assert.doesNotMatch(macro("NSIS_HOOK_PREUNINSTALL"), /uninstall --mark/);
  const post = macro("NSIS_HOOK_POSTUNINSTALL");
  assert.match(post, /"\$PLUGINSDIR\\shura-hook\.exe" uninstall --mark/);
  assert.ok(post.indexOf("uninstall --mark") < post.indexOf("RmDir"), "hooks removed before app data");
});

test("hook_binary_saved_before_install_dir_is_deleted", () => {
  const pre = macro("NSIS_HOOK_PREUNINSTALL");
  assert.match(pre, /InitPluginsDir/);
  assert.match(pre, /CopyFiles \/SILENT "\$INSTDIR\\shura-hook\.exe" "\$PLUGINSDIR"/);
});
