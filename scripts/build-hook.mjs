import { execSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";

execSync("cargo build -p shura-hook --release", { stdio: "inherit" });
const triple = execSync("rustc --print host-tuple").toString().trim();
mkdirSync("src-tauri/binaries", { recursive: true });
copyFileSync("target/release/shura-hook.exe", `src-tauri/binaries/shura-hook-${triple}.exe`);
