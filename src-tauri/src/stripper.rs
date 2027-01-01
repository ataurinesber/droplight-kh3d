use serde::Serialize;
use std::{fs, path::{Component, Path, PathBuf}};
use walkdir::WalkDir;
pub const TARGETS: [&str;4] = ["KINGDOM HEARTS 0.2 Birth by Sleep","STEAM/KH3D/Launcher","Image/Launcher28","Engine"];
pub const PROTECTED: [&str;8] = ["KINGDOM HEARTS Dream Drop Distance.exe","steam_api64.dll","WaitTitleProject.exe","Image/dt/kh3d_first.hed","Image/dt/kh3d_first.pkg","Image/SettingMenu.hed","Image/SettingMenu.pkg","STEAM/KH3D/KH3D_ReSource/movie/dt/"];
#[derive(Clone, Debug, Serialize)] pub struct TargetInfo { pub id:String,pub label:String,pub bytes:u64 }
pub fn size(path:&Path)->u64 { if path.is_file(){return fs::metadata(path).map(|m|m.len()).unwrap_or(0)} WalkDir::new(path).into_iter().filter_map(Result::ok).filter_map(|e|e.metadata().ok()).filter(|m|m.is_file()).map(|m|m.len()).sum() }
pub fn inspect(game:&Path)->Vec<TargetInfo> { TARGETS.iter().map(|id| { let label=if *id=="Image/Launcher28" {"Image/Launcher28.pkg + .hed"}else{*id}; let paths=target_paths(game,id).unwrap_or_default(); TargetInfo{id:(*id).into(),label:label.into(),bytes:paths.iter().map(|p|size(p)).sum()} }).collect() }
fn target_paths(game:&Path,id:&str)->Result<Vec<PathBuf>,String>{
    if !TARGETS.contains(&id){return Err("Cible hors allowlist".into())}
    let rels:Vec<&str>=match id {
        "KINGDOM HEARTS 0.2 Birth by Sleep"=>vec![id],
        "STEAM/KH3D/Launcher"=>vec![id],
        "Image/Launcher28"=>vec!["Image/Launcher28.pkg","Image/Launcher28.hed"],
        "Engine"=>vec![id],
        _=>return Err("Cible hors allowlist".into())
    };
    let root=game.canonicalize().map_err(|e|e.to_string())?;
    let mut out=Vec::new();
    for rel in rels {
        let mut full=root.clone();
        for c in Path::new(rel).components() {
            match c {
                Component::Normal(seg)=>full.push(seg),
                _=>return Err("Chemin cible invalide".into()),
            }
        }
        if full.exists(){
            let canonical=full.canonicalize().map_err(|e|e.to_string())?;
            if !canonical.starts_with(&root){return Err("Chemin hors installation".into())}
            out.push(canonical);
        }
    }
    Ok(out)
}
pub fn strip_game(game:&Path,targets:&[String])->Result<u64,String>{let mut freed=0; for id in targets { let paths=target_paths(game,id)?; for p in paths { let n=size(&p); let result=if p.is_dir(){fs::remove_dir_all(&p)}else{fs::remove_file(&p)}; result.map_err(|e|format!("{}: {e}",p.display()))?; freed+=n; } } Ok(freed) }
#[cfg(test)] mod tests {use super::*; use tempfile::tempdir; #[test] fn strict_allowlist_and_never_touches_protected(){let t=tempdir().unwrap(); fs::create_dir_all(t.path().join("Image")).unwrap(); fs::write(t.path().join("Image").join("Launcher28.pkg"),b"x").unwrap(); fs::write(t.path().join("Image").join("SettingMenu.pkg"),b"safe").unwrap(); fs::create_dir_all(t.path().join("Image").join("dt")).unwrap(); fs::write(t.path().join("Image").join("dt").join("kh3d_first.pkg"),b"safe").unwrap(); fs::create_dir_all(t.path().join("STEAM").join("KH3D").join("Launcher")).unwrap(); fs::write(t.path().join("STEAM").join("KH3D").join("Launcher").join("movie.mp4"),b"123456").unwrap(); let found=inspect(t.path()); assert_eq!(found.iter().find(|x|x.id=="Image/Launcher28").unwrap().bytes,1); assert_eq!(found.iter().find(|x|x.id=="STEAM/KH3D/Launcher").unwrap().bytes,6); assert!(strip_game(t.path(),&["../Image/SettingMenu.pkg".into()]).is_err()); assert!(strip_game(t.path(),&["Image/SettingMenu.pkg".into()]).is_err()); let freed=strip_game(t.path(),&["Image/Launcher28".into(),"STEAM/KH3D/Launcher".into()]).unwrap(); assert_eq!(freed,7); assert!(t.path().join("Image").join("SettingMenu.pkg").exists()); assert!(t.path().join("Image").join("dt").join("kh3d_first.pkg").exists());} }
