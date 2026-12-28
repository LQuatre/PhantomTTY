<div align="center">

<img alt="PhantomTTY — GPU-accelerated Rust terminal built for AI coding agents" src="docs/screenshots/cover.png" width="100%">

<br><br>

<p>
  <a href="https://github.com/LQuatre/PhantomTTY/releases/latest">
    <img alt="Latest Release" src="https://img.shields.io/github/v/release/LQuatre/PhantomTTY?style=for-the-badge&label=release&labelColor=0e0f14&color=9d8aff">
  </a>
  <a href="https://github.com/LQuatre/PhantomTTY/actions">
    <img alt="Build Status" src="https://img.shields.io/github/actions/workflow/status/LQuatre/PhantomTTY/sync-upstream.yml?style=for-the-badge&label=build&labelColor=0e0f14&color=6ec99e">
  </a>
  <img alt="Platforms" src="https://img.shields.io/badge/Windows_%7C_macOS_%7C_Linux-x64_%26_ARM64-242736?style=for-the-badge&labelColor=0e0f14">
  <a href="LICENSE">
    <img alt="MIT License" src="https://img.shields.io/badge/license-MIT-242736?style=for-the-badge&labelColor=0e0f14">
  </a>
</p>

<p>
  <a href="https://github.com/LQuatre/PhantomTTY/releases/latest/download/Phantom-win-Setup.exe">
    <img alt="Download for Windows x64" src="https://img.shields.io/badge/Download_for_Windows_(x64)-9d8aff?style=for-the-badge&logo=windows11&logoColor=0e0f14">
  </a>
  <a href="https://github.com/LQuatre/PhantomTTY/releases/latest">
    <img alt="All Platforms (ARM64, macOS, Linux)" src="https://img.shields.io/badge/macOS_%26_Linux_Releases-1b1e28?style=for-the-badge&logo=github&logoColor=e4e6ef">
  </a>
</p>

<br>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/hero-light.png">
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/hero-dark.png">
  <img alt="PhantomTTY Multi-Pane Workspace (Phantom Obsidian & Phantom Frost)" src="docs/screenshots/hero-dark.png" width="100%">
</picture>

</div>

---

## Feature Preview

<table>
  <tr>
    <td align="center" width="50%">
      <img alt="Organized Command Palette (Ctrl+Shift+P)" src="docs/screenshots/02-command-palette.png" width="100%"><br>
      <strong>Organized Command Palette (<code>Ctrl+Shift+P</code>)</strong><br>
      <sub>Categorized actions (AI, Tabs, Panes, View, Terminal, Shells, Phantom) with fuzzy search & keycaps</sub>
    </td>
    <td align="center" width="50%">
      <img alt="Settings > Shortcuts with 3D Keycaps" src="docs/screenshots/05-settings-shortcuts.png" width="100%"><br>
      <strong>Interactive 3D Keycap Shortcuts (<em>Settings › Shortcuts</em>)</strong><br>
      <sub>Click-to-record keybindings with live keystroke interception & 1-click Reset All</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img alt="AI Agent Quick Launcher (Ctrl+Shift+A)" src="docs/screenshots/03-ai-launcher.png" width="100%"><br>
      <strong>AI Agent Quick Launcher (<code>Ctrl+Shift+A</code>)</strong><br>
      <sub>Auto-detects Claude Code, Antigravity CLI, Gemini CLI, Codex, OpenCode & Aider</sub>
    </td>
    <td align="center" width="50%">
      <img alt="AI Snippets & Quick Prompts (Ctrl+Shift+K)" src="docs/screenshots/04-ai-snippets.png" width="100%"><br>
      <strong>AI Snippets & Quick Prompts (<code>Ctrl+Shift+K</code>)</strong><br>
      <sub>One-keystroke AI prompts & dev commands (Auto-run or Paste)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img alt="Settings > Snippets & 22 Built-in Languages" src="docs/screenshots/07-settings-languages.png" width="100%"><br>
      <strong>Visual Snippets Editor & 22 Built-in Languages</strong><br>
      <sub>Toggle Auto-run / Paste visually & switch between 22 languages live with zero restart</sub>
    </td>
    <td align="center" width="50%">
      <img alt="Live GitHub Release Notes in What's New" src="docs/screenshots/08-whats-new.png" width="100%"><br>
      <strong>Live GitHub Release Notes (<em>What's New</em>)</strong><br>
      <sub>Automatically fetches real release notes from GitHub Releases after each update</sub>
    </td>
  </tr>
</table>

---

<table align="center">
  <tr>
    <td align="center" width="25%">
      <h3>~67 MB</h3>
      <strong>Private RAM</strong><br>
      <sub>Native Rust + Direct3D / Metal / Vulkan — no Electron</sub>
    </td>
    <td align="center" width="25%">
      <h3>0.12 s</h3>
      <strong>20,000 lines flood</strong><br>
      <sub>UI stays fluid while output streams</sub>
    </td>
    <td align="center" width="25%">
      <h3>ConPTY 1.25</h3>
      <strong>Bundled on Windows</strong><br>
      <sub>~½ the CPU of Windows' inbox ConPTY</sub>
    </td>
    <td align="center" width="25%">
      <h3>0 % CPU</h3>
      <strong>Idle footprint</strong><br>
      <sub>Zero background polling when quiet</sub>
    </td>
  </tr>
</table>

---

## Why PhantomTTY?

**PhantomTTY** is an independent, opinionated fork of [inalterm](https://github.com/gelenmedya/inalterm) (MIT) combining the speed and tiny memory footprint of **GPUI + `alacritty_terminal` + bundled ConPTY 1.25** with Ghostty-inspired ergonomics, a distinct visual identity, and deeper customization:

- **Own Identity & Themes:** Built-in **Phantom Obsidian** (dark, low-glare `#0b0c10` + soft violet `#9d8aff` accent) and **Phantom Frost** (light) themes, plus native support for both **Zed themes** (`Ctrl+Shift+X`) and plain-text **Ghostty theme files**.
- **Built for AI Coding Agents:** Unified session history across **Claude Code**, **Antigravity CLI**, **Gemini CLI**, and **Codex CLI** (`Ctrl+Shift+H`), 1-keystroke send selection/output to AI pane (`Ctrl+Shift+I`), smart `@file` drag & drop, clickable background AI counter pill, and distraction-free **Zen mode** (`Ctrl+Shift+Z`).
- **22 Built-in Languages & Visual Customization:** Instant live language switching across **22 languages** (with OS auto-detect and lazy ~4 KB tables), **3D keycap click-to-record Shortcuts UI**, visual **Snippets editor**, configurable **font weight** & **padding**, coding **ligatures**, and **0 MB extra RAM GPU Shader FX** (`Ctrl+Shift+G`).
- **Effortless Multi-Window Ergonomics:** Clean single-instance 2nd windows (zero duplicate tabs), floating **hover Drop Dock** for cross-window tab transfers (zero Alt+Tab), Windows **Administrator (UAC)** mode with `ADMIN` badge, and automated **Velopack** delta updates with live GitHub Release Notes.

### PhantomTTY vs `inalterm`

| Feature | `inalterm` | **PhantomTTY** |
| :--- | :---: | :---: |
| **Core Engine** (GPUI + `alacritty_terminal` + ConPTY 1.25) | Yes | Yes |
| **Built-in Themes** | Inal Night / Day | **Phantom Obsidian / Frost** |
| **Ghostty Plain-Text Theme Parser** (`background = #...`, `palette = N=#...`) | — | **Yes** |
| **Zero-RAM GPU Shader FX & Accent Halos** (`Glow`, `CRT`, `Cyber` + glowing active tab/split/palette) | — | **Yes (`Ctrl+Shift+G`)** |
| **Configurable Terminal Padding & Font Weight** (`Compact`–`Wide`, `Normal` / `Medium` / `SemiBold` / `Bold`) | — | **Yes** |
| **Coding Font Ligatures Toggle** (`=>`, `!=`, `->`) | Hardcoded off | **Configurable in Settings** |
| **Built-in Interface Languages** (live switch + OS auto-detect, lazy-loaded) | 2 (EN, TR) | **22 languages** |
| **Interactive 3D Keycap Shortcuts UI & Visual Snippets Editor** (`keybindings.toml` + `snippets.toml`) | — | **Yes (*Settings*)** |
| **Categorized Command Palette** (`AI`, `Tabs`, `Panes`, `View`, `Terminal`, `Shells`, `Phantom`) | Flat list | **Yes (`Ctrl+Shift+P`)** |
| **Cross-Window Tab Drag & Hover Drop Dock + Clean 2nd Window** (zero duplicate tabs, zero Alt+Tab) | — | **Yes** |
| **Direct Tab Jumping & Live *New Tab Folder* Setting** (`Ctrl+1`..`Ctrl+9`, Home vs Active folder) | — | **Yes** |
| **One-Key WSL Ubuntu Tab & Windows Admin Mode (UAC)** (`Ctrl+Shift+U` + red `ADMIN` title badge) | — | **Yes** |
| **Ghostty Split Shortcuts** (`Ctrl+Shift+O` / `Alt+Shift+D`) | — | **Yes** |
| **Interactive Welcome Overlay** (AI agents + quick actions, auto-hides on first keypress) | — | **Yes** |
| **Persistent AI Agent Sessions** (per-tab exact `agy --resume <uuid>` & `claude --continue` on restart) | Shell + folder only | **Yes (sync save)** |
| **Unified AI Sessions History** (search & resume `agy`, `claude`, `gemini`, `codex` in project folder) | — | **Yes (`Ctrl+Shift+H`)** |
| **Send Selection / Last 60 Lines to AI Pane** (bracketed paste straight into open AI split) | — | **Yes (`Ctrl+Shift+I`)** |
| **Smart `@file` Drag & Drop into AI Tabs** (inserts `@relative/path` instead of raw quoted paths) | — | **Yes** |
| **Clickable Background AI Counter Pill & AI Focus / Zen Mode** (`✨ N AI · Waiting`, `Ctrl+Shift+Z`) | — | **Yes** |
| **AI Agent Quick Launcher** (`claude`, `agy`, `codex`, `gemini`, `opencode`, `aider`) | — | **Yes (`Ctrl+Shift+A`)** |
| **AI Split Workspace** (File tree + right split with preferred AI agent) | — | **Yes (`Ctrl+Shift+L`)** |
| **AI Snippets & Quick Prompts** (`%APPDATA%\phantom\snippets.toml` + *Settings › Snippets*) | — | **Yes (`Ctrl+Shift+K`)** |
| **Copy Last 100 Clean Lines** (stripped output for pasting into AI) | — | **Yes (`Ctrl+Shift+Y`)** |
| **Live Git Branch + Dirty (`*`) Status Bar** (async, zero lag) | — | **Yes** |
| **Background AI Notification Sound** (toggleable in Settings) | — | **Yes** |
| **One-Click Title Bar Update Pill + Live GitHub *What's New* Modal** (`Update to vX.Y.Z`) | Silent on restart | **Yes** |
| **Settings Scroll & Sidebar Indicator Fix** (real section bounds) | — | **Fixed** |
| **Tab Switching View Cache Fix & Auto-Create `settings.toml`** | — | **Fixed** |
| **Automatic Panic Crash Logger** (`%APPDATA%\phantom\crash.log`) | — | **Yes** |
| **Prebuilt Releases** | Windows | **Windows (x64/ARM64), macOS (ARM64/x64) & Linux (x64)** |
| **Automatic Upstream Sync** (every 6h, `X.Y.Z00` monotonic SemVer) | — | **Yes** |

---

## Built for Terminal AI Agents

Designed for long sessions with **Claude Code**, **Antigravity CLI**, **Codex CLI**, **Gemini CLI**, **OpenCode**, and **Aider**:

- **Interactive Welcome Overlay:** Fresh empty terminals display a floating Phantom card with 1-click detected AI agents and quick actions that vanishes the instant you start typing.
- **Send Selection / Output to AI Pane (`Ctrl+Shift+I`):** Sends your selection (or the last 60 clean lines of terminal output) straight into your open AI agent split via bracketed paste — or opens your preferred agent in a right split if none is running yet.
- **Unified AI Sessions History (`Ctrl+Shift+H`):** Search and resume past conversations across **Antigravity CLI (`agy`)**, **Claude Code (`claude`)** (opens directly in the session's project folder), **Gemini CLI (`gemini`)**, and **Codex CLI (`codex`)**.
- **Smart `@file` Drag & Drop:** Dropping files or folders from the sidebar (or Explorer) onto a tab running `claude`, `agy`, `codex`, `gemini`, `opencode`, or `aider` automatically inserts `@relative/path` mentions instead of raw quoted paths.
- **Clickable AI Counter Pill & Zen Mode (`Ctrl+Shift+Z`):** The bottom status bar shows a clickable `✨ N AI · Waiting` pill that jumps straight to whichever agent awaits your reply. Toggle distraction-free **AI Focus / Zen mode** with `Ctrl+Shift+Z`.
- **Persistent AI Sessions:** Phantom remembers which AI agent (and exact `agy` conversation UUID) was running in every tab/split, sync-saves `state.toml` on exit and update, and automatically relaunches them on restart (`agy --resume <uuid>`, `claude --continue`).
- **AI Agent Quick Launcher (`Ctrl+Shift+A` + title bar button):** Auto-detects installed AI CLIs on your `PATH` and launches them in a side-by-side split in your active folder.
- **AI Split Workspace (`Ctrl+Shift+L`):** One shortcut opens the file tree sidebar + splits right with your preferred detected AI agent in the current project folder.
- **Copy Last 100 Clean Lines (`Ctrl+Shift+Y`):** Captures the last 100 lines of scrollback, strips empty padding, and copies them to your clipboard — ready to paste into an AI prompt.
- **AI Snippets & Quick Prompts (`Ctrl+Shift+K`):** Visually editable in *Settings › Snippets* (`%APPDATA%\phantom\snippets.toml`), preloaded with dev/AI review prompts and commands (toggle Auto-run or Paste in one click).
- **Live Git Status Bar & Background Chime:** Displays the active Git branch and dirty (`*`) state asynchronously at the bottom, and plays a gentle system chime when a background AI agent finishes or awaits input (toggleable in *Settings › Terminal*).
- **Screenshot Paste (`Ctrl+V`):** Images on your clipboard are encoded to PNG off the UI thread (~44 ms for a 4K screenshot) and pasted straight as a file path into your agent prompt. Copied files paste as quoted paths.
- **Modern Keyboard Protocols:** Kitty keyboard protocol (with smooth key repeat for arrows & Backspace) + ConPTY `win32-input-mode` so `Shift+Enter` inserts a clean newline without submitting, and `Tab`, `Ctrl+C`, `Ctrl+B` always reach your CLI tool.
- **Tab Activity Indicators (OSC 7501 & Notifications):** Live spinner while an agent is working, accent dot when it awaits input, fading check when done, plus taskbar flashing on background notifications (OSC 9 / 777 / 99).
- **One-Click Updates & Live GitHub *What's New* Modal:** When a new release is ready, an **`Update to vX.Y.Z`** pill appears in the top-right title bar to apply and restart immediately — followed by a *What's New* modal that fetches real release notes live from GitHub Releases (with offline fallback).
- **Clean Environment:** Each shell launches with a fresh user environment (no leaked `NO_COLOR` or foreign emulator variables).

---

## Installation

### Windows (x64 & ARM64)
1. Download **[Phantom-win-Setup.exe](https://github.com/LQuatre/PhantomTTY/releases/latest/download/Phantom-win-Setup.exe)** (or `Phantom-win-arm64-Setup.exe` for Windows on ARM) from [Releases](https://github.com/LQuatre/PhantomTTY/releases/latest).
2. Run it — installs per-user into `%LOCALAPPDATA%\Phantom` with **no administrator rights required**, creates Start Menu & Desktop shortcuts, and keeps itself up to date in the background via Velopack.
3. **Portable option:** Grab `Phantom-win-Portable.zip`, unzip anywhere, and run `phantom.exe` (keep `conpty.dll` and `OpenConsole.exe` beside it).

> **Configuration:** Independent from inalterm, stored in `%APPDATA%\phantom\settings.toml` (override with `PHANTOM_CONFIG_DIR`).

**Settings › Terminal › Drop-down window** (off by default, Windows) shows and hides a terminal over the top half of the
screen from any program with <kbd>Win</kbd>+<kbd>`</kbd>, the key left of <kbd>1</kbd>, while Phantom runs. What runs in it
goes on while it is hidden.

### macOS (Apple Silicon & Intel)
Download `Phantom-macos-arm64.tar.gz` (M1–M4) or `Phantom-macos-x64.tar.gz` (Intel) from [Releases](https://github.com/LQuatre/PhantomTTY/releases/latest), extract `Phantom.app`, and move it to `/Applications`.

### Linux (x64)
Download `Phantom-linux-x64.tar.gz` from [Releases](https://github.com/LQuatre/PhantomTTY/releases/latest), extract, and run `./phantom`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>A</kbd> | Launch AI Agent palette (`claude`, `agy`, `codex`, `gemini`, `opencode`, `aider`) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>I</kbd> | **Send selection / last 60 lines** straight into your open AI agent pane |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>H</kbd> | **Unified AI Sessions History** (`agy`, `claude`, `gemini`, `codex`) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> | Open **AI Split Workspace** (File tree + preferred AI agent split) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>K</kbd> | Open **AI Snippets / Quick Prompts** (*Settings › Snippets*) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Copy last 100 clean lines of terminal output (for AI) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Z</kbd> | Toggle **AI Focus / Zen mode** (hides sidebar, status bar & single-tab bar) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | New tab (default shell) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | New **WSL Ubuntu** tab |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd> / <kbd>J</kbd> | Move tab to new window / other Phantom window *(or drag to hover Drop Dock)* |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> .. <kbd>Ctrl</kbd>+<kbd>9</kbd> | Jump directly to tab 1–9 |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Tab</kbd> | Next / previous tab |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | Close active tab |
| <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>=</kbd> or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>O</kbd> | Split pane right |
| <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>-</kbd> or <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> | Split pane down |
| <kbd>Alt</kbd>+<kbd>←</kbd><kbd>↑</kbd><kbd>↓</kbd><kbd>→</kbd> | Focus neighboring pane |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> | Maximize / restore active pane |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>B</kbd> | Toggle integrated file tree |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Open Command Palette |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>G</kbd> | Cycle Phantom Shader FX (`Off` → `Glow` → `CRT` → `Cyber`) |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Open Settings |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>X</kbd> | Open Zed Themes & Extensions browser |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Find in terminal |
| <kbd>Ctrl</kbd>+<kbd>=</kbd> / <kbd>Ctrl</kbd>+<kbd>-</kbd> / <kbd>Ctrl</kbd>+<kbd>0</kbd> | Zoom font in / out / reset |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>C</kbd> / <kbd>Ctrl</kbd>+<kbd>V</kbd> | Copy / Smart Paste (text, file paths, or PNG screenshots) |

---

## Versioning & Automatic Upstream Sync

PhantomTTY uses a SemVer-compatible `X.Y.Z00` scheme so you can see both the upstream base and Phantom's revision at a glance while keeping Velopack upgrades strictly monotonic:

- Upstream `inalterm v0.1.4` + Phantom revision `10` → **`v0.1.410`**
- Next upstream release `inalterm v0.1.5` → automatically synced & published as **`v0.1.500`**

Every 6 hours, [`.github/workflows/sync-upstream.yml`](.github/workflows/sync-upstream.yml) checks `gelenmedya/inalterm`, merges new releases cleanly (`-X ours` for Phantom's branding), and builds all 5 targets in parallel.

---

## Build from Source

PhantomTTY targets **Rust stable** (Edition 2024).

### Windows (x64 / ARM64)
```powershell
git clone https://github.com/LQuatre/PhantomTTY.git
cd PhantomTTY
rustup default stable
cargo build --release --locked -p inalterm
```
Outputs `target\release\phantom.exe` with `conpty.dll` and `OpenConsole.exe` automatically copied beside it. For explicit targets:
```powershell
cargo build --release --locked --target x86_64-pc-windows-msvc -p inalterm
cargo build --release --locked --target aarch64-pc-windows-msvc -p inalterm
```

### macOS & Linux
```bash
cargo build --release --locked -p inalterm --no-default-features
```
On Linux, install the system GPU/windowing libraries first:
```bash
sudo apt-get install -y pkg-config libfontconfig1-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev libasound2-dev
```

---

## Architecture

| Crate | Responsibility |
| :--- | :--- |
| `crates/inal-term` | Terminal emulation (`alacritty_terminal` + bundled ConPTY 1.25), GPUI viewport, GPU shader FX, OSC 7501 & clipboard image paste |
| `crates/inal-panes` | Spring-animated split tree, tab bars, drag-and-drop reordering, and session layout persistence |
| `crates/inal-tree` | Live filesystem sidebar synced with active shell CWD (OSC 7 / OSC 9;9) |
| `crates/inal-zed` | Zed theme & icon theme registry client + Ghostty plain-text theme parser |
| `crates/inal-ui` | Design tokens, palettes, spring motion engine, 22-language lazy i18n (`locales/*.tsv`), and `%APPDATA%\phantom` settings |
| `crates/inalterm` | Main `phantom` binary: window chrome, AI Developer Suite, categorized command palette, 3D keycap settings page, HyperGlass, and Velopack + GitHub Release Notes updater |

---

## Credits & License

PhantomTTY is forked from [inalterm](https://github.com/gelenmedya/inalterm) by Özer Güzel and stands on [GPUI](https://github.com/zed-industries/zed), [alacritty_terminal](https://github.com/alacritty/alacritty), Windows Terminal's [ConPTY](https://github.com/microsoft/terminal), and [Velopack](https://velopack.io).

Released under the **[MIT License](LICENSE)**. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) for third-party attributions.
