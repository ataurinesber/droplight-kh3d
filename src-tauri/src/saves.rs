use crate::stripper;
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const DEFAULT_KH3D_TITLE_ID: &str = "0004000000095500";

#[derive(Clone, Debug, Serialize)]
pub struct SaveFileEntry {
    pub name: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct BackupEntry {
    pub path: String,
    pub name: String,
    pub bytes: u64,
    pub is_dir: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SaveOverview {
    pub kind: String,
    pub title_id: Option<String>,
    pub save_dir: Option<String>,
    pub backup_dir: Option<String>,
    pub default_export_dir: String,
    pub files: Vec<SaveFileEntry>,
    pub total_bytes: u64,
    pub backups: Vec<BackupEntry>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TransferResult {
    pub path: String,
    pub files: usize,
    pub backup_path: Option<String>,
}

pub fn default_export_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::desktop_dir)
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
}

pub fn validate_title_id(title_id: &str) -> Result<String, String> {
    let tid = title_id.trim().to_lowercase();
    if tid.len() != 16 || !tid.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Title ID 3DS invalide (16 caractères hexadécimaux attendus)".into());
    }
    Ok(tid)
}

pub fn is_steam_save_file(name: &str) -> bool {
    name == "config28.dat" || name.starts_with("KH3DHD_")
}

pub fn copy_dir_filtered(
    src: &Path,
    dst: &Path,
    only_steam_saves: bool,
) -> Result<usize, String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    let mut count = 0usize;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())?.filter_map(Result::ok) {
        let ft = entry.file_type().map_err(|e| e.to_string())?;
        if ft.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if only_steam_saves && (!ft.is_file() || !is_steam_save_file(&name)) {
            continue;
        }
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if ft.is_dir() {
            count += copy_dir_filtered(&from, &to, false)?;
        } else if ft.is_file() {
            fs::copy(&from, &to).map_err(|e| e.to_string())?;
            count += 1;
        }
    }
    Ok(count)
}

fn clear_dir_contents(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.filter_map(Result::ok) {
        let ft = entry.file_type().map_err(|e| e.to_string())?;
        if ft.is_symlink() {
            continue;
        }
        let p = entry.path();
        if ft.is_dir() {
            fs::remove_dir_all(p).map_err(|e| e.to_string())?;
        } else {
            fs::remove_file(p).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn list_backups(root: &Path) -> Result<Vec<BackupEntry>, String> {
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut items: Vec<BackupEntry> = fs::read_dir(root)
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
    items.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(items)
}

fn collect_files(dir: &Path, only_steam_saves: bool) -> Vec<SaveFileEntry> {
    if !dir.is_dir() {
        return vec![];
    }
    let mut files = Vec::new();
    collect_files_rec(dir, dir, only_steam_saves, &mut files);
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

fn collect_files_rec(
    base: &Path,
    dir: &Path,
    only_steam_saves: bool,
    out: &mut Vec<SaveFileEntry>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            if !only_steam_saves {
                collect_files_rec(base, &path, false, out);
            }
        } else if ft.is_file() {
            let rel = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if only_steam_saves && !is_steam_save_file(&rel) {
                continue;
            }
            let bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            out.push(SaveFileEntry { name: rel, bytes });
        }
    }
}

pub fn inspect_overview(
    kind: &str,
    title_id: Option<String>,
    save_dir: Option<&Path>,
    backup_dir: Option<&Path>,
    only_steam_saves: bool,
) -> SaveOverview {
    let files = save_dir
        .map(|d| collect_files(d, only_steam_saves))
        .unwrap_or_default();
    let total_bytes = files.iter().map(|f| f.bytes).sum();
    let backups = backup_dir
        .and_then(|b| list_backups(b).ok())
        .unwrap_or_default();
    SaveOverview {
        kind: kind.into(),
        title_id,
        save_dir: save_dir.map(|p| p.to_string_lossy().to_string()),
        backup_dir: backup_dir.map(|p| p.to_string_lossy().to_string()),
        default_export_dir: default_export_dir().to_string_lossy().to_string(),
        files,
        total_bytes,
        backups,
    }
}

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}

fn unique_child(parent: &Path, prefix: &str) -> PathBuf {
    let base = parent.join(format!("{prefix}-{}", stamp()));
    if !base.exists() {
        return base;
    }
    parent.join(format!(
        "{prefix}-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S-%3f")
    ))
}

pub fn snapshot_dir(
    save_dir: &Path,
    backup_dir: &Path,
    prefix: &str,
    only_steam_saves: bool,
) -> Result<TransferResult, String> {
    if !save_dir.is_dir() {
        return Err("Dossier de sauvegarde introuvable".into());
    }
    fs::create_dir_all(backup_dir).map_err(|e| e.to_string())?;
    let snap = unique_child(backup_dir, prefix);
    let files = copy_dir_filtered(save_dir, &snap, only_steam_saves)?;
    if files == 0 {
        let _ = fs::remove_dir_all(&snap);
        return Err("Aucun fichier de sauvegarde trouvé à copier".into());
    }
    Ok(TransferResult {
        path: snap.to_string_lossy().to_string(),
        files,
        backup_path: None,
    })
}

pub fn export_saves(
    save_dir: &Path,
    dest_parent: Option<&Path>,
    folder_prefix: &str,
    only_steam_saves: bool,
) -> Result<TransferResult, String> {
    if !save_dir.is_dir() {
        return Err("Dossier de sauvegarde introuvable".into());
    }
    let parent = dest_parent
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(default_export_dir);
    fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let save_canon = save_dir.canonicalize().map_err(|e| e.to_string())?;
    let parent_canon = parent.canonicalize().map_err(|e| e.to_string())?;
    if parent_canon.starts_with(&save_canon) {
        return Err("Impossible d'exporter dans le dossier de sauvegarde lui-même".into());
    }
    let out = unique_child(&parent_canon, folder_prefix);
    let files = copy_dir_filtered(&save_canon, &out, only_steam_saves)?;
    if files == 0 {
        let _ = fs::remove_dir_all(&out);
        return Err("Aucun fichier de sauvegarde trouvé à exporter".into());
    }
    Ok(TransferResult {
        path: out.to_string_lossy().to_string(),
        files,
        backup_path: None,
    })
}

pub fn import_saves(
    src_dir: &Path,
    save_dir: &Path,
    backup_dir: &Path,
    only_steam_saves: bool,
) -> Result<TransferResult, String> {
    if !src_dir.is_dir() {
        return Err("Dossier source de dump introuvable".into());
    }
    let src_canon = src_dir.canonicalize().map_err(|e| e.to_string())?;
    if save_dir.exists() {
        let save_canon = save_dir.canonicalize().map_err(|e| e.to_string())?;
        if src_canon == save_canon
            || src_canon.starts_with(&save_canon)
            || save_canon.starts_with(&src_canon)
        {
            return Err("Le dossier source ne peut pas recouvrir le dossier de sauvegarde".into());
        }
    }
    let incoming = collect_files(&src_canon, only_steam_saves);
    if incoming.is_empty() {
        return Err(if only_steam_saves {
            "Aucun fichier config28.dat ou KH3DHD_* dans ce dossier".into()
        } else {
            "Aucun fichier de sauvegarde 3DS dans ce dossier".into()
        });
    }
    let backup_path = if save_dir.is_dir() && !collect_files(save_dir, only_steam_saves).is_empty() {
        Some(snapshot_dir(save_dir, backup_dir, "pre-import", only_steam_saves)?.path)
    } else {
        None
    };
    fs::create_dir_all(save_dir).map_err(|e| e.to_string())?;
    if !only_steam_saves {
        clear_dir_contents(save_dir)?;
    }
    let files = copy_dir_filtered(&src_canon, save_dir, only_steam_saves)?;
    Ok(TransferResult {
        path: save_dir.to_string_lossy().to_string(),
        files,
        backup_path,
    })
}

pub fn restore_from_backup(
    backup_dir: &Path,
    target: &Path,
    save_dir: &Path,
    only_steam_saves: bool,
) -> Result<(), String> {
    let root = backup_dir.canonicalize().map_err(|e| e.to_string())?;
    let from = target.canonicalize().map_err(|e| e.to_string())?;
    if !from.starts_with(&root) {
        return Err("Sauvegarde hors dossier autorisé".into());
    }
    fs::create_dir_all(save_dir).map_err(|e| e.to_string())?;
    if from.is_file() {
        if only_steam_saves {
            fs::copy(&from, save_dir.join("config28.dat")).map_err(|e| e.to_string())?;
            return Ok(());
        }
        return Err("Archive de sauvegarde invalide".into());
    }
    if !only_steam_saves {
        clear_dir_contents(save_dir)?;
    }
    copy_dir_filtered(&from, save_dir, only_steam_saves)?;
    Ok(())
}

pub fn delete_from_backup(backup_dir: &Path, target: &Path) -> Result<(), String> {
    let root = backup_dir.canonicalize().map_err(|e| e.to_string())?;
    let p = target.canonicalize().map_err(|e| e.to_string())?;
    if !p.starts_with(&root) || p == root {
        return Err("Sauvegarde hors dossier autorisé".into());
    }
    if p.is_dir() {
        fs::remove_dir_all(p)
    } else {
        fs::remove_file(p)
    }
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn steam_export_import_and_auto_backup() {
        let tmp = tempdir().unwrap();
        let save_dir = tmp.path().join("steam_save");
        let backup_dir = save_dir.join("droplight-backups");
        let dump_parent = tmp.path().join("dumps");
        fs::create_dir_all(&save_dir).unwrap();
        fs::write(save_dir.join("config28.dat"), b"cfg-v1").unwrap();
        fs::write(save_dir.join("KH3DHD_WW.png"), b"save-v1").unwrap();
        fs::write(save_dir.join("steam_autocloud.vdf"), b"ignore").unwrap();

        let exp = export_saves(&save_dir, Some(&dump_parent), "kh3d-steam-dump", true).unwrap();
        assert_eq!(exp.files, 2);
        let exp_dir = PathBuf::from(&exp.path);
        assert!(exp_dir.join("KH3DHD_WW.png").is_file());
        assert!(!exp_dir.join("steam_autocloud.vdf").exists());

        let incoming = tmp.path().join("incoming");
        fs::create_dir_all(&incoming).unwrap();
        fs::write(incoming.join("KH3DHD_WW.png"), b"save-v2").unwrap();

        let imp = import_saves(&incoming, &save_dir, &backup_dir, true).unwrap();
        assert_eq!(imp.files, 1);
        assert!(imp.backup_path.is_some());
        assert_eq!(fs::read(save_dir.join("KH3DHD_WW.png")).unwrap(), b"save-v2");
        assert_eq!(
            fs::read(save_dir.join("steam_autocloud.vdf")).unwrap(),
            b"ignore"
        );

        let pre = PathBuf::from(imp.backup_path.unwrap());
        restore_from_backup(&backup_dir, &pre, &save_dir, true).unwrap();
        assert_eq!(fs::read(save_dir.join("KH3DHD_WW.png")).unwrap(), b"save-v1");
    }

    #[test]
    fn recomp_dump_import_replaces_slots_and_validates_title_id() {
        assert!(validate_title_id("0004000000095500").is_ok());
        assert!(validate_title_id("../0004000000095500").is_err());
        assert!(validate_title_id("short").is_err());

        let tmp = tempdir().unwrap();
        let save_dir = tmp.path().join("savedata").join("0004000000095500");
        let backup_dir = tmp.path().join("backups").join("0004000000095500");
        let dump_parent = tmp.path().join("exports");
        fs::create_dir_all(&save_dir).unwrap();
        fs::write(save_dir.join("somsys.bin"), b"sys1").unwrap();
        fs::write(save_dir.join("som00.bin"), b"slot0").unwrap();

        let exp = export_saves(&save_dir, Some(&dump_parent), "kh3d-3ds-dump", false).unwrap();
        assert_eq!(exp.files, 2);

        let incoming = tmp.path().join("checkpoint_dump");
        fs::create_dir_all(&incoming).unwrap();
        fs::write(incoming.join("somsys.bin"), b"sys2").unwrap();

        let imp = import_saves(&incoming, &save_dir, &backup_dir, false).unwrap();
        assert_eq!(imp.files, 1);
        assert!(imp.backup_path.is_some());
        assert_eq!(fs::read(save_dir.join("somsys.bin")).unwrap(), b"sys2");
        assert!(!save_dir.join("som00.bin").exists());

        let pre = PathBuf::from(imp.backup_path.unwrap());
        restore_from_backup(&backup_dir, &pre, &save_dir, false).unwrap();
        assert_eq!(fs::read(save_dir.join("som00.bin")).unwrap(), b"slot0");
        delete_from_backup(&backup_dir, &pre).unwrap();
        assert!(!pre.exists());

        assert!(export_saves(&save_dir, Some(&save_dir), "self", false).is_err());
        assert!(import_saves(&save_dir, &save_dir, &backup_dir, false).is_err());
        assert_eq!(fs::read(save_dir.join("som00.bin")).unwrap(), b"slot0");
    }
}
