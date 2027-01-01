# DropLight · KH3D

[![Build](https://github.com/ataurinesber/droplight-kh3d/actions/workflows/build.yml/badge.svg)](https://github.com/ataurinesber/droplight-kh3d/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/ataurinesber/droplight-kh3d?color=fde68a)](https://github.com/ataurinesber/droplight-kh3d/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-fde68a.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/Platforms-Linux%20AppImage%20%7C%20Windows%20.exe-5eead4)

[English](README.md) | **Français**

---

## Présentation

**DropLight KH3D** est un launcher et gestionnaire léger multiplateforme (**Linux & Windows**) dédié à *Kingdom Hearts Dream Drop Distance*.

Construit avec **Tauri v2 + Rust + WebView système** (`opt-level = "z"`, `lto = true`, `strip = true`, zéro Chromium embarqué, binaire d'environ **3,5 Mo**), il détecte automatiquement la langue du système (**français** sur un système FR, **anglais** par défaut ailleurs) avec bascule manuelle `FR / EN`, et unifie deux modes :

### 1. Recompilation 3DS native (`3dsrecomp` + `zakuro`) — Mode principal (Tout-en-un)

- **1 clic, zéro manipulation** : `3dsrecomp` et le runtime `zakuro` patché (licence MIT) sont directement inclus dans l'installateur Windows, le ZIP tout-en-un et l'AppImage Linux (et téléchargés automatiquement si vous utilisez le binaire portable seul). Si votre PC n'a pas de compilateur C, DropLight télécharge automatiquement **Zig 0.17.0** portable (SHA-256 vérifié, sans droits admin). Sélectionnez simplement votre dump légal déchiffré (`.3ds`, `.cci`, `.cxi`, `.cia`) et cliquez **Recompiler & Jouer**.
- **Patch inclus [recomp/patches/zakuro-droplight.patch](recomp/patches/zakuro-droplight.patch)** :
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

### 2. Portage Steam (`KINGDOM HEARTS HD 2.8 Final Chapter Prologue`, AppID `2552440`) — Mode secondaire

- **Auto-détection Steam** : Linux (natif et Flatpak), Windows (`libraryfolders.vdf` multi-disques), détection d'installation Steam en cours et sélection manuelle.
- **Nettoyage automatique (~19 Go libérés)** : aperçu des tailles et suppression sur **allowlist stricte** uniquement :
  - `KINGDOM HEARTS 0.2 Birth by Sleep`
  - `STEAM/KH3D/Launcher` (*χ Back Cover*)
  - `Image/Launcher28.pkg` + `Image/Launcher28.hed`
  - `Engine`
  - Protection systématique des fichiers requis (`KINGDOM HEARTS Dream Drop Distance.exe`, `steam_api64.dll`, `WaitTitleProject.exe`, `Image/dt/kh3d_first.{hed,pkg}`, `Image/SettingMenu.{hed,pkg}`, `STEAM/KH3D/KH3D_ReSource/movie/dt/`).
- **Bypass direct du launcher officiel** : génère `steam_appid.txt` (`2552440`) automatiquement (et `launch-ddd.sh` exécutable sous Linux) et lance `KINGDOM HEARTS Dream Drop Distance.exe` directement sous Windows pour éviter tout écran blanc du launcher officiel après nettoyage. Raccourci `.desktop` (Linux) / `.bat` (Windows).
- **Éditeur binaire sûr `config28.dat`** : lecture/écriture des **508 octets** avec vérification du magic `SET-`, préservation des octets inconnus et des mappings clavier/manette (résolution, mode d'affichage, 4 canaux audio `0–10`), et **backup `.bak` horodaté automatique** avant chaque écriture.
- **Mods & QoL** (détails dans [mods/README.md](mods/README.md)) :
  - Skip réversible des vidéos d'intro (`OPV.mp4` / `opu.mp4` renommées en `.disabled`).
  - Presets Proton / Linux dans `launch-ddd.sh` : `DXVK_FRAME_RATE=60`, `WINEDLLOVERRIDES='dinput8=n,b'`, `MANGOHUD=1`, `gamemoderun`.
  - Gestionnaire `droplight-mods/` avec modèle [droplight-qol-starter.lua](mods/droplight-qol-starter.lua) (détection Steam `0x7F7041`) pour **OpenKH LuaBackend** (`dinput8.dll`) et liens communautaires vérifiés.

### 3. Gestion unifiée des sauvegardes (3DS Recomp + Steam)

- **Dump / Export horodaté** vers le dossier de votre choix (par défaut `Téléchargements` / `Downloads`).
- **Import depuis un dossier externe** avec création automatique d'un **snapshot de sécurité `pre-import`** avant tout écrasement.
- **Snapshots manuels, restauration et suppression sécurisées**.
- **Compatibilité** :
  - **3DS Recomp** : sauvegardes déchiffrées (Title ID par défaut `0004000000095500`) directement compatibles **Checkpoint**, **JKSM**, **Citra**, **Azahar** et **Zakuro**.
  - **Steam** : `config28.dat` + fichiers `KH3DHD_*`.

---

## Téléchargement & Installation

Téléchargez les binaires tout-en-un depuis [**GitHub Releases (`v0.3.0`)**](https://github.com/ataurinesber/droplight-kh3d/releases) :

### Windows
- **ZIP tout-en-un (`.zip`, recommandé)** : téléchargez `DropLight-KH3D-windows-x64-allinone.zip`, extrayez où vous voulez et lancez `droplight-kh3d.exe` — inclut `3dsrecomp.exe` et `zakuro.exe` patché.
- **Installateur NSIS (`.exe`)** : téléchargez `DropLight-KH3D-windows-x64-setup.exe`, exécutez l'installateur et lancez **DropLight KH3D** depuis le menu Démarrer (inclut `3dsrecomp.exe` et `zakuro.exe` patché).
- **Binaire portable seul (`.exe`)** : téléchargez `DropLight-KH3D-windows-x64-portable.exe` (télécharge automatiquement `3dsrecomp.exe` et `zakuro.exe` au premier clic).

### Linux
- **AppImage tout-en-un (`.AppImage`)** : inclut `3dsrecomp` et `zakuro` patché :
  ```bash
  chmod +x DropLight-KH3D-linux-x86_64.AppImage
  ./DropLight-KH3D-linux-x86_64.AppImage
  ```

---

## Tableau comparatif des modes & plateformes

| Fonctionnalité | 3DS Recomp (`3dsrecomp` + `zakuro`) | Portage Steam (`2552440`) | Linux | Windows |
| :--- | :---: | :---: | :---: | :---: |
| Recompilation ARM11 → C (`3dsrecomp`) + jeu natif (`zakuro`) | Oui | — | Oui | Oui |
| FXAA 3.11 + 1 écran fusionné + Mini-HUD + contrôles sans tactile | Oui | — | Oui (Vulkan / OpenGL) | Oui (Vulkan / OpenGL) |
| Nettoyage ~19 Go (`0.2`, `χ Back Cover`, `Launcher28`, `Engine`) | — | Oui | Oui (natif & Flatpak) | Oui |
| Bypass launcher officiel | — | Oui | Oui (`launch-ddd.sh`) | Oui (EXE direct + `steam_appid.txt`) |
| Éditeur `config28.dat` (508 o, `.bak`) | — | Oui | Oui | Oui |
| Skip intro réversible + mods Lua OpenKH | — | Oui | Oui (`dinput8=n,b`) | Oui (`dinput8.dll`) |
| Presets Proton (`60 FPS`, `MangoHud`, `GameMode`) | — | Oui | Oui | — |
| Gestion sauvegardes (dump, import `pre-import`, snapshots) | Oui (Checkpoint / JKSM / Citra / Azahar / Zakuro) | Oui (`config28.dat`, `KH3DHD_*`) | Oui | Oui |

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
   - Ouvrez l'onglet **3DS Recomp**, indiquez les chemins vers `3dsrecomp` et `zakuro` (ou placez-les dans `~/.local/bin`, `~/.cargo/bin`, `%LOCALAPPDATA%\DropLight\` ou le `PATH`).
   - Sélectionnez votre dump légal déchiffré (`.3ds`, `.cci`, `.cxi`, `.cia`), ajustez la configuration Zakuro (filtre `FXAA`, disposition `1 écran fusionné (PC HUD)` ou `1 écran + Mini-HUD`, `Contrôles PC sans tactile`), puis lancez l'analyse, la compilation et le jeu.

*(Une base d'overrides C natifs est également disponible dans [recomp/overrides/kh3d_overrides.c](recomp/overrides/kh3d_overrides.c) pour `3dsrecomp build ... --overrides`.)*

---

## Avertissements & Légalité

- **Steam — Vérification d'intégrité** : après avoir supprimé `0.2 Birth by Sleep`, `χ Back Cover`, `Launcher28` et `Engine`, **ne lancez jamais** *« Vérifier l'intégrité des fichiers du jeu »* dans Steam, sans quoi Steam retéléchargera les ~19 Go supprimés.
- **Zéro contenu copyrighté** : ce dépôt ne contient **aucune ROM**, **aucune clé Nintendo**, **aucun binaire ou asset Square Enix / Disney**, ni aucun code C généré. Vous devez posséder légalement le jeu (version Steam ou cartouche/dump 3DS personnel déchiffré).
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
