<p align="center">
  <img src="src-tauri/icons/icon.png" width="128" alt="shura">
</p>

<h1 align="center">shura</h1>

<p align="center">A Dynamic Island-style capsule for Windows 11</p>

<p align="center"><a href="README.md">Русский</a></p>

<p align="center">
  <img src="assets/preview.gif" width="800" alt="shura in action">
  <br>
  <a href="assets/preview.mp4">Video with sound</a>
</p>

A black capsule sits at the top edge of the screen and gathers the things you usually check by hand: what Claude Code is doing, how much of your limits is left, what's playing, the weather and your GitHub activity, plus sound, microphone, system load and network. Hover over it and it opens into cards. When something happens, say Claude finishes an answer or a limit is running out, it opens by itself.

## Features

### Claude Code
- While Claude works, the capsule shows what it is doing right now: "Thinking", "Reading app.tsx", "Running a command". On the left, the shura mascot acts it out, with its own animation for each action. The line above shows the last finished action, for example "Read app.tsx, 219 lines".
- When an answer is ready or Claude is waiting for permission, the capsule opens on the sessions card. Each session is labeled with its title, which Claude Code picks itself or you set with `/rename`. Until there is a title, you see the project folder.
- When Claude asks for permission, say to run a command or edit a file, the sessions card shows what it wants to do, with Allow, Always and Deny buttons. You can answer in the capsule or in the terminal, and whichever answer comes first counts. Always adds the same rule as "don't ask again" in Claude Code. Multiple-choice questions and leaving plan mode have no buttons; answer those in the terminal.
- Subscription limits: how much of the 5-hour and weekly limits is used and when they reset. When usage passes the threshold (80 % by default), the capsule warns you.

### Mascot
A pixel shura lives in the collapsed capsule. One look tells you what is going on: Claude is thinking, reading a file or waiting for permission, the answer is ready, a limit is close, or music is playing. When nothing is happening, it sleeps.

<p align="center"><img src="assets/mascot.en.gif" width="460" alt="shura mascot states"></p>

### Music, GitHub, weather
- Music from any player that shows its track in the Windows media overlay (Spotify, a browser, Telegram, Yandex Music): cover, title, pause and seek. The card's glow follows the cover color.
- Your GitHub contribution graph for the year, avatar, current and longest streak.
- Weather in a city you choose, with an hourly forecast. In a side capsule, a sun, cloud, rain, snow, storm or fog icon sits next to the temperature.
- Clock: the time, and in the open card also the weekday and date.

### For your PC
- Sound: volume, and one click to switch between speakers and headphones. Change the volume with your keyboard keys and the capsule shows the new level.
- Microphone: a button that mutes it system-wide, and a list of the apps listening to it right now.
- A shelf for files. Drop a file on any capsule and it stays on the shelf; later you can drag it out to a folder or window. The shelf keeps only links, files are never copied. Each file has a "⋯" button with quick actions: shrink an image to 1920 pixels on the long side or resave it as PNG, JPG or WEBP; convert a video to MP4, GIF or MP3; convert audio to MP3. The result lands next to the original and appears on the shelf right away, and the original stays as it was. Any file or folder can be moved through the usual folder picker.
- Clipboard: the last 10 copied texts. Entries are blurred so someone standing next to you can't read a password. The first click reveals an entry, the second copies it, and everything blurs again when the capsule closes. Texts from password managers never get here, and the history lives only in memory. An open entry has a "Translate" button. Text is translated into the interface language, or, if it is already in that language, into the other one: Russian to English or English to Russian. Google does the translation, and the text goes there only when you click. Click the translation to copy it.
- Timer and pomodoro (25 minutes of work, 5 of rest). The countdown runs right in the collapsed capsule, and a sound plays at the end.
- System: CPU, memory, NVIDIA GPU load and temperature, and battery on a laptop. When the GPU reaches 85 °C, the capsule warns you. The "Turn off monitor" button switches the screen off; the mouse or any key turns it back on.
- Network: whether a VPN or system proxy is on, and the current download and upload speed.

shura doesn't show the CPU temperature: Windows won't give it out without admin rights and a driver. The standard Windows volume popup also stays; the current Windows version doesn't let apps hide it.

### Side capsules
You can put up to three small capsules on each side of the main one, each with its own widget. Hover over one and it opens into a card. The main capsule holds all the widgets, and the mouse wheel flips between them. Remove the ones you don't need in settings.

### Modules
Any program can add its own card to the capsule: an exchange rate, a build status, a smart lamp. It sends JSON to `127.0.0.1`, shura draws the card, and the program gets button presses back in the response. How to write a module: [integrations/modules](integrations/modules/README.en.md).

### How it behaves
- It never takes focus. You can keep typing while it is open.
- Clicks next to the capsule go to the window below, so browser tabs and window title bars work as usual.
- Over a maximized browser it shrinks to a 5-pixel strip and doesn't cover the tabs. Rest the mouse on the strip and the capsule opens. In settings you can make it hide completely instead, and change the list of apps.
- It hides when a game, video or presentation is full screen. It stays on top of work apps (VS Code, Cursor, Windows Terminal), and you can change that list.

## Install

Download `shura_<version>_x64-setup.exe` from [Releases](https://github.com/ssharpnesss/shura/releases/latest) and run it. The installer isn't signed with a certificate, so Windows shows "Windows protected your PC". Click "More info", then "Run anyway".

The GitHub card needs the [GitHub CLI](https://cli.github.com): run `gh auth login` once. File actions on the shelf need ffmpeg: `winget install Gyan.FFmpeg`.

shura finds new versions by itself, at start and every 6 hours. When one is out, the capsule shows a card with an "Update" button and the tray menu gets an "Update to …" item. Nothing is installed until you click. After the click, shura downloads the update, installs it and restarts.

## Build from source

You'll need:
- Windows 11;
- [Node.js](https://nodejs.org) 20 or newer;
- [Rust](https://rustup.rs) with the MSVC toolchain;
- Visual Studio Build Tools with the "Desktop development with C++" workload;
- [GitHub CLI](https://cli.github.com) for the GitHub card: run `gh auth login` once;
- [ffmpeg](https://ffmpeg.org) for image, video and audio actions on the shelf: `winget install Gyan.FFmpeg`.

```
git clone https://github.com/ssharpnesss/shura
cd shura
npm install
npm run tauri dev
```

The first build takes a few minutes; later ones are faster.

## Connecting Claude Code

Open settings (the shura tray icon, "Settings", or the gear in the open capsule) and click "Connect Claude Code". shura saves a copy of `~/.claude/settings.json` as `settings.json.bak` and adds its hooks. Your own hooks stay in place. Then restart your Claude Code sessions. If an older shura connected Claude Code, the new one adds the hook for permission buttons by itself at startup.

The same button then becomes "Disconnect Claude Code": it removes only shura's entries from `settings.json`. If you uninstall shura through "Installed apps", the hooks are removed too. Installing a new version over the old one keeps them.

The hooks call a small program, `shura-hook`, which forwards the event to shura on `127.0.0.1`. If shura isn't running, `shura-hook` exits quietly and Claude Code doesn't notice. More in [integrations/claude-code](integrations/claude-code/README.md).

## Settings

Everything is changed in the settings window and applies right away:

- the city for the weather;
- the GitHub login (by default, the one `gh` is signed in with);
- the limit warning threshold;
- how many seconds the capsule shows a notification;
- apps the capsule doesn't hide over;
- which cards the main capsule flips through;
- which widgets sit in the side capsules;
- what to do over maximized windows: nothing, shrink to a strip, or hide;
- start with Windows;
- interface language: Russian, English or the same as Windows;
- the translator, the "Turn off monitor" button, file actions on the shelf and Claude Code permission buttons: turn them off if you don't need them.

Settings are stored in `%APPDATA%\shura\config.json`.

## Data and privacy

- shura gets the limits with the same request the Claude Code extension uses for its usage panel. To do that it reads the login token from `~/.claude/.credentials.json`, keeps it only in memory and sends it only to `api.anthropic.com`. This request isn't in the official documentation and may stop working one day.
- The GitHub token comes from `gh` at start and isn't written anywhere either.
- The local server for hooks and modules listens only on `127.0.0.1`. It refuses module requests from browsers, so an open website can't add a card.
- At start and every 6 hours shura downloads `latest.json` from the latest release on github.com to see whether a new version is out. If the check fails, for example because the network isn't up yet, shura tries again in 10 minutes. It downloads the new installer from GitHub only after you click "Update".
- The clipboard history lives only in memory and is never written to disk. The shelf saves file paths in `%APPDATA%\shura\shelf.json`.

## Releasing a new version

1. Change the version in `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `crates/shura-hook/Cargo.toml`.
2. Commit and push: `git push`. Then tag and push the tag: `git tag v0.2.0`, `git push origin v0.2.0`.
3. GitHub Actions builds the installer and creates a draft release with the installer, its signature file and `latest.json`.
4. Check the draft and click Publish. Installed copies see the update only after that.

Updates are signed with the key in `%USERPROFILE%\.tauri\shura.key`; a copy is in the repository secret `TAURI_SIGNING_PRIVATE_KEY`. Keep a backup of the file: if it is lost, installed copies will get no more updates.

## Layout

```
src/                interface: capsule, cards, animations (TypeScript, no framework)
src-tauri/src/      Rust core: data, window, hooks, tray
crates/shura-hook/  the program Claude Code calls
```

Tests: `cargo test --workspace`. Before the first test run, build `shura-hook` with `node scripts/build-hook.mjs`; the core won't build without it. `npm run tauri dev` and `npm run tauri build` build it themselves.
