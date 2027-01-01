use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const RELEASE_DOWNLOAD_BASE: &str =
    "https://github.com/ataurinesber/droplight-kh3d/releases/latest/download";
const ZIG_VERSION: &str = "0.17.0";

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
    pub c_compiler: Option<String>,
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

#[derive(Clone, Debug)]
pub enum CompilerSpec {
    System(String),
    Zig(PathBuf),
}

fn no_window(mut cmd: Command) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn app_tools_root() -> PathBuf {
    #[cfg(windows)]
    {
        dirs::data_local_dir()
            .unwrap_or_else(env::temp_dir)
            .join("DropLight")
    }
    #[cfg(not(windows))]
    {
        dirs::data_local_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
            .unwrap_or_else(env::temp_dir)
            .join("droplight-kh3d")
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
            for cand in [
                dir.join(&exe_name),
                dir.join("bin").join(&exe_name),
                dir.join("resources").join("bin").join(&exe_name),
            ] {
                if cand.is_file() {
                    return Some(cand);
                }
            }
            #[cfg(not(windows))]
            if let Some(parent) = dir.parent() {
                for cand in [
                    parent.join("lib").join("DropLight KH3D").join("bin").join(&exe_name),
                    parent.join("lib").join("droplight-kh3d").join("bin").join(&exe_name),
                ] {
                    if cand.is_file() {
                        return Some(cand);
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    if let Ok(appdir) = env::var("APPDIR") {
        let base = PathBuf::from(appdir);
        for cand in [
            base.join("usr/lib/DropLight KH3D/bin").join(&exe_name),
            base.join("usr/lib/droplight-kh3d/bin").join(&exe_name),
            base.join("usr/bin").join(&exe_name),
        ] {
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    let tools_root = app_tools_root();
    for cand in [
        tools_root.join("bin").join(&exe_name),
        tools_root.join(&exe_name),
    ] {
        if cand.is_file() {
            return Some(cand);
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

fn zig_exe_name() -> &'static str {
    if cfg!(windows) {
        "zig.exe"
    } else {
        "zig"
    }
}

fn find_existing_zig_dir() -> Option<PathBuf> {
    let mut dirs_to_check = vec![
        app_tools_root()
            .join("tools")
            .join(format!("zig-{ZIG_VERSION}")),
    ];
    #[cfg(windows)]
    if let Some(local) = dirs::data_local_dir() {
        dirs_to_check.push(
            local
                .join("zakuro")
                .join("tools")
                .join(format!("zig-{ZIG_VERSION}")),
        );
    }
    #[cfg(not(windows))]
    dirs_to_check.push(
        zakuro_data_dir()
            .join("tools")
            .join(format!("zig-{ZIG_VERSION}")),
    );
    dirs_to_check
        .into_iter()
        .find(|d| d.join(zig_exe_name()).is_file())
}

pub fn find_c_compiler() -> Option<CompilerSpec> {
    if let Ok(cc) = env::var("CC") {
        let trimmed = cc.trim();
        if !trimmed.is_empty() {
            return Some(CompilerSpec::System(trimmed.to_string()));
        }
    }
    let candidates: &[&str] = if cfg!(windows) {
        &["gcc", "clang", "cc"]
    } else {
        &["cc", "gcc", "clang"]
    };
    for name in candidates {
        let ok = no_window(Command::new(name))
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            return Some(CompilerSpec::System((*name).to_string()));
        }
    }
    if let Some(zig_dir) = find_existing_zig_dir() {
        return Some(CompilerSpec::Zig(zig_dir));
    }
    None
}

pub fn detect_tools(custom_recomp: Option<&str>, custom_zakuro: Option<&str>) -> RecompTools {
    let extra_r: Vec<PathBuf> = custom_recomp.map(PathBuf::from).into_iter().collect();
    let extra_z: Vec<PathBuf> = custom_zakuro.map(PathBuf::from).into_iter().collect();
    let c_compiler = find_c_compiler().map(|c| match c {
        CompilerSpec::System(s) => s,
        CompilerSpec::Zig(_) => format!("zig {ZIG_VERSION}"),
    });
    RecompTools {
        recomp_bin: find_binary("3dsrecomp", &extra_r).map(|p| p.to_string_lossy().to_string()),
        zakuro_bin: find_binary("zakuro", &extra_z).map(|p| p.to_string_lossy().to_string()),
        c_compiler,
        lib_dir: lib_dir().to_string_lossy().to_string(),
        settings_path: zakuro_settings_path().to_string_lossy().to_string(),
    }
}

fn download_file(url: &str, dest: &Path, executable: bool) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let part = dest.with_extension("part");
    let _ = fs::remove_file(&part);
    let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
    let part_s = part.to_string_lossy().to_string();
    let status = no_window(Command::new(curl))
        .args([
            "-fL",
            "--retry",
            "2",
            "--connect-timeout",
            "20",
            "-o",
            &part_s,
            url,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("curl introuvable ou échec : {e}"))?;
    if !status.status.success() {
        let _ = fs::remove_file(&part);
        let err = String::from_utf8_lossy(&status.stderr);
        return Err(format!("Téléchargement échoué ({url}) : {}", err.trim()));
    }
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&part, fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&part, dest).map_err(|e| e.to_string())?;
    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    #[cfg(windows)]
    {
        let out = no_window(Command::new("powershell"))
            .env("DROPLIGHT_HASH_FILE", path)
            .args([
                "-NoProfile",
                "-Command",
                "(Get-FileHash -Algorithm SHA256 -LiteralPath $env:DROPLIGHT_HASH_FILE).Hash.ToLowerInvariant()",
            ])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err("Vérification SHA-256 échouée".into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
    #[cfg(not(windows))]
    {
        let out = Command::new("sha256sum")
            .arg(path)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err("Vérification SHA-256 échouée".into());
        }
        Ok(String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_lowercase())
    }
}

pub fn ensure_tools<F>(
    custom_recomp: Option<&str>,
    custom_zakuro: Option<&str>,
    mut on_progress: F,
) -> Result<(PathBuf, PathBuf), String>
where
    F: FnMut(&str),
{
    let extra_r: Vec<PathBuf> = custom_recomp.map(PathBuf::from).into_iter().collect();
    let extra_z: Vec<PathBuf> = custom_zakuro.map(PathBuf::from).into_iter().collect();
    let bin_dir = app_tools_root().join("bin");

    let recomp_bin = if let Some(p) = find_binary("3dsrecomp", &extra_r) {
        p
    } else {
        on_progress("Downloading 3dsrecomp…");
        let (asset, local_name) = match (env::consts::OS, env::consts::ARCH) {
            ("windows", "x86_64") => ("3dsrecomp-windows-x64.exe", "3dsrecomp.exe"),
            ("linux", "x86_64") => ("3dsrecomp-linux-x64", "3dsrecomp"),
            _ => return Err("Auto-téléchargement 3dsrecomp non supporté sur cette architecture".into()),
        };
        let dest = bin_dir.join(local_name);
        download_file(&format!("{RELEASE_DOWNLOAD_BASE}/{asset}"), &dest, true)?;
        dest
    };

    let zakuro_bin = if let Some(p) = find_binary("zakuro", &extra_z) {
        p
    } else {
        on_progress("Downloading zakuro…");
        let (asset, local_name) = match (env::consts::OS, env::consts::ARCH) {
            ("windows", "x86_64") => ("zakuro-windows-x64.exe", "zakuro.exe"),
            ("linux", "x86_64") => ("zakuro-linux-x64", "zakuro"),
            _ => return Err("Auto-téléchargement zakuro non supporté sur cette architecture".into()),
        };
        let dest = bin_dir.join(local_name);
        download_file(&format!("{RELEASE_DOWNLOAD_BASE}/{asset}"), &dest, true)?;
        dest
    };

    Ok((recomp_bin, zakuro_bin))
}

pub fn ensure_c_compiler<F>(mut on_progress: F) -> Result<CompilerSpec, String>
where
    F: FnMut(&str),
{
    if let Some(cc) = find_c_compiler() {
        return Ok(cc);
    }
    let (archive_name, expected_sha) = match (env::consts::OS, env::consts::ARCH) {
        ("windows", "x86_64") => (
            "zig-x86_64-windows-0.17.0.zip",
            "b5663f69581dcf391293fbf16c06cb80d81d806545ce618b4d0bab7f0eb8c428",
        ),
        ("linux", "x86_64") => (
            "zig-x86_64-linux-0.17.0.tar.xz",
            "1cbe9df9f27e6b78d14ccbca43b6703a404ef79ef1c463de901d7f088d4e2026",
        ),
        _ => return Err("Aucun compilateur C détecté et Zig auto non supporté sur cette architecture".into()),
    };

    let tools_dir = app_tools_root().join("tools");
    fs::create_dir_all(&tools_dir).map_err(|e| e.to_string())?;
    let archive_path = tools_dir.join(archive_name);
    let url = format!("https://ziglang.org/download/{ZIG_VERSION}/{archive_name}");

    on_progress("Downloading portable Zig C compiler (~100 MB)…");
    download_file(&url, &archive_path, false)?;

    on_progress("Verifying Zig SHA-256…");
    let actual_sha = sha256_file(&archive_path)?;
    if actual_sha != expected_sha {
        let _ = fs::remove_file(&archive_path);
        return Err(format!(
            "SHA-256 Zig invalide ({actual_sha} != {expected_sha})"
        ));
    }

    on_progress("Extracting portable Zig…");
    let stage = tools_dir.join("zig-extract-tmp");
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let tar = if cfg!(windows) { "tar.exe" } else { "tar" };
    let arc_s = archive_path.to_string_lossy().to_string();
    let stage_s = stage.to_string_lossy().to_string();
    let out = no_window(Command::new(tar))
        .args(["-xf", &arc_s, "-C", &stage_s])
        .output()
        .map_err(|e| format!("Échec extraction Zig (tar) : {e}"))?;
    let _ = fs::remove_file(&archive_path);
    if !out.status.success() {
        let _ = fs::remove_dir_all(&stage);
        return Err(format!(
            "Extraction Zig échouée : {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    let extracted_root = fs::read_dir(&stage)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.is_dir() && p.join(zig_exe_name()).is_file())
        .ok_or("Exécutable zig introuvable après extraction")?;

    let final_dir = tools_dir.join(format!("zig-{ZIG_VERSION}"));
    let _ = fs::remove_dir_all(&final_dir);
    fs::rename(&extracted_root, &final_dir).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&stage);

    Ok(CompilerSpec::Zig(final_dir))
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
    f.read_exact(&mut hdr)
        .map_err(|_| "Fichier trop petit pour une ROM 3DS".to_string())?;

    let (format, ncch) = if &hdr[0x100..0x104] == b"NCSD" {
        let part0_off = u32::from_le_bytes(hdr[0x120..0x124].try_into().unwrap()) as u64 * 0x200;
        f.seek(SeekFrom::Start(part0_off))
            .map_err(|e| e.to_string())?;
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
        return Err(
            "Format non reconnu : fournissez un dump déchiffré .3ds, .cci, .cxi ou .cia".into(),
        );
    };

    let title_id_num = u64::from_le_bytes(ncch[0x108..0x110].try_into().unwrap());
    let title_id = format!("{title_id_num:016x}");
    let maker_code = String::from_utf8_lossy(&ncch[0x110..0x112])
        .trim_matches('\0')
        .to_string();
    let product_code = String::from_utf8_lossy(&ncch[0x150..0x160])
        .trim_matches('\0')
        .to_string();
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
    let rom_s = rom.to_string_lossy().to_string();
    let out = no_window(Command::new(recomp_bin))
        .args(["analyze", &rom_s])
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

pub fn build_rom_with_compiler(
    rom: &Path,
    recomp_bin: &Path,
    compiler: &CompilerSpec,
) -> Result<String, String> {
    let abs_rom = if rom.is_absolute() {
        rom.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|e| e.to_string())?
            .join(rom)
    };
    let rom_s = abs_rom.to_string_lossy().to_string();
    let mut cmd = no_window(Command::new(recomp_bin));
    cmd.args(["build", &rom_s]);
    if let CompilerSpec::Zig(zig_dir) = compiler {
        cmd.current_dir(zig_dir);
        if cfg!(windows) {
            cmd.env("CC", "./zig.exe cc");
        } else {
            cmd.env("CC", "./zig cc");
        }
    }
    let out = cmd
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
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Impossible de lancer zakuro : {e}"))
}

pub fn pick_rom_file() -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let script = r#"
Add-Type -AssemblyName System.Windows.Forms
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = 'Select 3DS ROM'
$dlg.Filter = '3DS ROM (*.3ds;*.cci;*.cxi;*.cia)|*.3ds;*.cci;*.cxi;*.cia|All files (*.*)|*.*'
if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
    [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
    Write-Output $dlg.FileName
}
"#;
        let out = no_window(Command::new("powershell"))
            .args(["-NoProfile", "-STA", "-Command", script])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err("Impossible d'ouvrir le sélecteur de fichier".into());
        }
        let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok((!p.is_empty()).then_some(p))
    }
    #[cfg(not(windows))]
    {
        let out = Command::new("zenity")
            .args([
                "--file-selection",
                "--title=Select 3DS ROM",
                "--file-filter=3DS ROM | *.3ds *.cci *.cxi *.cia",
            ])
            .output()
            .or_else(|_| {
                Command::new("kdialog")
                    .args(["--getopenfilename", ".", "*.3ds *.cci *.cxi *.cia"])
                    .output()
            })
            .map_err(|e| format!("Sélecteur indisponible (zenity/kdialog) : {e}"))?;
        if !out.status.success() {
            return Ok(None);
        }
        let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok((!p.is_empty()).then_some(p))
    }
}

pub fn ensure_default_zakuro_config(lang: &str) {
    let p = zakuro_settings_path();
    if p.is_file() {
        return;
    }
    let mut cfg = ZakuroConfig::default();
    cfg.language = if lang == "en" {
        "english".into()
    } else {
        "french".into()
    };
    let _ = save_zakuro_config(&cfg);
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
