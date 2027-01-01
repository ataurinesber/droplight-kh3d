use crate::steam::{SteamInfo, APP_ID};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default)]
    pub fps60: bool,
    #[serde(default)]
    pub dinput8: bool,
    #[serde(default)]
    pub mangohud: bool,
    #[serde(default)]
    pub gamemode: bool,
    #[serde(default)]
    pub custom_game_dir: Option<String>,
    #[serde(default)]
    pub rom_path: Option<String>,
    #[serde(default)]
    pub recomp_bin: Option<String>,
    #[serde(default)]
    pub zakuro_bin: Option<String>,
}

fn default_lang() -> String {
    "auto".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: default_lang(),
            fps60: false,
            dinput8: false,
            mangohud: false,
            gamemode: false,
            custom_game_dir: None,
            rom_path: None,
            recomp_bin: None,
            zakuro_bin: None,
        }
    }
}

pub fn settings_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("droplight-kh3d")
        .join("droplight-settings.json")
}

pub fn load_settings() -> Settings {
    fs::read(settings_path())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_settings(s: &Settings) -> Result<(), String> {
    let p = settings_path();
    fs::create_dir_all(p.parent().ok_or("Chemin config invalide")?).map_err(|e| e.to_string())?;
    fs::write(p, serde_json::to_vec_pretty(s).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

pub fn launch(info: &SteamInfo, via_steam: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        if !via_steam {
            let game = info.game_dir.as_ref().ok_or("Installation introuvable")?;
            let appid = game.join("steam_appid.txt");
            if !appid.is_file() {
                fs::write(&appid, format!("{APP_ID}\n")).map_err(|e| e.to_string())?;
            }
            Command::new(game.join("KINGDOM HEARTS Dream Drop Distance.exe"))
                .current_dir(game)
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        Command::new("cmd")
            .args(["/C", "start", "", &format!("steam://rungameid/{APP_ID}")])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        if via_steam {
            return Err("Lancement direct disponible sous Windows".into());
        }
        let res = if info.kind == "flatpak" {
            Command::new("flatpak")
                .args(["run", "com.valvesoftware.Steam", "-applaunch", APP_ID])
                .spawn()
        } else {
            Command::new("steam")
                .args(["-applaunch", APP_ID])
                .spawn()
        };
        res.map(|_| ()).map_err(|e| e.to_string())
    }
}

pub fn open_path(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let r = {
        let s = path.to_string_lossy().replace('/', "\\");
        let clean = s.strip_prefix(r"\\?\").unwrap_or(&s);
        Command::new("explorer").arg(clean).spawn()
    };
    #[cfg(target_os = "macos")]
    let r = Command::new("open").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = Command::new("xdg-open").arg(path).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("URL https requise".into());
    }
    #[cfg(target_os = "windows")]
    let r = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(target_os = "macos")]
    let r = Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = Command::new("xdg-open").arg(url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

pub fn launch_option(info: &SteamInfo) -> String {
    if let Some(ref g) = info.game_dir {
        #[cfg(windows)]
        {
            return format!(
                "\"{}\" %command%",
                g.join("KINGDOM HEARTS Dream Drop Distance.exe").display()
            );
        }
        #[cfg(not(windows))]
        {
            let p = g.join("launch-ddd.sh").to_string_lossy().replace('\'', "'\\''");
            return format!("'{p}' %command%");
        }
    }
    "%command%".into()
}

pub fn create_shortcut(info: &SteamInfo) -> Result<PathBuf, String> {
    let g = info.game_dir.as_ref().ok_or("Installation introuvable")?;
    #[cfg(target_os = "linux")]
    {
        let p = dirs::home_dir()
            .ok_or("Home introuvable")?
            .join(".local/share/applications/droplight-kh3d.desktop");
        fs::create_dir_all(p.parent().ok_or("Chemin invalide")?).map_err(|e| e.to_string())?;
        let exec = if info.kind == "flatpak" {
            format!("flatpak run com.valvesoftware.Steam -applaunch {APP_ID}")
        } else {
            format!("steam -applaunch {APP_ID}")
        };
        let icon = info
            .root
            .as_ref()
            .map(|r| r.join(format!("appcache/librarycache/{APP_ID}/logo.png")))
            .filter(|i| i.is_file())
            .map(|i| format!("Icon={}\n", i.display()))
            .unwrap_or_default();
        fs::write(
            &p,
            format!(
                "[Desktop Entry]\nType=Application\nName=Kingdom Hearts Dream Drop Distance\nComment=Lancé directement via DropLight + Steam + Proton\nExec={exec}\n{icon}Terminal=false\nCategories=Game;\nPath={}\n",
                g.display()
            ),
        )
        .map_err(|e| e.to_string())?;
        Ok(p)
    }
    #[cfg(windows)]
    {
        let appid = g.join("steam_appid.txt");
        if !appid.is_file() {
            fs::write(&appid, format!("{APP_ID}\n")).map_err(|e| e.to_string())?;
        }
        let base = dirs::desktop_dir().unwrap_or_else(|| g.clone());
        let p = base.join("DropLight KH3D.bat");
        let dir = g.to_string_lossy().replace('/', "\\");
        let clean = dir.strip_prefix(r"\\?\").unwrap_or(&dir);
        fs::write(
            &p,
            format!(
                "@echo off\r\nstart \"\" /D \"{clean}\" \"KINGDOM HEARTS Dream Drop Distance.exe\"\r\n"
            ),
        )
        .map_err(|e| e.to_string())?;
        Ok(p)
    }
}
