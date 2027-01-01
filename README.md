# DropLight · KH3D

Launcher & gestionnaire multiplateforme (**Linux & Windows**) inspiré de **Dusklight** pour **Kingdom Hearts Dream Drop Distance HD** (Steam AppID `2552440`).

Conçu pour prendre le **minimum de place sur le disque et en RAM** (Tauri v2 + Rust + WebView système, binaire strippé `opt-level = "z"` + `lto = true`, zéro Chromium embarqué).

## Fonctionnalités

- **Nettoyage automatique (~19 Go libérés)** : supprime `KINGDOM HEARTS 0.2 Birth by Sleep`, `STEAM/KH3D/Launcher` (*χ Back Cover*), `Image/Launcher28.{pkg,hed}` et `Engine` avec aperçu exact des tailles, liste d'autorisation stricte (jamais de suppression hors allowlist) et protection de `SettingMenu.pkg` / `WaitTitleProject.exe` / `kh3d_*.pkg`.
- **Bypass du launcher officiel** : crée `steam_appid.txt` (`2552440`) et `launch-ddd.sh` (Linux, compatible sandbox Flatpak Steam) pour démarrer `KINGDOM HEARTS Dream Drop Distance.exe` directement via Steam + Proton.
- **Éditeur `config28.dat`** : lit/écrit les 508 octets en préservant tous les champs inconnus et mappings clavier/manette (résolution, mode d'affichage brut, 4 canaux audio 0–10), avec sauvegarde `.bak` horodatée automatique.
- **Mods & QoL** : skip réversible des vidéos d'intro (`OPV.mp4` / `opu.mp4`), options Proton/Linux (`DXVK_FRAME_RATE=60`, `dinput8=n,b`, `MangoHud`, `GameMode`), gestionnaire `droplight-mods/`, modèle Lua OpenKH et catalogue communautaire.
- **Sauvegardes** : snapshots horodatés de `config28.dat` et `KH3DHD_*`, restauration et suppression sécurisées.
- **Auto-détection Steam** : Linux Flatpak, Linux natif, Windows (`libraryfolders.vdf` multi-disques) + sélection manuelle + raccourci `.desktop` / `.bat`.
- **UI bilingue FR / EN** inspirée de la palette **Dusklight** (`#0c0a09`, `#1c1917`, `#fde68a`, `#5eead4`).

## Deux modes disponibles

- **Mode Steam (KH HD 2.8)** : nettoyage de `0.2 Birth by Sleep`, `χ Back Cover`, `Launcher28` et `Engine` (~19 Go libérés), bypass du launcher officiel, éditeur `config28.dat`, mods QoL et sauvegardes.
- **Mode ROM 3DS · Recompilation native** : inspiré de Dusklight, accepte votre propre dump légal déchiffré (`.3ds` / `.cci` / `.cxi` / `.cia`), analyse & recompile ARM11→C via `3dsrecomp` + `zakuro` (patché avec **FXAA**, **mode 1 écran + Mini-HUD**, et **contrôles PC sans tactile** dans `recomp/patches/zakuro-droplight.patch`).

## Avertissements

- Aucun fichier copyrighté Square Enix / Disney / Dusklight n'est inclus. Vous devez posséder le jeu sur Steam.
- Après suppression des 2 autres jeux, **ne lancez pas** « Vérifier l'intégrité des fichiers » dans Steam (sinon il retélécharge ~19 Go).

## Développement

```bash
python3 scripts/generate_icons.py
npm install
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
npx tauri build --no-bundle
```
