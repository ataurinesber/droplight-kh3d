use serde::Serialize;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub const APP_ID: &str = "2552440";
pub const GAME_FOLDER: &str = "KINGDOM HEARTS HD 2.8 Final Chapter Prologue";

#[derive(Clone, Debug, Serialize)]
pub struct SteamInfo {
    pub root: Option<PathBuf>,
    pub game_dir: Option<PathBuf>,
    pub installing: bool,
    pub kind: String,
    pub config: Option<PathBuf>,
    pub save_dir: Option<PathBuf>,
    pub appid_file: bool,
    pub bypass_file: bool,
    pub intro_skipped: bool,
}

fn extract_quoted_tokens(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            let mut val = String::new();
            while let Some(ch) = chars.next() {
                if ch == '\\' {
                    if let Some(next) = chars.next() {
                        val.push(next);
                    }
                } else if ch == '"' {
                    break;
                } else {
                    val.push(ch);
                }
            }
            tokens.push(val);
        }
    }
    tokens
}

pub fn parse_library_paths(text: &str) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|line| {
            let toks = extract_quoted_tokens(line);
            if toks.len() >= 2 && toks[0].eq_ignore_ascii_case("path") && !toks[1].is_empty() {
                Some(PathBuf::from(&toks[1]))
            } else {
                None
            }
        })
        .collect()
}

fn candidates() -> Vec<PathBuf> {
    let mut p = Vec::new();
    if let Ok(s) = env::var("STEAM_DIR") {
        p.push(PathBuf::from(s));
    }
    if let Some(h) = dirs::home_dir() {
        p.extend([
            h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
            h.join(".local/share/Steam"),
            h.join(".steam/steam"),
        ]);
    }
    #[cfg(windows)]
    {
        p.extend([
            PathBuf::from(r"C:\Program Files (x86)\Steam"),
            PathBuf::from(r"C:\Program Files\Steam"),
            PathBuf::from(r"D:\Steam"),
            PathBuf::from(r"D:\SteamLibrary"),
            PathBuf::from(r"E:\Steam"),
        ]);
    }
    p
}

pub fn libraries(root: &Path) -> Vec<PathBuf> {
    let mut v = vec![root.to_path_buf()];
    let f = root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(s) = fs::read_to_string(f) {
        for p in parse_library_paths(&s) {
            if !v.contains(&p) {
                v.push(p);
            }
        }
    }
    v
}

fn steam_save_roots(root: Option<&Path>) -> Vec<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let Some(r) = root else { return vec![] };
        libraries(r)
            .into_iter()
            .map(|lib| {
                lib.join("steamapps")
                    .join("compatdata")
                    .join(APP_ID)
                    .join("pfx")
                    .join("drive_c")
                    .join("users")
                    .join("steamuser")
                    .join("Documents")
                    .join("My Games")
                    .join(GAME_FOLDER)
                    .join("Steam")
            })
            .collect()
    }
    #[cfg(windows)]
    {
        let _ = root;
        dirs::document_dir()
            .map(|d| d.join("My Games").join(GAME_FOLDER).join("Steam"))
            .into_iter()
            .collect()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = root;
        vec![]
    }
}

pub fn find_config(root: Option<&Path>) -> Option<PathBuf> {
    for steam_users in steam_save_roots(root) {
        if let Ok(entries) = fs::read_dir(steam_users) {
            if let Some(found) = entries
                .filter_map(Result::ok)
                .map(|e| e.path().join("config28.dat"))
                .find(|p| p.is_file())
            {
                return Some(found);
            }
        }
    }
    None
}

pub fn find_save_dir(root: Option<&Path>, config: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = config.and_then(|c| c.parent()) {
        return Some(dir.to_path_buf());
    }
    let mut fallback = None;
    for steam_users in steam_save_roots(root) {
        let Ok(entries) = fs::read_dir(steam_users) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            if let Ok(files) = fs::read_dir(&path) {
                if files.filter_map(Result::ok).any(|f| {
                    let n = f.file_name().to_string_lossy().to_string();
                    n == "config28.dat" || n.starts_with("KH3DHD_")
                }) {
                    return Some(path);
                }
            }
            if fallback.is_none() {
                fallback = Some(path);
            }
        }
    }
    fallback
}

pub fn parse_state_flags(text: &str) -> Option<u32> {
    text.lines().find_map(|line| {
        let toks = extract_quoted_tokens(line);
        if toks.len() >= 2 && toks[0].eq_ignore_ascii_case("StateFlags") {
            toks[1].parse::<u32>().ok()
        } else {
            None
        }
    })
}

pub fn is_app_installing(lib: &Path) -> bool {
    let steamapps = lib.join("steamapps");
    if steamapps.join("downloading").join(APP_ID).is_dir() {
        return true;
    }
    let manifest = steamapps.join(format!("appmanifest_{APP_ID}.acf"));
    let Ok(text) = fs::read_to_string(manifest) else {
        return false;
    };
    let Some(flags) = parse_state_flags(&text) else {
        return false;
    };
    const FULLY_INSTALLED: u32 = 4;
    const ACTIVE_UPDATE_MASK: u32 = 512 | 1024 | 1_048_576;
    (flags & FULLY_INSTALLED) == 0 || (flags & ACTIVE_UPDATE_MASK) != 0
}

pub fn detect(custom_game_dir: Option<&Path>) -> SteamInfo {
    let mut root = None;
    let mut installing = false;
    let mut game = custom_game_dir
        .filter(|p| p.join("KINGDOM HEARTS Dream Drop Distance.exe").is_file())
        .map(Path::to_path_buf);

    for candidate in candidates() {
        if candidate.join("steamapps").exists() {
            if root.is_none() {
                root = Some(candidate.clone());
            }
            for lib in libraries(&candidate) {
                if is_app_installing(&lib) {
                    installing = true;
                    if game.is_none() {
                        root = Some(candidate.clone());
                    }
                }
                if game.is_none() {
                    let g = lib.join("steamapps").join("common").join(GAME_FOLDER);
                    if g.join("KINGDOM HEARTS Dream Drop Distance.exe").is_file() {
                        root = Some(candidate.clone());
                        game = Some(g);
                    }
                }
            }
            if game.is_some() {
                break;
            }
        }
    }

    let kind = if root
        .as_ref()
        .is_some_and(|p| p.to_string_lossy().contains(".var/app"))
    {
        "flatpak"
    } else if root.is_some() {
        #[cfg(windows)]
        {
            "windows"
        }
        #[cfg(not(windows))]
        {
            "native"
        }
    } else {
        "unknown"
    }
    .to_string();

    let config = find_config(root.as_deref());
    let save_dir = find_save_dir(root.as_deref(), config.as_deref());
    let appid_file = game
        .as_ref()
        .is_some_and(|g| g.join("steam_appid.txt").is_file());
    let bypass_file = game.as_ref().is_some_and(|g| {
        #[cfg(windows)]
        {
            g.join("steam_appid.txt").is_file()
        }
        #[cfg(not(windows))]
        {
            g.join("launch-ddd.sh").is_file()
        }
    });
    let intro_skipped = game.as_ref().is_some_and(|g| {
        let dir = g
            .join("STEAM")
            .join("KH3D")
            .join("KH3D_ReSource")
            .join("movie")
            .join("dt");
        dir.join("OPV.mp4.disabled").is_file() || dir.join("opu.mp4.disabled").is_file()
    });

    SteamInfo {
        root,
        game_dir: game,
        installing,
        kind,
        config,
        save_dir,
        appid_file,
        bypass_file,
        intro_skipped,
    }
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub fn hero_artwork(info: &SteamInfo) -> Option<String> {
    let root = info.root.as_ref()?;
    let cache = root.join(format!("appcache/librarycache/{APP_ID}"));
    for name in ["library_hero.jpg", "library_header.jpg"] {
        let p = cache.join(name);
        if p.is_file() {
            if let Ok(bytes) = fs::read(&p) {
                if bytes.len() <= 2 * 1024 * 1024 {
                    return Some(format!("data:image/jpeg;base64,{}", base64_encode(&bytes)));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_escaped_library_paths() {
        let s = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Games\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/mnt/steam library\"\n\t}\n}";
        let p = parse_library_paths(s);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0], PathBuf::from(r"C:\Games\Steam"));
        assert_eq!(p[1], PathBuf::from("/mnt/steam library"));
    }

    #[test]
    fn detects_steam_installing_state_flags() {
        let tmp = tempfile::tempdir().unwrap();
        let steamapps = tmp.path().join("steamapps");
        fs::create_dir_all(&steamapps).unwrap();
        let manifest = steamapps.join(format!("appmanifest_{APP_ID}.acf"));

        fs::write(&manifest, "\"AppState\"\n{\n\t\"StateFlags\"\t\t\"1026\"\n}\n").unwrap();
        assert_eq!(parse_state_flags(&fs::read_to_string(&manifest).unwrap()), Some(1026));
        assert!(is_app_installing(tmp.path()));

        fs::write(&manifest, "\"AppState\"\n{\n\t\"StateFlags\"\t\t\"4\"\n}\n").unwrap();
        assert!(!is_app_installing(tmp.path()));

        fs::create_dir_all(steamapps.join("downloading").join(APP_ID)).unwrap();
        assert!(is_app_installing(tmp.path()));
    }
}
