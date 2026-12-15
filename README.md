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

PhantomTTY uses stable Rust and builds as a Windows, macOS, or Linux application. Windows builds include the
bundled x64/ARM64 ConPTY binaries; portable Linux/macOS builds disable the Windows-only HyperGlass feature.

```powershell
git clone https://github.com/LQuatre/PhantomTTY.git
cd PhantomTTY
rustup default stable
cargo build --release --locked -p inalterm
```

This native Windows command produces `target\release\phantom.exe` and copies `conpty.dll` and
`OpenConsole.exe` beside it. For an explicit Windows target or ARM64 build, use the target names used by CI:

```powershell
cargo build --release --locked --target x86_64-pc-windows-msvc -p inalterm
cargo build --release --locked --target aarch64-pc-windows-msvc -p inalterm
```

For macOS or Linux, build the cross-platform crate without Windows-only features:

```shell
cargo build --release --locked -p inalterm --no-default-features
```

The Linux CI build also requires the GPU, Fontconfig, Wayland/X11, Vulkan, and audio development packages listed
in `.github/workflows/sync-upstream.yml`.

The optional `scripts/update-phantom.ps1` updater runs against the repository checkout containing the script. Pass
`-ProjectDir` to target another checkout; its `-Force` switch skips the upstream release check:

```powershell
.\scripts\update-phantom.ps1
.\scripts\update-phantom.ps1 -ProjectDir C:\path\to\PhantomTTY -Force
```

## License

MIT License — based on [inalterm](https://github.com/gelenmedya/inalterm) (MIT). See [LICENSE](LICENSE) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
