# DropLight · KH3D

[![Build](https://github.com/ataurinesber/droplight-kh3d/actions/workflows/build.yml/badge.svg)](https://github.com/ataurinesber/droplight-kh3d/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/ataurinesber/droplight-kh3d?color=fde68a)](https://github.com/ataurinesber/droplight-kh3d/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-fde68a.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/Platforms-Linux%20AppImage%20%7C%20Windows%20.exe-5eead4)

**English** | [Français](README.fr.md)

---

## Overview

**DropLight KH3D** is a lightweight cross-platform launcher and manager (**Linux & Windows**) for *Kingdom Hearts Dream Drop Distance*.

Built with **Tauri v2 + Rust + system WebView** (`opt-level = "z"`, `lto = true`, `strip = true`, no bundled Chromium, ~3.5 MB binary), it automatically follows your system language (**French** on French systems, **English** by default elsewhere) with a manual `FR / EN` toggle, and focuses on:

### 1. Native 3DS Recompilation (`3dsrecomp` + `zakuro`) — Primary Mode (All-in-One)

- **One-click, zero-setup workflow**: `3dsrecomp` and the patched `zakuro` runtime (MIT licensed) are bundled directly in the Windows installer / all-in-one ZIP and Linux AppImage (and auto-downloaded if you run the standalone portable binary). If your PC has no C compiler, DropLight automatically downloads portable **Zig 0.17.0** (SHA-256 verified, no admin rights required). Just pick your legal decrypted dump (`.3ds`, `.cci`, `.cxi`, `.cia`) and click **Recompile & Play**.
- **Included patch [recomp/patches/zakuro-droplight.patch](recomp/patches/zakuro-droplight.patch)**:
  - **FXAA 3.11** post-process filter in both Vulkan (`present.frag`) and OpenGL (`gl.rs`) backends (`filter = "fxaa"`).
  - **Fused 1-screen mode (`fused_pc`)**: fullscreen top display, translucent PC HUD in the top-right corner, and an on-demand centered touch menu navigable with controller or keyboard (stick/arrows cursor, `A`/`Enter` click, `V`/`X` swipe, `B`/`` ` ``/`L3`/`Esc` close).
  - **1-screen + Mini-HUD mode (`single_hud`)**: fullscreen top screen with a bottom-right PIP overlay of the bottom screen (`F6` toggles `single_hud` ↔ `top_only`).
  - **No-touch PC controls (`no_touch_controls = true`)**:

| Keyboard | Gamepad | Action |
| :--- | :--- | :--- |
| `` ` `` / `²` / `F4` | `L3` (left stick click) | Toggle centered touch menu in Fused 1-screen mode *(outside fused mode, hold `` ` `` / `²` to peek at bottom screen)* |
| `F6` | — | Toggle translucent PC HUD (Fused 1-screen) or `1-screen + Mini-HUD` ↔ `Top screen only` |
| `F10` | — | Swap top / bottom screen |
| `F11` | — | Fullscreen |
| `5` | `ZL + Y` | Spirit Link 1 |
| `6` | `ZL + B` | Spirit Link 2 |
| `7` | `ZL + X` | Quick Drop |
| `V` | `ZL + A` | Reality Shift (vertical touch swipe) |

### 2. Steam Port (`KINGDOM HEARTS HD 2.8 Final Chapter Prologue`, AppID `2552440`) — Secondary Mode

- **Steam auto-detection**: Linux (native & Flatpak), Windows (multi-drive `libraryfolders.vdf`), Steam download/install-in-progress detection, and manual folder override.
- **~19 GB cleanup (strict allowlist)**: size preview and removal of unused compilation files only:
  - `KINGDOM HEARTS 0.2 Birth by Sleep`
  - `STEAM/KH3D/Launcher` (*χ Back Cover*)
  - `Image/Launcher28.pkg` + `Image/Launcher28.hed`
  - `Engine`
  - Core DDD files are always protected (`KINGDOM HEARTS Dream Drop Distance.exe`, `steam_api64.dll`, `WaitTitleProject.exe`, `Image/dt/kh3d_first.{hed,pkg}`, `Image/SettingMenu.{hed,pkg}`, `STEAM/KH3D/KH3D_ReSource/movie/dt/`).
- **Direct launcher bypass**: writes `steam_appid.txt` (`2552440`) automatically (plus executable `launch-ddd.sh` on Linux) and launches `KINGDOM HEARTS Dream Drop Distance.exe` directly on Windows so you never hit a blank official launcher after cleanup. Creates desktop shortcuts (`.desktop` on Linux, `.bat` on Windows).
- **Safe `config28.dat` binary editor**: reads/writes the exact **508-byte** file with `SET-` magic validation, preserves unknown bytes and key/gamepad bindings (resolution, display mode, 4 audio channels `0–10`), and creates a timestamped `.bak` backup before every write.
- **Mods & QoL** (details in [mods/README.md](mods/README.md)):
  - Reversible intro movie skip (`OPV.mp4` / `opu.mp4` renamed to `.disabled`).
  - Proton / Linux launch presets in `launch-ddd.sh`: `DXVK_FRAME_RATE=60`, `WINEDLLOVERRIDES='dinput8=n,b'`, `MANGOHUD=1`, `gamemoderun`.
  - Local `droplight-mods/` manager with a starter [droplight-qol-starter.lua](mods/droplight-qol-starter.lua) template (Steam detection `0x7F7041`) for **OpenKH LuaBackend** (`dinput8.dll`), plus curated community links.

### 3. Unified Save Manager (3DS Recomp + Steam)

- **Timestamped Dump / Export** to any folder (defaults to `Downloads`).
- **Import from external dump** with an automatic **`pre-import` safety snapshot** before overwriting anything.
- **Manual snapshots, restore, and delete** with path/overlap protection.
- **Formats supported**:
  - **3DS Recomp**: decrypted save files (default Title ID `0004000000095500`) directly compatible with **Checkpoint**, **JKSM**, **Citra**, **Azahar**, and **Zakuro**.
  - **Steam**: `config28.dat` + `KH3DHD_*` save files.

---

## Download & Installation

Download prebuilt all-in-one binaries from [**GitHub Releases (`v0.3.0`)**](https://github.com/ataurinesber/droplight-kh3d/releases):

### Windows
- **All-in-One ZIP (`.zip`, recommended)**: download `DropLight-KH3D-windows-x64-allinone.zip`, extract anywhere, and run `droplight-kh3d.exe` — includes `3dsrecomp.exe` and patched `zakuro.exe`.
- **NSIS installer (`.exe`)**: download `DropLight-KH3D-windows-x64-setup.exe`, run the installer, and launch **DropLight KH3D** from the Start Menu (bundles `3dsrecomp.exe` and patched `zakuro.exe`).
- **Standalone portable binary (`.exe`)**: download `DropLight-KH3D-windows-x64-portable.exe` (auto-downloads `3dsrecomp.exe` and `zakuro.exe` on first use).

### Linux
- **All-in-One AppImage (`.AppImage`)**: bundles `3dsrecomp` and patched `zakuro`:
  ```bash
  chmod +x DropLight-KH3D-linux-x86_64.AppImage
  ./DropLight-KH3D-linux-x86_64.AppImage
  ```

---

## Feature Matrix

| Feature | 3DS Recomp (`3dsrecomp` + `zakuro`) | Steam Port (`2552440`) | Linux | Windows |
| :--- | :---: | :---: | :---: | :---: |
| Native ARM11 → C recompilation & gameplay | Yes | — | Yes | Yes |
| FXAA 3.11 + Fused 1-screen + Mini-HUD + no-touch PC controls | Yes | — | Yes (Vulkan / OpenGL) | Yes (Vulkan / OpenGL) |
| ~19 GB cleanup (`0.2`, `χ Back Cover`, `Launcher28`, `Engine`) | — | Yes | Yes (native & Flatpak) | Yes |
| Official launcher bypass | — | Yes | Yes (`launch-ddd.sh`) | Yes (direct EXE + `steam_appid.txt`) |
| Safe `config28.dat` editor (508 B, `.bak`) | — | Yes | Yes | Yes |
| Reversible intro skip + OpenKH Lua mods | — | Yes | Yes (`dinput8=n,b`) | Yes (`dinput8.dll`) |
| Proton presets (`60 FPS`, `MangoHud`, `GameMode`) | — | Yes | Yes | — |
| Save manager (dump, `pre-import` import, snapshots) | Yes (Checkpoint / JKSM / Citra / Azahar / Zakuro) | Yes (`config28.dat`, `KH3DHD_*`) | Yes | Yes |

---

## 3DS Recomp Quick Start

To build the `3dsrecomp` + `zakuro` toolchain with the DropLight patch ([recomp/patches/zakuro-droplight.patch](recomp/patches/zakuro-droplight.patch)):

1. **Prerequisites**: Rust (`cargo` stable), `git`, C/C++ compiler (`gcc`/`clang` on Linux, MSVC on Windows), and CMake.
2. **Build `3dsrecomp`**:
   ```bash
   git clone https://github.com/fearkov/3dsrecomp.git
   cd 3dsrecomp
   cargo build --release
   ```
3. **Clone, patch, and build `zakuro`**:
   ```bash
   git clone https://github.com/fearkov/zakuro.git
   cd zakuro
   git apply /path/to/droplight-kh3d/recomp/patches/zakuro-droplight.patch
   cargo build --release
   ```
4. **In DropLight KH3D**:
   - Open the **3DS Recomp** tab and set the paths to `3dsrecomp` and `zakuro` (or place them in `~/.local/bin`, `~/.cargo/bin`, `%LOCALAPPDATA%\DropLight\`, or your `PATH`).
   - Select your legal decrypted dump (`.3ds`, `.cci`, `.cxi`, `.cia`), configure Zakuro (`FXAA`, `Fused 1-screen (PC HUD)` or `1-screen + Mini-HUD`, `No-touch PC controls`), then run Analyze → Recompile → Launch.

*(A native C override template is also included in [recomp/overrides/kh3d_overrides.c](recomp/overrides/kh3d_overrides.c) for `3dsrecomp build ... --overrides`.)*

---

## Warnings & Legal

- **Steam — Verify integrity**: after removing `0.2 Birth by Sleep`, `χ Back Cover`, `Launcher28`, and `Engine`, **never** run *"Verify integrity of game files"* in Steam, or Steam will re-download ~19 GB.
- **Zero copyrighted content**: this repository contains **no ROMs**, **no Nintendo keys**, **no Square Enix / Disney binaries or assets**, and **no generated C code**. You must legally own the game (Steam copy or personal decrypted 3DS cartridge dump).
- **License**: released under the **MIT** license — see [LICENSE](LICENSE).

---

## Build from Source

Prerequisites: **Node.js 22+**, **Rust stable**, and on Linux the Tauri v2 system libraries (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libgtk-3-dev`, `libsoup-3.0-dev`, `libssl-dev`).

```bash
python3 scripts/generate_icons.py
npm ci
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
npx tauri build
```

Generated artifacts are placed in `src-tauri/target/release/` (standalone binary with `npx tauri build --no-bundle`, Linux AppImage and Windows NSIS installer with `npx tauri build`).
