use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use sysinfo::System;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct AquatifyPaths {
    pub config_dir: PathBuf,
    pub config_file: PathBuf,
    pub state_dir: PathBuf,
    pub backup_dir: PathBuf,
    pub extracted_dir: PathBuf,
    pub themes_dir: PathBuf,
    pub extensions_dir: PathBuf,
    pub custom_apps_dir: PathBuf,
    pub js_helper_dir: PathBuf,
    pub spotify_dir: Option<PathBuf>,
    pub prefs_file: Option<PathBuf>,
}

impl AquatifyPaths {
    pub fn resolve(custom_spotify_path: Option<&str>) -> Result<Self> {
        let appdata = dirs::config_dir()
            .context("Unable to resolve APPDATA / config directory")?;
        let local_data = dirs::data_local_dir()
            .unwrap_or_else(|| appdata.clone());

        let config_dir = appdata.join("aquatify");
        let state_dir = local_data.join("aquatify");
        let backup_dir = state_dir.join("Backup");
        let extracted_dir = state_dir.join("Extracted");
        let themes_dir = config_dir.join("Themes");
        let extensions_dir = config_dir.join("Extensions");
        let custom_apps_dir = config_dir.join("CustomApps");
        let js_helper_dir = config_dir.join("jsHelper");
        let config_file = config_dir.join("config.toml");

        for dir in [
            &config_dir,
            &state_dir,
            &backup_dir,
            &extracted_dir,
            &themes_dir,
            &extensions_dir,
            &custom_apps_dir,
            &js_helper_dir,
        ] {
            std::fs::create_dir_all(dir)?;
        }

        let saved_path = if custom_spotify_path.is_none() && config_file.exists() {
            std::fs::read_to_string(&config_file)
                .ok()
                .and_then(|raw| toml::from_str::<toml::Value>(&raw).ok())
                .and_then(|v| v.get("spotify_path").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .filter(|s| !s.trim().is_empty())
        } else {
            None
        };

        let explicit = custom_spotify_path
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| saved_path.map(PathBuf::from))
            .filter(|p| is_valid_spotify_dir(p));

        let spotify_dir = explicit.or_else(|| detect_spotify_dir(&appdata, &local_data));
        let prefs_file = detect_prefs_file(&appdata, &local_data);

        Ok(Self {
            config_dir,
            config_file,
            state_dir,
            backup_dir,
            extracted_dir,
            themes_dir,
            extensions_dir,
            custom_apps_dir,
            js_helper_dir,
            spotify_dir,
            prefs_file,
        })
    }

    pub fn spotify_apps_dir(&self) -> Option<PathBuf> {
        self.spotify_dir.as_ref().map(|d| d.join("Apps"))
    }

    pub fn spotify_exe(&self) -> Option<PathBuf> {
        self.spotify_dir
            .as_ref()
            .map(|d| {
                #[cfg(target_os = "windows")]
                { d.join("Spotify.exe") }
                #[cfg(not(target_os = "windows"))]
                { d.join("spotify") }
            })
            .filter(|p| p.exists())
    }
}

pub fn seed_bundled_assets(paths: &AquatifyPaths, resource_dir: Option<&Path>) {
    let mut candidate_roots = Vec::new();
    if let Some(res) = resource_dir {
        candidate_roots.push(res.join("bundled"));
        candidate_roots.push(res.to_path_buf());
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidate_roots.push(parent.join("bundled"));
        }
    }
    candidate_roots.push(PathBuf::from("bundled"));

    for root in candidate_roots {
        if root.join("Themes").exists() || root.join("Extensions").exists() {
            let pairs = [
                ("Themes", &paths.themes_dir),
                ("Extensions", &paths.extensions_dir),
                ("CustomApps", &paths.custom_apps_dir),
                ("jsHelper", &paths.js_helper_dir),
            ];
            for (folder, target) in pairs {
                let src = root.join(folder);
                if src.exists() {
                    let _ = copy_if_missing(&src, target);
                }
            }
            break;
        }
    }
}

fn copy_if_missing(src: &Path, dst: &Path) -> Result<()> {
    for entry in WalkDir::new(src) {
        let entry = entry?;
        let rel = entry.path().strip_prefix(src)?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target)?;
        } else if !target.exists() {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn is_valid_spotify_dir(p: &Path) -> bool {
    p.join("Apps").exists() || p.join("Spotify.exe").exists()
}

fn detect_spotify_dir(appdata: &Path, local_data: &Path) -> Option<PathBuf> {
    let mut candidates = vec![
        appdata.join("Spotify"),
        local_data.join("Spotify"),
        PathBuf::from(r"C:\Program Files\Spotify"),
        PathBuf::from(r"C:\Program Files (x86)\Spotify"),
    ];

    if let Ok(env_appdata) = std::env::var("APPDATA") {
        candidates.push(PathBuf::from(env_appdata).join("Spotify"));
    }
    if let Ok(env_local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(env_local).join("Spotify"));
    }

    if let Some(found) = candidates.into_iter().find(|p| is_valid_spotify_dir(p)) {
        return Some(found);
    }

    if let Some(proc_dir) = detect_from_running_process() {
        if is_valid_spotify_dir(&proc_dir) {
            return Some(proc_dir);
        }
    }

    #[cfg(target_os = "windows")]
    if let Some(reg_dir) = detect_from_windows_registry() {
        if is_valid_spotify_dir(&reg_dir) {
            return Some(reg_dir);
        }
    }

    None
}

fn detect_from_running_process() -> Option<PathBuf> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for proc_info in sys.processes().values() {
        let name = proc_info.name().to_string_lossy().to_lowercase();
        if name == "spotify.exe" || name == "spotify" {
            if let Some(exe_path) = proc_info.exe() {
                if let Some(parent) = exe_path.parent() {
                    return Some(parent.to_path_buf());
                }
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn detect_from_windows_registry() -> Option<PathBuf> {
    use winreg::enums::*;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Spotify") {
        if let Ok(loc) = key.get_value::<String, _>("InstallLocation") {
            let p = PathBuf::from(loc.trim_matches('"'));
            if p.exists() {
                return Some(p);
            }
        }
        if let Ok(icon) = key.get_value::<String, _>("DisplayIcon") {
            let clean = icon.split(',').next().unwrap_or("").trim().trim_matches('"');
            if let Some(parent) = Path::new(clean).parent() {
                if parent.exists() {
                    return Some(parent.to_path_buf());
                }
            }
        }
    }
    None
}

fn detect_prefs_file(appdata: &Path, local_data: &Path) -> Option<PathBuf> {
    let direct = appdata.join("Spotify").join("prefs");
    if direct.exists() {
        return Some(direct);
    }
    let local = local_data.join("Spotify").join("prefs");
    if local.exists() {
        return Some(local);
    }
    None
}
