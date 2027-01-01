use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

pub const CONFIG_SIZE: usize = 508;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config28 { pub width: u16, pub height: u16, pub display_mode: u16, pub volumes: [u16; 4] }
pub fn parse(data: &[u8]) -> Result<Config28, String> {
    if data.len() != CONFIG_SIZE { return Err(format!("config28.dat doit faire {CONFIG_SIZE} octets")); }
    if &data[0..4] != b"SET-" { return Err("Magic config28.dat invalide".into()); }
    if u32::from_le_bytes(data[4..8].try_into().unwrap()) != 8 || u32::from_le_bytes(data[8..12].try_into().unwrap()) != 508 { return Err("Version ou taille config28.dat invalide".into()); }
    let word = |i| u16::from_le_bytes([data[i], data[i + 1]]);
    let volumes = [word(0x28), word(0x2a), word(0x2c), word(0x2e)];
    if volumes.iter().any(|v| *v > 10) { return Err("Les volumes doivent être entre 0 et 10".into()); }
    Ok(Config28 { width: word(0x1a), height: word(0x1c), display_mode: word(0x1e), volumes })
}
pub fn write_fields(data: &mut [u8], cfg: &Config28) -> Result<(), String> {
    parse(data)?;
    if cfg.volumes.iter().any(|v| *v > 10) { return Err("Les volumes doivent être entre 0 et 10".into()); }
    for (offset, value) in [(0x1a,cfg.width),(0x1c,cfg.height),(0x1e,cfg.display_mode),(0x28,cfg.volumes[0]),(0x2a,cfg.volumes[1]),(0x2c,cfg.volumes[2]),(0x2e,cfg.volumes[3])] { data[offset..offset+2].copy_from_slice(&value.to_le_bytes()); }
    Ok(())
}
pub fn backup_and_write(path: &Path, cfg: &Config28) -> Result<PathBuf, String> {
    let mut bytes = fs::read(path).map_err(|e| e.to_string())?; write_fields(&mut bytes, cfg)?;
    let parent = path.parent().ok_or("Dossier config invalide")?; let dir = parent.join("droplight-backups"); fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let backup = dir.join(format!("config28.dat.bak-{}", chrono::Local::now().format("%Y%m%d-%H%M%S-%f")));
    fs::copy(path, &backup).map_err(|e| e.to_string())?;
    let temp = parent.join("config28.dat.droplight-tmp");
    fs::write(&temp, bytes).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    if path.exists() {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    if let Err(e) = fs::rename(&temp, path) {
        #[cfg(windows)]
        let _ = fs::copy(&backup, path);
        return Err(e.to_string());
    }
    Ok(backup)
}
#[cfg(test)] mod tests {
 use super::*;
 fn sample() -> Vec<u8> { let mut b=vec![0x5a;508]; b[0..4].copy_from_slice(b"SET-"); b[4..8].copy_from_slice(&8u32.to_le_bytes()); b[8..12].copy_from_slice(&508u32.to_le_bytes()); b[0x28..0x30].fill(0); b }
 #[test] fn roundtrip_preserves_unknown_bytes() { let mut b=sample(); let before=b.clone(); let c=Config28{width:1920,height:1080,display_mode:1,volumes:[1,3,7,10]}; write_fields(&mut b,&c).unwrap(); assert_eq!(parse(&b).unwrap().width,1920); let known=[0x1a,0x1c,0x1e,0x28,0x2a,0x2c,0x2e]; for i in 0..508 { if !known.iter().any(|x| i==*x || i==*x+1) { assert_eq!(before[i],b[i]); } } let mut again=b.clone(); write_fields(&mut again,&parse(&b).unwrap()).unwrap(); assert_eq!(again,b); }
 #[test] fn rejects_bad_header_and_bounds() { let mut b=sample(); b[0]=0; assert!(parse(&b).is_err()); b=sample(); b[0x28..0x2a].copy_from_slice(&11u16.to_le_bytes()); assert!(parse(&b).is_err()); assert!(parse(&sample()[..507]).is_err()); }
}
