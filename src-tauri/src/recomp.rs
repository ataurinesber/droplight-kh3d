use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, Serialize)]
pub struct RomInfo {
    pub path: String,
    pub format: String,
    pub title_id: String,
    pub product_code: String,
    pub maker_code: String,
    pub decrypted: bool,
    pub size_bytes: u64,
    pub compiled_lib: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RecompTools {
    pub recomp_bin: Option<String>,
    pub zakuro_bin: Option<String>,
    pub lib_dir: String,
    pub settings_path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ZakuroConfig {
    pub language: String,
    pub resolution: u32,
    pub scale: u32,
    pub layout: String,
    pub top_shape: String,
    pub filter: String,
    pub frame_interpolation: bool,
    pub texture_packs: bool,
    pub show_fps: bool,
    pub no_touch_controls: bool,
    pub volume: f32,
}

impl Default for ZakuroConfig {
    fn default() -> Self {
        Self {
            language: "french".into(),
            resolution: 3,
            scale: 2,
            layout: "fused_pc".into(),
            top_shape: "console".into(),
            filter: "fxaa".into(),
            frame_interpolation: false,
            texture_packs: true,
            show_fps: false,
            no_touch_controls: true,
            volume: 1.0,
        }
    }
}

pub fn lib_dir() -> PathBuf {
    #[cfg(windows)]
    {
        dirs::data_dir()
            .unwrap_or_else(env::temp_dir)
            .join("3dsrecomp")
    }
    #[cfg(not(windows))]
    {
        dirs::data_local_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
            .unwrap_or_else(env::temp_dir)
            .join("3dsrecomp")
    }
}

pub fn zakuro_settings_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(env::temp_dir)
        .join("zakuro")
        .join("settings.toml")
}

pub fn zakuro_data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        dirs::data_dir()
            .unwrap_or_else(env::temp_dir)
            .join("zakuro")
    }
    #[cfg(not(windows))]
    {
        dirs::data_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join(".local").join("share")))
            .unwrap_or_else(env::temp_dir)
            .join("zakuro")
    }
}

pub fn recomp_save_dir(title_id: &str) -> Result<PathBuf, String> {
    let tid = crate::saves::validate_title_id(title_id)?;
    Ok(zakuro_data_dir().join("user").join("savedata").join(tid))
}

pub fn recomp_backup_dir(title_id: &str) -> Result<PathBuf, String> {
    let tid = crate::saves::validate_title_id(title_id)?;
    Ok(zakuro_data_dir().join("droplight-backups").join(tid))
}

fn find_binary(name: &str, extra_candidates: &[PathBuf]) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    for p in extra_candidates {
        if p.is_file() {
            return Some(p.clone());
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join(&exe_name);
            if beside.is_file() {
                return Some(beside);
            }
        }
    }
    if let Some(home) = dirs::home_dir() {
        for cand in [
            home.join(".local").join("bin").join(&exe_name),
            home.join(".cargo").join("bin").join(&exe_name),
            home.join("Projet")
                .join("kh3d-recomp-toolchain")
                .join(name)
                .join("target")
                .join("release")
                .join(&exe_name),
        ] {
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    if let Some(local) = dirs::data_local_dir() {
        let dl = local.join("DropLight").join(&exe_name);
        if dl.is_file() {
            return Some(dl);
        }
    }
    if let Some(data) = dirs::data_dir() {
        let zk = data.join("zakuro").join(&exe_name);
        if zk.is_file() {
            return Some(zk);
        }
    }
    if let Ok(path_env) = env::var("PATH") {
        for dir in env::split_paths(&path_env) {
            let cand = dir.join(&exe_name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

pub fn detect_tools(custom_recomp: Option<&str>, custom_zakuro: Option<&str>) -> RecompTools {
    let extra_r: Vec<PathBuf> = custom_recomp.map(PathBuf::from).into_iter().collect();
    let extra_z: Vec<PathBuf> = custom_zakuro.map(PathBuf::from).into_iter().collect();
    RecompTools {
        recomp_bin: find_binary("3dsrecomp", &extra_r).map(|p| p.to_string_lossy().to_string()),
        zakuro_bin: find_binary("zakuro", &extra_z).map(|p| p.to_string_lossy().to_string()),
        lib_dir: lib_dir().to_string_lossy().to_string(),
        settings_path: zakuro_settings_path().to_string_lossy().to_string(),
    }
}

pub fn compiled_lib_for(title_id: &str) -> Option<PathBuf> {
    let ext = if cfg!(windows) {
        "dll"
    } else if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let lower = title_id.to_lowercase();
    let p = lib_dir().join(format!("{lower}.{ext}"));
    p.is_file().then_some(p)
}

pub fn inspect_rom(path: &Path) -> Result<RomInfo, String> {
    let meta = fs::metadata(path).map_err(|e| format!("ROM introuvable : {e}"))?;
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hdr = [0u8; 0x200];
    f.read_exact(&mut hdr).map_err(|_| "Fichier trop petit pour une ROM 3DS".to_string())?;

    let (format, ncch) = if &hdr[0x100..0x104] == b"NCSD" {
        let part0_off = u32::from_le_bytes(hdr[0x120..0x124].try_into().unwrap()) as u64 * 0x200;
        f.seek(SeekFrom::Start(part0_off)).map_err(|e| e.to_string())?;
        let mut ncch_buf = [0u8; 0x200];
        f.read_exact(&mut ncch_buf).map_err(|e| e.to_string())?;
        if &ncch_buf[0x100..0x104] != b"NCCH" {
            return Err("Partition 0 NCCH invalide dans le fichier NCSD".into());
        }
        ("NCSD (.3ds/.cci)".to_string(), ncch_buf)
    } else if &hdr[0x100..0x104] == b"NCCH" {
        ("NCCH (.cxi)".to_string(), hdr)
    } else if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cia"))
    {
        let hdr_size = u32::from_le_bytes(hdr[0x00..0x04].try_into().unwrap());
        let cia_type = u16::from_le_bytes(hdr[0x04..0x06].try_into().unwrap());
        if hdr_size != 0x2020 || cia_type != 0 {
            return Err("En-tête CIA invalide".into());
        }
        return Ok(RomInfo {
            path: path.to_string_lossy().to_string(),
            format: "CIA (.cia)".into(),
            title_id: "cia".into(),
            product_code: "CIA".into(),
            maker_code: "—".into(),
            decrypted: false,
            size_bytes: meta.len(),
            compiled_lib: None,
        });
    } else {
        return Err("Format non reconnu : fournissez un dump déchiffré .3ds, .cci, .cxi ou .cia".into());
    };

    let title_id_num = u64::from_le_bytes(ncch[0x108..0x110].try_into().unwrap());
    let title_id = format!("{title_id_num:016x}");
    let maker_code = String::from_utf8_lossy(&ncch[0x110..0x112]).trim_matches('\0').to_string();
    let product_code = String::from_utf8_lossy(&ncch[0x150..0x160]).trim_matches('\0').to_string();
    let decrypted = (ncch[0x18f] & 0x04) != 0;
    let compiled_lib = compiled_lib_for(&title_id).map(|p| p.to_string_lossy().to_string());

    Ok(RomInfo {
        path: path.to_string_lossy().to_string(),
        format,
        title_id,
        product_code,
        maker_code,
        decrypted,
        size_bytes: meta.len(),
        compiled_lib,
    })
}

pub fn analyze_rom(rom: &Path, recomp_bin: &Path) -> Result<String, String> {
    let out = Command::new(recomp_bin)
        .args(["analyze", &rom.to_string_lossy()])
        .output()
        .map_err(|e| format!("Échec 3dsrecomp analyze : {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        return Err(text);
    }
    Ok(text.trim().to_string())
}

pub fn build_rom(rom: &Path, recomp_bin: &Path) -> Result<String, String> {
    let out = Command::new(recomp_bin)
        .args(["build", &rom.to_string_lossy()])
        .output()
        .map_err(|e| format!("Échec 3dsrecomp build : {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        return Err(text);
    }
    Ok(text.trim().to_string())
}

pub fn launch_recomp(rom: &Path, zakuro_bin: &Path, fullscreen: bool) -> Result<(), String> {
    let mut cmd = Command::new(zakuro_bin);
    cmd.arg(rom);
    if fullscreen {
        cmd.arg("--fullscreen");
    }
    cmd.spawn().map(|_| ()).map_err(|e| format!("Impossible de lancer zakuro : {e}"))
}

fn strip_toml_comment(val: &str) -> &str {
    let mut in_quotes = false;
    for (i, c) in val.char_indices() {
        if c == '"' {
            in_quotes = !in_quotes;
        } else if c == '#' && !in_quotes {
            return val[..i].trim();
        }
    }
    val.trim()
}

fn parse_toml_root_value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            break;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == key {
                return Some(strip_toml_comment(v).trim_matches('"').to_string());
            }
        }
    }
    None
}

fn set_toml_root_value(text: &str, key: &str, raw_value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut first_section = lines.len();
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            first_section = idx;
            break;
        }
        if let Some((k, _)) = trimmed.split_once('=') {
            if k.trim() == key {
                lines[idx] = format!("{key} = {raw_value}");
                return lines.join("\n") + "\n";
            }
        }
    }
    lines.insert(first_section, format!("{key} = {raw_value}"));
    lines.join("\n") + "\n"
}

pub fn parse_zakuro_config(text: &str) -> ZakuroConfig {
    let def = ZakuroConfig::default();
    ZakuroConfig {
        language: parse_toml_root_value(text, "language").unwrap_or(def.language),
        resolution: parse_toml_root_value(text, "resolution")
            .and_then(|v| v.parse().ok())
            .unwrap_or(def.resolution),
        scale: parse_toml_root_value(text, "scale")
            .and_then(|v| v.parse().ok())
            .unwrap_or(def.scale),
        layout: parse_toml_root_value(text, "layout").unwrap_or(def.layout),
        top_shape: parse_toml_root_value(text, "top_shape").unwrap_or(def.top_shape),
        filter: parse_toml_root_value(text, "filter").unwrap_or(def.filter),
        frame_interpolation: parse_toml_root_value(text, "frame_interpolation")
            .and_then(|v| v.parse().ok())
            .unwrap_or(def.frame_interpolation),
        texture_packs: parse_toml_root_value(text, "texture_packs")
            .and_then(|v| v.parse().ok())
            .unwrap_or(def.texture_packs),
        show_fps: parse_toml_root_value(text, "show_fps")
            .and_then(|v| v.parse().ok())
            .unwrap_or(def.show_fps),
        no_touch_controls: parse_toml_root_value(text, "no_touch_controls")
            .and_then(|v| v.parse().ok())
            .unwrap_or(def.no_touch_controls),
        volume: parse_toml_root_value(text, "volume")
            .and_then(|v| v.parse().ok())
            .unwrap_or(def.volume),
    }
}

pub fn apply_zakuro_config(existing: &str, cfg: &ZakuroConfig) -> String {
    let mut txt = existing.to_string();
    let updates: [(&str, String); 11] = [
        ("language", format!("\"{}\"", cfg.language)),
        ("resolution", cfg.resolution.clamp(1, 6).to_string()),
        ("scale", cfg.scale.clamp(1, 6).to_string()),
        ("layout", format!("\"{}\"", cfg.layout)),
        ("top_shape", format!("\"{}\"", cfg.top_shape)),
        ("filter", format!("\"{}\"", cfg.filter)),
        ("frame_interpolation", cfg.frame_interpolation.to_string()),
        ("texture_packs", cfg.texture_packs.to_string()),
        ("show_fps", cfg.show_fps.to_string()),
        ("no_touch_controls", cfg.no_touch_controls.to_string()),
        ("volume", format!("{:.2}", cfg.volume.clamp(0.0, 1.0))),
    ];
    for (k, v) in updates {
        txt = set_toml_root_value(&txt, k, &v);
    }
    txt
}

pub fn load_zakuro_config() -> ZakuroConfig {
    let p = zakuro_settings_path();
    fs::read_to_string(p)
        .map(|s| parse_zakuro_config(&s))
        .unwrap_or_default()
}

pub fn save_zakuro_config(cfg: &ZakuroConfig) -> Result<String, String> {
    let p = zakuro_settings_path();
    fs::create_dir_all(p.parent().ok_or("Dossier settings zakuro invalide")?)
        .map_err(|e| e.to_string())?;
    let existing = fs::read_to_string(&p).unwrap_or_default();
    let updated = apply_zakuro_config(&existing, cfg);
    fs::write(&p, updated).map_err(|e| e.to_string())?;
    Ok(p.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn zakuro_toml_preserves_keybindings_and_sections() {
        let base = "language = \"english\"\nresolution = 2\nfilter = \"smooth\"\n\n[keys]\na = \"KeyX\"\n";
        let mut cfg = parse_zakuro_config(base);
        assert_eq!(cfg.language, "english");
        assert_eq!(cfg.resolution, 2);
        cfg.language = "french".into();
        cfg.filter = "fxaa".into();
        cfg.layout = "single_hud".into();
        cfg.no_touch_controls = true;
        let out = apply_zakuro_config(base, &cfg);
        assert!(out.contains("[keys]\na = \"KeyX\""));
        let parsed = parse_zakuro_config(&out);
        assert_eq!(parsed.language, "french");
        assert_eq!(parsed.filter, "fxaa");
        assert_eq!(parsed.layout, "single_hud");
        assert!(parsed.no_touch_controls);
    }

    #[test]
    fn inspects_ncsd_ncch_header() {
        let d = tempdir().unwrap();
        let rom = d.path().join("test.cci");
        let mut buf = vec![0u8; 0x600];
        buf[0x100..0x104].copy_from_slice(b"NCSD");
        buf[0x120..0x124].copy_from_slice(&2u32.to_le_bytes());
        buf[0x500..0x504].copy_from_slice(b"NCCH");
        buf[0x508..0x510].copy_from_slice(&0x0004000000095500u64.to_le_bytes());
        buf[0x510..0x512].copy_from_slice(b"GD");
        buf[0x550..0x55a].copy_from_slice(b"CTR-P-AKHP");
        buf[0x58f] = 0x04;
        fs::write(&rom, buf).unwrap();
        let info = inspect_rom(&rom).unwrap();
        assert_eq!(info.title_id, "0004000000095500");
        assert_eq!(info.product_code, "CTR-P-AKHP");
        assert_eq!(info.maker_code, "GD");
        assert!(info.decrypted);
    }
}
