mod config28;
mod launcher;
mod mods;
mod recomp;
mod saves;
mod steam;
mod stripper;

use serde::Serialize;
use std::{fs, path::PathBuf};
use tauri::Emitter;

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
    let dir = PathBuf::from(path);
    let freed = stripper::strip_game(&dir, &targets)?;
    let removed_launcher = targets
        .iter()
        .any(|t| t == "Image/Launcher28" || t == "STEAM/KH3D/Launcher");
    if removed_launcher && !dir.join("steam_appid.txt").is_file() {
        let _ = fs::write(dir.join("steam_appid.txt"), format!("{}\n", steam::APP_ID));
    }
    Ok(freed)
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
fn backups(path: String) -> Result<Vec<saves::BackupEntry>, String> {
    let info = current_info(Some(path.clone()));
    let p = backup_root(&info, &PathBuf::from(path));
    saves::list_backups(&p)
}

#[tauri::command]
fn create_snapshot(path: String) -> Result<String, String> {
    let g = PathBuf::from(&path);
    let info = current_info(Some(path));
    let d = backup_root(&info, &g);
    let save_dir = info
        .save_dir
        .ok_or("Dossier de sauvegarde/config KH 2.8 introuvable")?;
    saves::snapshot_dir(&save_dir, &d, "snapshot", true).map(|r| r.path)
}

#[tauri::command]
fn restore_backup(path: String, target: String) -> Result<(), String> {
    let g = PathBuf::from(&path);
    let info = current_info(Some(path));
    let root = backup_root(&info, &g);
    let save_dir = info
        .save_dir
        .ok_or("Dossier de sauvegarde/config KH 2.8 introuvable")?;
    saves::restore_from_backup(&root, &PathBuf::from(target), &save_dir, true)
}

#[tauri::command]
fn delete_backup(path: String, target: String) -> Result<(), String> {
    let g = PathBuf::from(&path);
    let info = current_info(Some(path));
    let root = backup_root(&info, &g);
    saves::delete_from_backup(&root, &PathBuf::from(target))
}

#[tauri::command]
fn steam_save_overview(path: Option<String>) -> saves::SaveOverview {
    let info = current_info(path.clone());
    let bdir = info
        .game_dir
        .as_ref()
        .map(|g| backup_root(&info, g))
        .or_else(|| info.save_dir.as_ref().map(|s| s.join("droplight-backups")));
    saves::inspect_overview("steam", None, info.save_dir.as_deref(), bdir.as_deref(), true)
}

#[tauri::command]
fn export_steam_saves(
    path: Option<String>,
    dest_dir: Option<String>,
) -> Result<saves::TransferResult, String> {
    let info = current_info(path);
    let save_dir = info
        .save_dir
        .ok_or("Dossier de sauvegarde Steam KH 2.8 introuvable")?;
    let dest = dest_dir
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .map(PathBuf::from);
    saves::export_saves(&save_dir, dest.as_deref(), "kh3d-steam-dump", true)
}

#[tauri::command]
fn import_steam_saves(
    path: Option<String>,
    src_dir: String,
) -> Result<saves::TransferResult, String> {
    let info = current_info(path);
    let save_dir = info
        .save_dir
        .clone()
        .ok_or("Dossier de sauvegarde Steam KH 2.8 introuvable")?;
    let bdir = info
        .game_dir
        .as_ref()
        .map(|g| backup_root(&info, g))
        .unwrap_or_else(|| save_dir.join("droplight-backups"));
    saves::import_saves(&PathBuf::from(src_dir.trim()), &save_dir, &bdir, true)
}

#[tauri::command]
fn recomp_save_overview(title_id: Option<String>) -> Result<saves::SaveOverview, String> {
    let tid = saves::validate_title_id(
        title_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(saves::DEFAULT_KH3D_TITLE_ID),
    )?;
    let sdir = recomp::recomp_save_dir(&tid)?;
    let bdir = recomp::recomp_backup_dir(&tid)?;
    Ok(saves::inspect_overview(
        "recomp",
        Some(tid),
        Some(&sdir),
        Some(&bdir),
        false,
    ))
}

#[tauri::command]
fn create_recomp_snapshot(title_id: Option<String>) -> Result<saves::TransferResult, String> {
    let tid = saves::validate_title_id(
        title_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(saves::DEFAULT_KH3D_TITLE_ID),
    )?;
    let sdir = recomp::recomp_save_dir(&tid)?;
    let bdir = recomp::recomp_backup_dir(&tid)?;
    saves::snapshot_dir(&sdir, &bdir, "snapshot", false)
}

#[tauri::command]
fn export_recomp_saves(
    title_id: Option<String>,
    dest_dir: Option<String>,
) -> Result<saves::TransferResult, String> {
    let tid = saves::validate_title_id(
        title_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(saves::DEFAULT_KH3D_TITLE_ID),
    )?;
    let sdir = recomp::recomp_save_dir(&tid)?;
    let dest = dest_dir
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .map(PathBuf::from);
    saves::export_saves(
        &sdir,
        dest.as_deref(),
        &format!("kh3d-3ds-dump-{tid}"),
        false,
    )
}

#[tauri::command]
fn import_recomp_saves(
    title_id: Option<String>,
    src_dir: String,
) -> Result<saves::TransferResult, String> {
    let tid = saves::validate_title_id(
        title_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(saves::DEFAULT_KH3D_TITLE_ID),
    )?;
    let sdir = recomp::recomp_save_dir(&tid)?;
    let bdir = recomp::recomp_backup_dir(&tid)?;
    saves::import_saves(&PathBuf::from(src_dir.trim()), &sdir, &bdir, false)
}

#[tauri::command]
fn restore_recomp_backup(title_id: Option<String>, target: String) -> Result<(), String> {
    let tid = saves::validate_title_id(
        title_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(saves::DEFAULT_KH3D_TITLE_ID),
    )?;
    let sdir = recomp::recomp_save_dir(&tid)?;
    let bdir = recomp::recomp_backup_dir(&tid)?;
    saves::restore_from_backup(&bdir, &PathBuf::from(target), &sdir, false)
}

#[tauri::command]
fn delete_recomp_backup(title_id: Option<String>, target: String) -> Result<(), String> {
    let tid = saves::validate_title_id(
        title_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(saves::DEFAULT_KH3D_TITLE_ID),
    )?;
    let bdir = recomp::recomp_backup_dir(&tid)?;
    saves::delete_from_backup(&bdir, &PathBuf::from(target))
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
async fn recomp_pick_rom() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(recomp::pick_rom_file)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn recomp_analyze(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let s = launcher::load_settings();
    let rom = PathBuf::from(path.trim());
    tauri::async_runtime::spawn_blocking(move || {
        let (recomp_bin, _) =
            recomp::ensure_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref(), |msg| {
                let _ = app.emit("recomp-progress", msg);
            })?;
        let _ = app.emit("recomp-progress", "Analyzing ROM…");
        recomp::analyze_rom(&rom, &recomp_bin)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn recomp_build(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let s = launcher::load_settings();
    let rom = PathBuf::from(path.trim());
    tauri::async_runtime::spawn_blocking(move || {
        let (recomp_bin, _) =
            recomp::ensure_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref(), |msg| {
                let _ = app.emit("recomp-progress", msg);
            })?;
        let cc = recomp::ensure_c_compiler(|msg| {
            let _ = app.emit("recomp-progress", msg);
        })?;
        let _ = app.emit("recomp-progress", "Recompiling ROM (ARM11 → C → native)…");
        recomp::build_rom_with_compiler(&rom, &recomp_bin, &cc)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn recomp_auto_play(
    app: tauri::AppHandle,
    path: String,
    fullscreen: bool,
    lang: Option<String>,
) -> Result<String, String> {
    let s = launcher::load_settings();
    let rom = PathBuf::from(path.trim());
    let ui_lang = lang.unwrap_or_else(|| "en".into());
    tauri::async_runtime::spawn_blocking(move || {
        let _ = app.emit("recomp-progress", "Checking ROM…");
        let info = recomp::inspect_rom(&rom)?;
        let mut updated = launcher::load_settings();
        updated.rom_path = Some(info.path.clone());
        let _ = launcher::save_settings(&updated);

        let (recomp_bin, zakuro_bin) =
            recomp::ensure_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref(), |msg| {
                let _ = app.emit("recomp-progress", msg);
            })?;

        let mut build_log = String::new();
        if info.compiled_lib.is_none() {
            let cc = recomp::ensure_c_compiler(|msg| {
                let _ = app.emit("recomp-progress", msg);
            })?;
            let _ = app.emit(
                "recomp-progress",
                "Recompiling ROM (ARM11 → C → native, first time only)…",
            );
            build_log = recomp::build_rom_with_compiler(&rom, &recomp_bin, &cc)?;
        }

        recomp::ensure_default_zakuro_config(&ui_lang);
        let _ = app.emit("recomp-progress", "Launching KH3D…");
        recomp::launch_recomp(&rom, &zakuro_bin, fullscreen)?;
        Ok(build_log)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn recomp_launch(
    app: tauri::AppHandle,
    path: String,
    fullscreen: bool,
) -> Result<(), String> {
    let s = launcher::load_settings();
    let rom = PathBuf::from(path.trim());
    tauri::async_runtime::spawn_blocking(move || {
        let (_, zakuro_bin) =
            recomp::ensure_tools(s.recomp_bin.as_deref(), s.zakuro_bin.as_deref(), |msg| {
                let _ = app.emit("recomp-progress", msg);
            })?;
        recomp::launch_recomp(&rom, &zakuro_bin, fullscreen)
    })
    .await
    .map_err(|e| e.to_string())?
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
            steam_save_overview,
            export_steam_saves,
            import_steam_saves,
            recomp_save_overview,
            create_recomp_snapshot,
            export_recomp_saves,
            import_recomp_saves,
            restore_recomp_backup,
            delete_recomp_backup,
            import_mod,
            install_starter_mod,
            list_mods,
            toggle_mod,
            recomp_tools,
            recomp_pick_rom,
            recomp_inspect,
            recomp_analyze,
            recomp_build,
            recomp_auto_play,
            recomp_launch,
            recomp_get_config,
            recomp_save_config
        ])
        .run(tauri::generate_context!())
        .expect("erreur application Tauri");
}
