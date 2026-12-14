# PhantomTTY

A fast, ultra-lightweight GPU terminal for Windows (~67 MB RAM) written in Rust with **GPUI**, **alacritty_terminal** and bundled **ConPTY 1.25**.

Built as a custom fork of [inalterm](https://github.com/gelenmedya/inalterm) (MIT License) with Phantom's own identity, Ghostty-inspired ergonomics, and extra customization options.

## Highlights

- **Ultra-light & fast:** Native Direct3D GPU rendering, bundled Windows Terminal ConPTY 1.25 (`conpty.dll` + `OpenConsole.exe`), ~67 MB RAM, 0 % CPU idle.
- **Phantom Identity:** Custom minimalist ghost logo & icon, built-in **Phantom Obsidian** (dark) and **Phantom Frost** (light) themes, plus full **Zed theme** & **Ghostty theme** support.
- **Built for terminal AI agents:** Paste screenshots as PNG paths (`Ctrl+V`), Kitty keyboard protocol + `win32-input-mode` (`Shift+Enter`), tab activity indicators (OSC 7501).
- **Power-user workspace:**
  - Animated splits (`Alt+Shift+=` / `Ctrl+Shift+O` right, `Alt+Shift+-` / `Alt+Shift+D` down, `Ctrl+Shift+Enter` maximize)
  - Direct tab switching (`Ctrl+1`..`Ctrl+9`, `Ctrl+Tab`, `Ctrl+Shift+Tab`)
  - Instant WSL Ubuntu tab (`Ctrl+Shift+U`)
  - Integrated file tree (`Ctrl+Shift+B`) & Command Palette (`Ctrl+Shift+P`)
- **Extra Customization (`Ctrl+,`):**
  - **Phantom Shader FX** (`Off` / `Glow` / `CRT` / `Cyber`, cycle with `Ctrl+Shift+G`) — zero extra RAM GPU effects
  - **Terminal padding** (`Compact` / `Normal` / `Comfort` / `Wide`)
  - **Coding font ligatures** toggle (`=>`, `!=`, `->`)
  - **Independent config:** stored in `%APPDATA%\phantom\settings.toml`

## Build from source

```powershell
git clone https://github.com/LQuatre/PhantomTTY.git
cd PhantomTTY
cargo build --release -p inalterm
```

The release binary is produced at `target\release\phantom.exe` alongside `conpty.dll` and `OpenConsole.exe`.

## License

MIT License — based on [inalterm](https://github.com/gelenmedya/inalterm) (MIT). See [LICENSE](LICENSE) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
