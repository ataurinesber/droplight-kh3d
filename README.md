# DropLight · KH3D

[![Build](https://github.com/ataurinesber/droplight-kh3d/actions/workflows/build.yml/badge.svg)](https://github.com/ataurinesber/droplight-kh3d/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/ataurinesber/droplight-kh3d?color=fde68a)](https://github.com/ataurinesber/droplight-kh3d/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-fde68a.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/Platforms-Linux%20AppImage%20%7C%20Windows%20.exe-5eead4)

> **EN Summary:** **DropLight KH3D** is a lightweight cross-platform launcher & manager (**Tauri v2 + Rust + system WebView**, ~3.5 MB binary with no bundled Chromium) inspired by **Dusklight** for *Kingdom Hearts Dream Drop Distance* across two modes:
> 1. **Steam Mode (KH HD 2.8, AppID `2552440`)**: strips ~19 GB (`0.2 Birth by Sleep`, `χ Back Cover`, `Launcher28`, `Engine`) using a strict allowlist with protected core files, bypasses the official launcher, safely edits `config28.dat` (508 B, `SET-` magic, `.bak` backup), manages QoL mods & Proton options, and backs up saves.
> 2. **3DS Native Recompilation Mode (`3dsrecomp` + `zakuro`)**: 100% legal workflow using your own decrypted dump (`.3ds`/`.cci`/`.cxi`/`.cia`), with [zakuro-droplight.patch](recomp/patches/zakuro-droplight.patch) adding **FXAA 3.11**, **Fused 1-screen mode** (translucent PC HUD + controller/keyboard centered touch menu), **1-screen + Mini-HUD**, and **no-touch PC controls**.
> 3. **Full Save Manager**: timestamped dumps/exports, imports with automatic `pre-import` safety snapshot, and restore/delete for both **Steam** and **3DS Recomp** (compatible with Checkpoint, JKSM, Citra, Azahar, and Zakuro).

---

## Présentation

**DropLight KH3D** est un launcher et gestionnaire léger multiplateforme (**Linux & Windows**) inspiré de **Dusklight**, dédié à *Kingdom Hearts Dream Drop Distance*.

Construit avec **Tauri v2 + Rust + WebView système** (`opt-level = "z"`, `lto = true`, `strip = true`, zéro Chromium embarqué, binaire d'environ **3,5 Mo**), il propose une interface bilingue **FR / EN** et unifie deux façons de jouer :

### 1. Mode Steam (`KINGDOM HEARTS HD 2.8 Final Chapter Prologue`, AppID `2552440`)

- **Auto-détection Steam** : Linux (natif et Flatpak), Windows (`libraryfolders.vdf` multi-disques) et sélection manuelle.
- **Nettoyage automatique (~19 Go libérés)** : aperçu des tailles et suppression sur **allowlist stricte** uniquement :
  - `KINGDOM HEARTS 0.2 Birth by Sleep`
  - `STEAM/KH3D/Launcher` (*χ Back Cover*)
  - `Image/Launcher28.pkg` + `Image/Launcher28.hed`
  - `Engine`
  - Protection systématique des fichiers requis (`KINGDOM HEARTS Dream Drop Distance.exe`, `steam_api64.dll`, `WaitTitleProject.exe`, `Image/dt/kh3d_first.{hed,pkg}`, `Image/SettingMenu.{hed,pkg}`, `STEAM/KH3D/KH3D_ReSource/movie/dt/`).
- **Bypass du launcher officiel** : génère `steam_appid.txt` (`2552440`) et, sous Linux, `launch-ddd.sh` (compatible Steam natif & Flatpak) ; sous Windows, lancement direct de `KINGDOM HEARTS Dream Drop Distance.exe` ou via Steam. Raccourci `.desktop` (Linux) / `.bat` (Windows).
- **Éditeur binaire sûr `config28.dat`** : lecture/écriture des **508 octets** avec vérification du magic `SET-`, préservation des octets inconnus et des mappings clavier/manette (résolution, mode d'affichage, 4 canaux audio `0–10`), et **backup `.bak` horodaté automatique** avant chaque écriture.
- **Mods & QoL** (détails dans [mods/README.md](mods/README.md)) :
  - Skip réversible des vidéos d'intro (`OPV.mp4` / `opu.mp4` renommées en `.disabled`).
  - Presets Proton / Linux dans `launch-ddd.sh` : `DXVK_FRAME_RATE=60`, `WINEDLLOVERRIDES='dinput8=n,b'`, `MANGOHUD=1`, `gamemoderun`.
  - Gestionnaire `droplight-mods/` avec modèle [droplight-qol-starter.lua](mods/droplight-qol-starter.lua) (détection Steam `0x7F7041`) pour **OpenKH LuaBackend** (`dinput8.dll`) et catalogue de liens communautaires (No Drop Gauge, Custom Drop Gauge Settings, KH3D 60 FPS Cutscenes, SteamAnyAspectRatioMods).

### 2. Mode 3DS Recompilation native (`3dsrecomp` + `zakuro`)

- **100 % légal** : chaque utilisateur fournit son propre dump légal déchiffré (`.3ds`, `.cci`, `.cxi`, `.cia`), analysé et recompilé en natif (ARM11 → C) via `3dsrecomp` puis exécuté avec `zakuro` (détails dans [recomp/README.md](recomp/README.md)).
- **Patch [recomp/patches/zakuro-droplight.patch](recomp/patches/zakuro-droplight.patch)** :
  - **FXAA 3.11** post-process dans les backends Vulkan (`present.frag`) et OpenGL (`gl.rs`), activable via `filter = "fxaa"`.
  - **Mode 1 écran fusionné (`fused_pc`)** : plein écran sur l'écran du haut, **HUD PC translucide** discret en haut à droite, et **menu tactile centré** ouvrable à la volée et navigable à la manette ou au clavier (curseur stick/flèches, `A`/`Entrée` pour cliquer, `V`/`X` pour glisser, `B`/`²`/`L3`/`Éch` pour fermer).
  - **Mode 1 écran + Mini-HUD (`single_hud`)** : écran du haut plein cadre avec incrustation PIP de l'écran du bas en bas à droite (bascule `F6` ↔ écran haut seul).
  - **Contrôles PC sans tactile (`no_touch_controls = true`)** :

| Raccourci Clavier | Raccourci Manette | Action |
| :--- | :--- | :--- |
| `²` / `F4` | `L3` (clic stick gauche) | Ouvrir/fermer le menu tactile centré en mode 1 écran fusionné *(hors mode fusionné, maintenir `²` pour afficher l'écran du bas)* |
| `F6` | — | Afficher/masquer le HUD translucide (1 écran fusionné) ou basculer `1 écran + Mini-HUD` ↔ `Écran haut seul` |
| `F10` | — | Basculer écran haut / écran bas |
| `F11` | — | Plein écran |
| `5` | `ZL + Y` | Spirit Link 1 |
| `6` | `ZL + B` | Spirit Link 2 |
| `7` | `ZL + X` | Drop rapide |
| `V` | `ZL + A` | Altération du réel (glissement tactile vertical) |

### 3. Gestion complète des sauvegardes (Steam + 3DS Recomp)

- **Dump / Export horodaté** vers le dossier de votre choix (par défaut `Téléchargements` / `Downloads`).
- **Import depuis un dossier externe** avec création automatique d'un **snapshot de sécurité `pre-import`** avant tout écrasement.
- **Snapshots manuels, restauration et suppression sécurisées**.
- **Compatibilité** :
  - **Steam** : `config28.dat` + fichiers `KH3DHD_*`.
  - **3DS Recomp** : sauvegardes déchiffrées (Title ID par défaut `0004000000095500`) compatibles **Checkpoint**, **JKSM**, **Citra**, **Azahar** et **Zakuro**.

---

## Téléchargement & Installation

Téléchargez les binaires précompilés depuis la page [**GitHub Releases (`v0.2.0`)**](https://github.com/ataurinesber/droplight-kh3d/releases) :

### Windows
- **Installateur NSIS (`.exe`)** : téléchargez `DropLight-KH3D-windows-x64-setup.exe`, exécutez l'installateur et lancez **DropLight KH3D** depuis le menu Démarrer.
- **Binaire portable (`.exe`)** : téléchargez `DropLight-KH3D-windows-x64-portable.exe`, placez-le dans le dossier de votre choix et lancez-le directement (requiert WebView2, préinstallé sur Windows 10/11).

### Linux
- **AppImage (`.AppImage`)** :
  ```bash
  chmod +x DropLight-KH3D-linux-x86_64.AppImage
  ./DropLight-KH3D-linux-x86_64.AppImage
  ```

---

## Tableau comparatif des modes & plateformes

| Fonctionnalité | Mode Steam (`2552440`) | Mode 3DS Recomp (`3dsrecomp` + `zakuro`) | Linux | Windows |
| :--- | :---: | :---: | :---: | :---: |
| Nettoyage ~19 Go (`0.2`, `χ Back Cover`, `Launcher28`, `Engine`) | Oui | — | Oui (natif & Flatpak) | Oui |
| Bypass launcher officiel | Oui (`steam_appid.txt` + `launch-ddd.sh`) | — | Oui (`launch-ddd.sh`) | Oui (lancement direct / Steam) |
| Éditeur `config28.dat` (508 o, `.bak`) | Oui | — | Oui | Oui |
| Skip intro réversible + mods Lua OpenKH | Oui | — | Oui (`dinput8=n,b`) | Oui (`dinput8.dll`) |
| Presets Proton (`60 FPS`, `MangoHud`, `GameMode`) | Oui | — | Oui | — |
| Recompilation ARM11 → C (`3dsrecomp`) + jeu natif (`zakuro`) | — | Oui | Oui | Oui |
| FXAA 3.11 + 1 écran fusionné + Mini-HUD + contrôles sans tactile | — | Oui | Oui (Vulkan / OpenGL) | Oui (Vulkan / OpenGL) |
| Gestion sauvegardes (dump, import `pre-import`, snapshots) | Oui (`config28.dat`, `KH3DHD_*`) | Oui (Checkpoint / JKSM / Citra / Azahar / Zakuro) | Oui | Oui |

---

## Guide rapide 3DS Recomp

Pour compiler la chaîne `3dsrecomp` + `zakuro` avec le patch DropLight ([recomp/patches/zakuro-droplight.patch](recomp/patches/zakuro-droplight.patch)) :

1. **Prérequis** : Rust (`cargo` stable), `git`, compilateur C/C++ (`gcc`/`clang` sous Linux, MSVC sous Windows) et CMake.
2. **Compiler `3dsrecomp`** :
   ```bash
   git clone https://github.com/fearkov/3dsrecomp.git
   cd 3dsrecomp
   cargo build --release
   ```
3. **Cloner, patcher et compiler `zakuro`** :
   ```bash
   git clone https://github.com/fearkov/zakuro.git
   cd zakuro
   git apply /chemin/vers/droplight-kh3d/recomp/patches/zakuro-droplight.patch
   cargo build --release
   ```
4. **Dans DropLight KH3D** :
   - Ouvrez l'onglet **3DS Recomp**, indiquez les chemins vers `3dsrecomp` et `zakuro` (ou placez-les dans `~/.local/bin`, `~/.cargo/bin` ou le `PATH`).
   - Sélectionnez votre dump légal déchiffré (`.3ds`, `.cci`, `.cxi`, `.cia`), ajustez la configuration Zakuro (filtre `FXAA`, disposition `1 écran fusionné (PC HUD)` ou `1 écran + Mini-HUD`, `Contrôles PC sans tactile`), puis lancez l'analyse, la compilation et le jeu.

*(Une base d'overrides C natifs est également disponible dans [recomp/overrides/kh3d_overrides.c](recomp/overrides/kh3d_overrides.c) pour `3dsrecomp build ... --overrides`.)*

---

## Avertissements & Légalité

- **Steam — Vérification d'intégrité** : après avoir supprimé `0.2 Birth by Sleep`, `χ Back Cover`, `Launcher28` et `Engine`, **ne lancez jamais** *« Vérifier l'intégrité des fichiers du jeu »* dans Steam, sans quoi Steam retéléchargera les ~19 Go supprimés.
- **Zéro contenu copyrighté** : ce dépôt ne contient **aucune ROM**, **aucune clé Nintendo**, **aucun binaire ou asset Square Enix / Disney / Dusklight**, ni aucun code C généré. Vous devez posséder légalement le jeu (version Steam ou cartouche/dump 3DS personnel déchiffré).
- **Licence** : distribué sous licence **MIT** — voir [LICENSE](LICENSE).

---

## Compiler depuis les sources

Prérequis : **Node.js 22+**, **Rust stable** et, sous Linux, les dépendances système Tauri v2 (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libgtk-3-dev`, `libsoup-3.0-dev`, `libssl-dev`).

```bash
python3 scripts/generate_icons.py
npm ci
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
npx tauri build
```

Les artefacts générés se trouvent dans `src-tauri/target/release/` (binaire sans bundle avec `npx tauri build --no-bundle`, AppImage sous Linux et installateur NSIS `.exe` sous Windows avec `npx tauri build`).
