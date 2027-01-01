mod config28;
mod launcher;
mod mods;
mod recomp;
mod steam;
mod stripper;

use serde::Serialize;
use std::{fs, path::PathBuf};

#[derive(Serialize)]
struct BackupEntry {
    path: String,
    name: String,
    bytes: u64,
    is_dir: bool,
}

#[derive(Serialize)]
struct ModEntry {
    name: String,
    disabled: bool,
}

#[derive(Serialize)]
struct Status {
    steam: steam::SteamInfo,
    targets: Vec<stripper::TargetInfo>,
    protected: Vec<String>,
    free_bytes: u64,
    platform: String,
}

fn current_info(custom_path: Option<String>) -> steam::SteamInfo {
    let saved = launcher::load_settings();
    let effective = custom_path.or(saved.custom_game_dir);
    steam::detect(effective.as_deref().map(std::path::Path::new))
}

fn backup_root(info: &steam::SteamInfo, game_path: &PathBuf) -> PathBuf {
    info.save_dir
        .clone()
        .unwrap_or_else(|| game_path.clone())
        .join("droplight-backups")
}

#[tauri::command]
fn get_artwork(path: Option<String>) -> Option<String> {
    steam::hero_artwork(&current_info(path))
}

#[tauri::command]
fn get_status(path: Option<String>) -> Result<Status, String> {
    let info = current_info(path);
    let targets = info
        .game_dir
        .as_ref()
        .map(|p| stripper::inspect(p))
        .unwrap_or_default();
    let free_bytes = info
        .game_dir
        .as_ref()
        .and_then(|p| fs2::available_space(p).ok())
        .unwrap_or(0);
    let protected = stripper::PROTECTED.iter().map(|s| (*s).to_string()).collect();
    Ok(Status {
        steam: info,
        targets,
        protected,
        free_bytes,
        platform: std::env::consts::OS.to_string(),
    })
}

#[tauri::command]
fn choose_game(path: String) -> Result<String, String> {
    let p = PathBuf::from(path.trim());
    if !p.join("KINGDOM HEARTS Dream Drop Distance.exe").is_file() {
        return Err("Dossier invalide : KINGDOM HEARTS Dream Drop Distance.exe introuvable".into());
    }
    let mut s = launcher::load_settings();
    s.custom_game_dir = Some(p.to_string_lossy().to_string());
    launcher::save_settings(&s)?;
    Ok(p.to_string_lossy().to_string())
}

#[tauri::command]
fn clean_game(path: String, targets: Vec<String>) -> Result<u64, String> {
    stripper::strip_game(&PathBuf::from(path), &targets)
}

#[tauri::command]
fn read_config(path: String) -> Result<config28::Config28, String> {
    let b = fs::read(path).map_err(|e| e.to_string())?;
    config28::parse(&b)
}

#[tauri::command]
fn save_config(path: String, cfg: config28::Config28) -> Result<String, String> {
    config28::backup_and_write(&PathBuf::from(path), &cfg)
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn skip_intro(path: String, enabled: bool) -> Result<(), String> {
    mods::set_skip_intro(&PathBuf::from(path), enabled)
}

#[tauri::command]
fn install_bypass(path: String, options: Vec<String>) -> Result<(), String> {
    mods::install_bypass(&PathBuf::from(path), &options)
}

#[tauri::command]
fn run_game(path: Option<String>, direct: bool) -> Result<(), String> {
    let info = current_info(path);
    launcher::launch(&info, direct)
}

#[tauri::command]
fn get_settings() -> launcher::Settings {
    launcher::load_settings()
}

#[tauri::command]
fn set_settings(settings: launcher::Settings) -> Result<(), String> {
    launcher::save_settings(&settings)
}

#[tauri::command]
fn open_item(value: String, url: bool) -> Result<(), String> {
    if url {
        launcher::open_url(&value)
    } else {
        launcher::open_path(&PathBuf::from(value))
    }
}

#[tauri::command]
fn steam_option(path: Option<String>) -> String {
    launcher::launch_option(&current_info(path))
}

#[tauri::command]
fn shortcut(path: Option<String>) -> Result<String, String> {
    launcher::create_shortcut(&current_info(path)).map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn backups(path: String) -> Result<Vec<BackupEntry>, String> {
    let info = current_info(Some(path.clone()));
    let p = backup_root(&info, &PathBuf::from(path));
    if !p.exists() {
        return Ok(vec![]);
    }
    let mut v: Vec<BackupEntry> = fs::read_dir(p)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| {
            let ep = e.path();
            let is_dir = ep.is_dir();
            let bytes = stripper::size(&ep);
            BackupEntry {
                name: e.file_name().to_string_lossy().to_string(),
                path: ep.to_string_lossy().to_string(),
                bytes,
                is_dir,
            }
        })
        .collect();
    v.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(v)
}

#[tauri::command]
fn create_snapshot(path: String) -> Result<String, String> {
    let g = PathBuf::from(&path);
    let info = current_info(Some(path));
    let d = backup_root(&info, &g);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let snap = d.join(format!(
        "snapshot-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    fs::create_dir_all(&snap).map_err(|e| e.to_string())?;
    if let Some(ref save_dir) = info.save_dir {
        for e in fs::read_dir(save_dir)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
        {
            let name = e.file_name().to_string_lossy().to_string();
            if e.path().is_file() && (name == "config28.dat" || name.starts_with("KH3DHD_")) {
                fs::copy(e.path(), snap.join(&name)).map_err(|x| x.to_string())?;
            }
        }
    }
    Ok(snap.to_string_lossy().to_string())
}

#[tauri::command]
fn restore_backup(path: String, target: String) -> Result<(), String> {
    let g = PathBuf::from(&path);
    let info = current_info(Some(path));
    let root = backup_root(&info, &g)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let from = PathBuf::from(target)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !from.starts_with(&root) {
        return Err("Sauvegarde hors dossier autorisé".into());
    }
    let save_dir = info
        .save_dir
        .ok_or("Dossier de sauvegarde/config KH 2.8 introuvable")?;
    if from.is_file() {
        fs::copy(&from, save_dir.join("config28.dat")).map_err(|e| e.to_string())?;
        return Ok(());
    }
    for e in fs::read_dir(&from)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
    {
        let n = e.file_name().to_string_lossy().to_string();
        if e.path().is_file() && (n == "config28.dat" || n.starts_with("KH3DHD_")) {
            fs::copy(e.path(), save_dir.join(n)).map_err(|x| x.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
fn delete_backup(path: String, target: String) -> Result<(), String> {
    let g = PathBuf::from(&path);
    let info = current_info(Some(path));
    let root = backup_root(&info, &g)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let p = PathBuf::from(target)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !p.starts_with(&root) {
        return Err("Sauvegarde hors dossier autorisé".into());
    }
    if p.is_dir() {
        fs::remove_dir_all(p)
    } else {
        fs::remove_file(p)
    }
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn import_mod(path: String, source: String) -> Result<(), String> {
    let src = PathBuf::from(source.trim());
    if !src.is_file() && !src.is_dir() {
        return Err("Fichier ou dossier de mod introuvable".into());
    }
    if src.is_file() && src.extension().is_none_or(|x| x != "lua") {
        return Err("Seuls les fichiers .lua ou dossiers sont acceptés".into());
    }
    let dest = PathBuf::from(path).join("droplight-mods");
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    let to = dest.join(src.file_name().ok_or("Nom invalide")?);
    if src.is_dir() {
        copy_dir(&src, &to)?;
    } else {
        fs::copy(src, to).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn install_starter_mod(path: String) -> Result<String, String> {
    mods::install_builtin_mod(&PathBuf::from(path))
}

fn copy_dir(src: &std::path::Path, dst: &std::path::Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for e in fs::read_dir(src).map_err(|e| e.to_string())?.filter_map(Result::ok) {
        let ft = e.file_type().map_err(|x| x.to_string())?;
        if ft.is_symlink() {
            continue;
        }
        let a = e.path();
        let b = dst.join(e.file_name());
        if ft.is_dir() {
            copy_dir(&a, &b)?;
        } else if ft.is_file() {
            fs::copy(a, b).map_err(|x| x.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
fn list_mods(path: String) -> Result<Vec<ModEntry>, String> {
    let d = PathBuf::from(path).join("droplight-mods");
    if !d.exists() {
        return Ok(vec![]);
    }
    let mut entries: Vec<ModEntry> = fs::read_dir(d)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let disabled = name.ends_with(".disabled");
            ModEntry { name, disabled }
        })
        .collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}

#[tauri::command]
fn toggle_mod(path: String, name: String) -> Result<(), String> {
    if name.contains('/') || name.contains('\\') || name == "." || name == ".." {
        return Err("Nom de mod invalide".into());
    }
    let d = PathBuf::from(path).join("droplight-mods");
    let p = d.join(&name);
    let q = if name.ends_with(".disabled") {
        d.join(name.trim_end_matches(".disabled"))
    } else {
        d.join(format!("{name}.disabled"))
    };
    fs::rename(p, q).map_err(|e| e.to_string())
}

#[tauri::command]
fn recomp_tools() -> recomp::RecompTools {
    let s = launcher::load_settings();
    recomp::detect_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref())
}

#[tauri::command]
fn recomp_inspect(path: String) -> Result<recomp::RomInfo, String> {
    let p = PathBuf::from(path.trim());
    let info = recomp::inspect_rom(&p)?;
    let mut s = launcher::load_settings();
    s.rom_path = Some(info.path.clone());
    let _ = launcher::save_settings(&s);
    Ok(info)
}

#[tauri::command]
async fn recomp_analyze(path: String) -> Result<String, String> {
    let s = launcher::load_settings();
    let tools = recomp::detect_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref());
    let bin = PathBuf::from(tools.recomp_bin.ok_or("Binaire 3dsrecomp introuvable")?);
    let rom = PathBuf::from(path.trim());
    tauri::async_runtime::spawn_blocking(move || recomp::analyze_rom(&rom, &bin))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn recomp_build(path: String) -> Result<String, String> {
    let s = launcher::load_settings();
    let tools = recomp::detect_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref());
    let bin = PathBuf::from(tools.recomp_bin.ok_or("Binaire 3dsrecomp introuvable")?);
    let rom = PathBuf::from(path.trim());
    tauri::async_runtime::spawn_blocking(move || recomp::build_rom(&rom, &bin))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn recomp_launch(path: String, fullscreen: bool) -> Result<(), String> {
    let s = launcher::load_settings();
    let tools = recomp::detect_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref());
    let bin = PathBuf::from(tools.zakuro_bin.ok_or("Runtime zakuro introuvable")?);
    recomp::launch_recomp(&PathBuf::from(path.trim()), &bin, fullscreen)
}

#[tauri::command]
fn recomp_get_config() -> recomp::ZakuroConfig {
    recomp::load_zakuro_config()
}

#[tauri::command]
fn recomp_save_config(cfg: recomp::ZakuroConfig) -> Result<String, String> {
    recomp::save_zakuro_config(&cfg)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_artwork,
            get_status,
            choose_game,
            clean_game,
            read_config,
            save_config,
            skip_intro,
            install_bypass,
            run_game,
            get_settings,
            set_settings,
            open_item,
            steam_option,
            shortcut,
            backups,
            create_snapshot,
            restore_backup,
            delete_backup,
            import_mod,
            install_starter_mod,
            list_mods,
            toggle_mod,
            recomp_tools,
            recomp_inspect,
            recomp_analyze,
            recomp_build,
            recomp_launch,
            recomp_get_config,
            recomp_save_config
        ])
        .run(tauri::generate_context!())
        .expect("erreur application Tauri");
}
