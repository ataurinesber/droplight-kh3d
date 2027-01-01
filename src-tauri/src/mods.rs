use std::{fs, path::Path};

pub const BUILTIN_MOD_NAME: &str = "droplight-qol-starter.lua";
pub const BUILTIN_MOD_CONTENT: &str = r#"LUAGUI_NAME = "DropLight QoL Starter"
LUAGUI_AUTH = "DropLight"
LUAGUI_DESC = "Minimal Steam detection template for OpenKH LuaBackend (KH Dream Drop Distance HD). Add your own hooks safely."

local IS_STEAM_ADDR = 0x7F7041
local STEAM_SIG = 0x7265737563697065
local active = false

function _OnInit()
  if ReadLong(IS_STEAM_ADDR) == STEAM_SIG then
    active = true
    ConsolePrint("DropLight QoL Starter: KH3D Steam detected.")
  else
    ConsolePrint("DropLight QoL Starter: Steam signature not found.")
  end
end

function _OnFrame()
  if not active then return end
end
"#;

pub fn set_skip_intro(game: &Path, enabled: bool) -> Result<(), String> {
    let dir = game.join("STEAM/KH3D/KH3D_ReSource/movie/dt");
    if !dir.is_dir() {
        return Err("Dossier des cinématiques introuvable".into());
    }
    for name in ["OPV.mp4", "opu.mp4"] {
        let original = dir.join(name);
        let disabled = dir.join(format!("{name}.disabled"));
        if enabled && original.exists() {
            fs::rename(original, disabled).map_err(|e| e.to_string())?;
        } else if !enabled && disabled.exists() {
            fs::rename(disabled, original).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn launch_script(options: &[String]) -> String {
    let mut lines = String::from(
        "#!/usr/bin/env bash\nset -e\nargs=()\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    *\"KINGDOM HEARTS HD 2.8 Final Chapter Prologue.exe\")\n      args+=(\"${arg%KINGDOM HEARTS HD 2.8 Final Chapter Prologue.exe}KINGDOM HEARTS Dream Drop Distance.exe\") ;;\n    *\"KINGDOM HEARTS HD 2.8 Launcher.exe\")\n      args+=(\"${arg%KINGDOM HEARTS HD 2.8 Launcher.exe}KINGDOM HEARTS Dream Drop Distance.exe\") ;;\n    *)\n      args+=(\"$arg\") ;;\n  esac\ndone\n",
    );
    let mut gamemode = false;
    for opt in options {
        match opt.as_str() {
            "fps60" => lines.push_str("export DXVK_FRAME_RATE=60\n"),
            "dinput8" => lines.push_str("export WINEDLLOVERRIDES='dinput8=n,b'\n"),
            "mangohud" => lines.push_str("export MANGOHUD=1\n"),
            "gamemode" => gamemode = true,
            _ => {}
        }
    }
    if gamemode {
        lines.push_str("exec gamemoderun \"${args[@]}\"\n");
    } else {
        lines.push_str("exec \"${args[@]}\"\n");
    }
    lines
}

pub fn install_bypass(game: &Path, options: &[String]) -> Result<(), String> {
    fs::write(game.join("steam_appid.txt"), "2552440\n").map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::PermissionsExt;
        let p = game.join("launch-ddd.sh");
        fs::write(&p, launch_script(options)).map_err(|e| e.to_string())?;
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = options;
    Ok(())
}

pub fn install_builtin_mod(game: &Path) -> Result<String, String> {
    let dir = game.join("droplight-mods");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join(BUILTIN_MOD_NAME);
    fs::write(&dest, BUILTIN_MOD_CONTENT).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn intro_toggle_reversible() {
        let t = tempdir().unwrap();
        let d = t.path().join("STEAM/KH3D/KH3D_ReSource/movie/dt");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("OPV.mp4"), b"v").unwrap();
        set_skip_intro(t.path(), true).unwrap();
        assert!(d.join("OPV.mp4.disabled").exists());
        set_skip_intro(t.path(), false).unwrap();
        assert!(d.join("OPV.mp4").exists());
    }

    #[test]
    fn script_places_exports_before_gamemoderun() {
        let s = launch_script(&[
            "gamemode".into(),
            "fps60".into(),
            "dinput8".into(),
            "mangohud".into(),
        ]);
        let exec_idx = s.find("exec gamemoderun").unwrap();
        assert!(s.find("DXVK_FRAME_RATE=60").unwrap() < exec_idx);
        assert!(s.find("WINEDLLOVERRIDES").unwrap() < exec_idx);
        assert!(s.find("MANGOHUD=1").unwrap() < exec_idx);
        assert!(s.contains("Dream Drop Distance.exe"));
    }
}
