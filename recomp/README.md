# DropLight · Recompilation 3DS (100 % légal)

Ce dossier contient uniquement du **code original** et des **patchs open-source** :
- **Aucune ROM**, **aucun code C généré**, **aucune bibliothèque `.so`/`.dll`**, **aucune clé Nintendo**.
- Chaque utilisateur fournit son propre dump légal déchiffré (`.3ds`, `.cci`, `.cxi`, `.cia`) de *Kingdom Hearts 3D: Dream Drop Distance*.

## Contenu

- `patches/zakuro-droplight.patch` : patch léger appliqué à [fearkov/zakuro](https://github.com/fearkov/zakuro) ajoutant :
  - **FXAA** post-process (`present.frag` Vulkan + `gl.rs` OpenGL, `filter = "fxaa"`)
  - **Mode 1 écran + Mini-HUD PIP** (`layout = "single_hud"`, bascule `F6` ↔ `top_only`)
  - **Contrôles PC sans tactile** (`no_touch_controls = true`) : raccourcis clavier (`5`/`6`/`7`/`V`, maintien `²`) et manette (`ZL + Y/B/X/A`) pour Spirit Link, Drop, Reality Shift et peek écran du bas.
- `overrides/kh3d_overrides.c` : base propre pour les futurs overrides C natifs (`3dsrecomp --overrides`).
