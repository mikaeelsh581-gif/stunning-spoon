use crate::config::{parse_color_ini_scheme, AquatifyConfig};
use crate::paths::AquatifyPaths;
use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::io;
use std::path::Path;
use walkdir::WalkDir;
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SpotifyState {
    NotFound,
    Vanilla,
    BackedUp,
    Patched,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchStatus {
    pub state: SpotifyState,
    pub spotify_found: bool,
    pub spotify_path: String,
    pub backup_exists: bool,
    pub active_theme: String,
    pub active_scheme: String,
    pub enabled_extensions_count: usize,
    pub enabled_custom_apps_count: usize,
}

pub fn get_status(paths: &AquatifyPaths, cfg: &AquatifyConfig) -> PatchStatus {
    let apps = paths.spotify_apps_dir();
    let spotify_found = apps.as_ref().map(|p| p.exists()).unwrap_or(false);
    let backup_exists = paths.backup_dir.join("xpui.spa").exists();

    let state = match apps {
        None => SpotifyState::NotFound,
        Some(ref apps_dir) if !apps_dir.exists() => SpotifyState::NotFound,
        Some(ref apps_dir) => {
            let xpui_dir = apps_dir.join("xpui");
            let xpui_spa = apps_dir.join("xpui.spa");
            if xpui_dir.join("colors.css").exists() || xpui_dir.join("user.css").exists() {
                SpotifyState::Patched
            } else if xpui_spa.exists() && backup_exists {
                SpotifyState::BackedUp
            } else if xpui_spa.exists() {
                SpotifyState::Vanilla
            } else {
                SpotifyState::NotFound
            }
        }
    };

    PatchStatus {
        state,
        spotify_found,
        spotify_path: paths
            .spotify_dir
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        backup_exists,
        active_theme: cfg.current_theme.clone(),
        active_scheme: cfg.color_scheme.clone(),
        enabled_extensions_count: cfg.extensions.len(),
        enabled_custom_apps_count: cfg.custom_apps.len(),
    }
}

pub fn backup_spotify(paths: &AquatifyPaths) -> Result<Vec<String>> {
    let apps_dir = paths
        .spotify_apps_dir()
        .context("Spotify Apps directory not found")?;

    if !apps_dir.join("xpui.spa").exists() {
        bail!("Spotify appears already modified or xpui.spa is missing. Run restore first if needed.");
    }

    let mut backed_up = Vec::new();
    for entry in std::fs::read_dir(&apps_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("spa") {
            let name = entry.file_name();
            let dest = paths.backup_dir.join(&name);
            std::fs::copy(&path, &dest)?;
            backed_up.push(name.to_string_lossy().to_string());
        }
    }

    for app in ["xpui", "login"] {
        let spa = paths.backup_dir.join(format!("{app}.spa"));
        if spa.exists() {
            let extract_to = paths.extracted_dir.join(app);
            if extract_to.exists() {
                std::fs::remove_dir_all(&extract_to)?;
            }
            unzip_archive(&spa, &extract_to)?;
        }
    }

    Ok(backed_up)
}

pub fn apply_patches(paths: &AquatifyPaths, cfg: &AquatifyConfig) -> Result<()> {
    let apps_dir = paths
        .spotify_apps_dir()
        .context("Spotify Apps directory not found")?;

    if !paths.extracted_dir.join("xpui").exists() {
        backup_spotify(paths)?;
    }

    for app in ["xpui", "login"] {
        let src = paths.extracted_dir.join(app);
        if !src.exists() {
            continue;
        }
        let dst = apps_dir.join(app);
        if dst.exists() {
            std::fs::remove_dir_all(&dst)?;
        }
        copy_dir_recursive(&src, &dst)?;

        let spa_file = apps_dir.join(format!("{app}.spa"));
        if spa_file.exists() {
            let _ = std::fs::remove_file(&spa_file);
        }
    }

    let xpui_dst = apps_dir.join("xpui");

    // 1. Write colors.css and user.css
    let theme_dir = paths.themes_dir.join(&cfg.current_theme);
    let scheme_map = if cfg.replace_colors {
        parse_color_ini_scheme(&theme_dir.join("color.ini"), &cfg.color_scheme)
    } else {
        BTreeMap::new()
    };

    std::fs::write(xpui_dst.join("colors.css"), generate_colors_css(&scheme_map))?;

    let user_css = if cfg.inject_css && theme_dir.join("user.css").exists() {
        std::fs::read_to_string(theme_dir.join("user.css")).unwrap_or_default()
    } else {
        String::new()
    };
    let snippets_path = paths.config_dir.join("snippets.css");
    let snippets_css = std::fs::read_to_string(&snippets_path).unwrap_or_default();
    let combined_css = if snippets_css.is_empty() {
        user_css
    } else {
        format!("{user_css}\n\n/* Aquatify Marketplace Snippets */\n{snippets_css}")
    };
    std::fs::write(xpui_dst.join("user.css"), combined_css)?;

    // 2. Copy theme assets if present
    let assets_dir = theme_dir.join("assets");
    if assets_dir.exists() {
        copy_dir_recursive(&assets_dir, &xpui_dst)?;
    }

    // 3. Copy jsHelper scripts into xpui/helper/
    let helper_dst = xpui_dst.join("helper");
    std::fs::create_dir_all(&helper_dst)?;
    let mut helper_tags = Vec::new();
    let wrapper_src = paths.js_helper_dir.join("spicetifyWrapper.js");
    if wrapper_src.exists() {
        std::fs::copy(&wrapper_src, helper_dst.join("spicetifyWrapper.js"))?;
        helper_tags.push(r#"<script defer src="helper/spicetifyWrapper.js"></script>"#.to_string());
    }

    for (enabled, file) in [
        (cfg.sidebar_config, "sidebarConfig.js"),
        (cfg.home_config, "homeConfig.js"),
        (cfg.experimental_features, "expFeatures.js"),
    ] {
        let src = paths.js_helper_dir.join(file);
        if enabled && src.exists() {
            std::fs::copy(&src, helper_dst.join(file))?;
            helper_tags.push(format!(r#"<script defer src="helper/{file}"></script>"#));
        }
    }

    // 4. Copy theme.js + enabled extensions
    let ext_dst_dir = xpui_dst.join("extensions");
    std::fs::create_dir_all(&ext_dst_dir)?;

    let mut script_tags = Vec::new();
    if cfg.inject_theme_js && theme_dir.join("theme.js").exists() {
        std::fs::copy(theme_dir.join("theme.js"), ext_dst_dir.join("theme.js"))?;
        script_tags.push(r#"<script defer src="extensions/theme.js"></script>"#.to_string());
    }

    for ext in &cfg.extensions {
        let src = paths.extensions_dir.join(ext);
        if src.exists() {
            std::fs::copy(&src, ext_dst_dir.join(ext))?;
            if ext.ends_with(".mjs") {
                script_tags.push(format!(r#"<script defer type="module" src="extensions/{ext}"></script>"#));
            } else {
                script_tags.push(format!(r#"<script defer src="extensions/{ext}"></script>"#));
            }
        }
    }

    // 5. Copy enabled CustomApps (including Marketplace, lyrics-plus, new-releases, reddit)
    for app_name in &cfg.custom_apps {
        let app_src = paths.custom_apps_dir.join(app_name);
        if !app_src.exists() {
            continue;
        }
        let app_dst = ext_dst_dir.join(app_name);
        copy_dir_recursive(&app_src, &app_dst)?;

        let manifest_path = app_src.join("manifest.json");
        if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(files) = json.get("subfiles_extension").and_then(|v| v.as_array()) {
                    for f in files {
                        if let Some(fname) = f.as_str() {
                            if fname.ends_with(".mjs") {
                                script_tags.push(format!(
                                    r#"<script defer type="module" src="extensions/{app_name}/{fname}"></script>"#
                                ));
                            } else {
                                script_tags.push(format!(
                                    r#"<script defer src="extensions/{app_name}/{fname}"></script>"#
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    // 5b. Extract V8 snapshot modules if present (Spotify 1.2.64+)
    if let Some(sp_dir) = &paths.spotify_dir {
        extract_v8_snapshot_modules(sp_dir, &xpui_dst);
    }

    // 5c. Apply css-map.json class translations to xpui CSS files
    apply_css_map(&paths.js_helper_dir.join("css-map.json"), &xpui_dst);

    // 6. Patch xpui/index.html
    let index_html_path = xpui_dst.join("index.html");
    if index_html_path.exists() {
        let html = std::fs::read_to_string(&index_html_path)?;
        let patched_html = inject_into_index_html(&html, cfg, &helper_tags, &script_tags);
        std::fs::write(&index_html_path, patched_html)?;
    }

    // 7. Preprocess xpui.js (Sentry / UI logging)
    let xpui_js_path = xpui_dst.join("xpui.js");
    if xpui_js_path.exists() && (cfg.disable_sentry || cfg.disable_ui_logging) {
        let js = std::fs::read_to_string(&xpui_js_path)?;
        let patched_js = preprocess_js(&js, cfg);
        std::fs::write(&xpui_js_path, patched_js)?;
    }

    Ok(())
}

pub fn restore_spotify(paths: &AquatifyPaths) -> Result<()> {
    let apps_dir = paths
        .spotify_apps_dir()
        .context("Spotify Apps directory not found")?;

    if !paths.backup_dir.join("xpui.spa").exists() {
        bail!("No backup found in {}", paths.backup_dir.display());
    }

    for app in ["xpui", "login"] {
        let folder = apps_dir.join(app);
        if folder.exists() {
            std::fs::remove_dir_all(&folder)?;
        }
    }

    for entry in std::fs::read_dir(&paths.backup_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("spa") {
            std::fs::copy(&path, apps_dir.join(entry.file_name()))?;
        }
    }

    Ok(())
}

fn inject_into_index_html(
    html: &str,
    cfg: &AquatifyConfig,
    helper_tags: &[String],
    script_tags: &[String],
) -> String {
    let mut out = html.to_string();
    let css_block = r#"<link rel="stylesheet" class="userCSS" href="colors.css">
<link rel="stylesheet" class="userCSS" href="user.css">"#;

    if !out.contains("href=\"colors.css\"") {
        out = out.replace("</head>", &format!("{css_block}\n</head>"));
    }

    let exts_json = serde_json::to_string(&cfg.extensions).unwrap_or_else(|_| "[]".into());
    let apps_json = serde_json::to_string(&cfg.custom_apps).unwrap_or_else(|_| "[]".into());
    let config_script = format!(
        r#"<script>
window.Spicetify = window.Spicetify || {{}};
Spicetify.Config = {{
  version: "aquatify-1.0.0",
  current_theme: {:?},
  color_scheme: {:?},
  extensions: {},
  custom_apps: {},
  check_spicetify_update: false
}};
</script>"#,
        cfg.current_theme, cfg.color_scheme, exts_json, apps_json
    );

    if out.contains(r#"src="/xpui-snapshot.js""#) && !out.contains("xpui-modules.js") {
        out = out.replace(
            r#"<script defer="defer" src="/xpui-snapshot.js"></script>"#,
            r#"<script defer="defer" src="/xpui-modules.js"></script><script defer="defer" src="/xpui-snapshot.js"></script>"#,
        );
    }

    let mut body_inject = vec![config_script];
    body_inject.extend(helper_tags.iter().cloned());
    body_inject.extend(script_tags.iter().cloned());

    out = out.replace("</body>", &format!("{}\n</body>", body_inject.join("\n")));
    out
}

fn preprocess_js(js: &str, cfg: &AquatifyConfig) -> String {
    let mut out = js.to_string();
    if cfg.disable_sentry {
        if let Ok(re) = Regex::new(r"sentry\.io") {
            out = re.replace_all(&out, "localhost.invalid").to_string();
        }
    }
    if cfg.disable_ui_logging {
        if let Ok(re) = Regex::new(r"sp://logging/v3/") {
            out = re.replace_all(&out, "sp://disabled-logging/").to_string();
        }
    }
    out
}

fn generate_colors_css(scheme: &BTreeMap<String, String>) -> String {
    if scheme.is_empty() {
        return String::new();
    }
    let mut css = String::from(":root, .encore-dark-theme, .encore-base-set {\n");
    for (k, v) in scheme {
        let hex = v.trim_start_matches('#');
        css.push_str(&format!("  --spice-{k}: #{hex};\n"));
        if let Some((r, g, b)) = hex_to_rgb(hex) {
            css.push_str(&format!("  --spice-rgb-{k}: {r}, {g}, {b};\n"));
        }
    }
    // Map Spicetify keys to Spotify's native Encore CSS variables so colors apply immediately
    let mappings = [
        ("main", "--background-base"),
        ("main-elevated", "--background-elevated-base"),
        ("highlight", "--background-highlight"),
        ("highlight-elevated", "--background-elevated-highlight"),
        ("highlight", "--background-press"),
        ("card", "--background-tinted-base"),
        ("highlight", "--background-tinted-highlight"),
        ("highlight-elevated", "--background-tinted-press"),
        ("text", "--text-base"),
        ("subtext", "--text-subdued"),
        ("button", "--essential-bright-accent"),
        ("button", "--background-bright-accent"),
        ("button-active", "--essential-positive"),
        ("button", "--essential-announcement"),
        ("misc", "--text-bright-accent"),
        ("misc", "--decorative-base"),
    ];
    for (spice_key, encore_var) in mappings {
        if let Some(val) = scheme.get(spice_key) {
            let hex = val.trim_start_matches('#');
            css.push_str(&format!("  {encore_var}: #{hex} !important;\n"));
        }
    }
    css.push_str("}\n");
    css
}

fn extract_v8_snapshot_modules(spotify_dir: &Path, xpui_dst: &Path) {
    let Ok(entries) = std::fs::read_dir(spotify_dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("v8_context_snapshot") && name.ends_with(".bin") {
            let Ok(bytes) = std::fs::read(entry.path()) else { continue };
            // Decode UTF-16LE pairs to locate `var __webpack_modules__={` ... `xpui-modules.js.map`
            let mut u16s = Vec::with_capacity(bytes.len() / 2);
            for chunk in bytes.chunks_exact(2) {
                u16s.push(u16::from_le_bytes([chunk[0], chunk[1]]));
            }
            let text = String::from_utf16_lossy(&u16s);
            if let Some(start) = text.find("var __webpack_modules__={") {
                if let Some(rel_end) = text[start..].find("xpui-modules.js.map") {
                    let end = start + rel_end + "xpui-modules.js.map".len();
                    let _ = std::fs::write(xpui_dst.join("xpui-modules.js"), &text[start..end]);
                    break;
                }
            }
        }
    }
}

fn apply_css_map(css_map_path: &Path, xpui_dst: &Path) {
    let Ok(raw) = std::fs::read_to_string(css_map_path) else { return };
    let Ok(map) = serde_json::from_str::<std::collections::HashMap<String, String>>(&raw) else { return };
    let Ok(entries) = std::fs::read_dir(xpui_dst) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("css") {
            let fname = entry.file_name().to_string_lossy().to_string();
            if fname == "colors.css" || fname == "user.css" {
                continue;
            }
            if let Ok(mut css) = std::fs::read_to_string(&path) {
                let mut changed = false;
                for (obf, clean) in &map {
                    if css.contains(obf.as_str()) {
                        css = css.replace(obf.as_str(), clean.as_str());
                        changed = true;
                    }
                }
                if changed {
                    let _ = std::fs::write(&path, css);
                }
            }
        }
    }
}

fn hex_to_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((r, g, b))
}

fn unzip_archive(archive_path: &Path, target_dir: &Path) -> Result<()> {
    let file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(file)?;
    std::fs::create_dir_all(target_dir)?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(rel_path) = entry.enclosed_name() else {
            continue;
        };
        let out_path = target_dir.join(rel_path);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut outfile = File::create(&out_path)?;
            io::copy(&mut entry, &mut outfile)?;
        }
    }
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    for entry in WalkDir::new(src) {
        let entry = entry?;
        let rel = entry.path().strip_prefix(src)?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
