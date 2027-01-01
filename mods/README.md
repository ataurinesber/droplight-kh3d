# Mods compatibles (KH Dream Drop Distance HD)

DropLight intègre deux types de tweaks :

1. **Tweaks natifs sans dépendance externe** (réversibles) :
   - Suppression des vidéos d'intro (`OPV.mp4` / `opu.mp4` renommées en `.disabled`).
   - Bypass du launcher officiel (`steam_appid.txt` = `2552440` + `launch-ddd.sh` sous Linux).
   - Presets Proton/Linux (`DXVK_FRAME_RATE=60`, `WINEDLLOVERRIDES=dinput8=n,b`, `MANGOHUD=1`, `gamemoderun`).

2. **Scripts Lua mémoire** (`droplight-mods/`) :
   - Nécessitent [OpenKH LuaBackend](https://github.com/OpenKH/OpenKh) (`dinput8.dll`) dans le dossier du jeu.
   - Sous Linux/Proton, activer le toggle `dinput8=n,b` dans **Mods & QoL** puis cliquer sur **Appliquer au launcher**.
   - `droplight-qol-starter.lua` est fourni comme modèle propre de détection Steam (`0x7F7041`).

Liens communautaires vérifiés (à installer manuellement, aucune asset tierce redistribuée) :
- **No Drop Gauge** : `https://www.nexusmods.com/kingdomheartsdreamdropdistancehd/mods/7`
- **Custom Drop Gauge Settings** : `https://www.nexusmods.com/kingdomheartsdreamdropdistancehd/mods/46`
- **KH3D 60 FPS Cutscenes** : `https://www.nexusmods.com/kingdomheartsdreamdropdistancehd/mods/62`
- **SteamAnyAspectRatioMods (KH_ARFix)** : `https://github.com/TLin-Y/SteamAnyAspectRatioMods`
