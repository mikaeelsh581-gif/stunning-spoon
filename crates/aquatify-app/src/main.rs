#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aquatify_core::{
    config::{
        list_custom_apps, list_extensions, list_themes, AquatifyConfig, CustomAppInfo,
        ExtensionInfo, ThemeInfo,
    },
    marketplace::{fetch_live_github_marketplace, get_marketplace_catalog, install_marketplace_item, MarketplaceItem},
    patcher::{apply_patches, backup_spotify, get_status, restore_spotify, PatchStatus, SpotifyState},
    paths::seed_bundled_assets,
    watcher::{
        is_spotify_running, is_windows_autostart_enabled, kill_spotify, launch_spotify, restart_spotify,
        set_windows_autostart,
    },
    AquatifyPaths,
};
use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WindowEvent,
};

#[derive(Serialize)]
struct DashboardPayload {
    status: PatchStatus,
    config: AquatifyConfig,
    themes: Vec<ThemeInfo>,
    extensions: Vec<ExtensionInfo>,
    custom_apps: Vec<CustomAppInfo>,
    marketplace: Vec<MarketplaceItem>,
    spotify_running: bool,
    autostart_enabled: bool,
}

#[tauri::command]
fn get_dashboard() -> Result<DashboardPayload, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    let status = get_status(&paths, &cfg);
    let themes = list_themes(&paths.themes_dir);
    let extensions = list_extensions(&paths.extensions_dir, &cfg.extensions);
    let custom_apps = list_custom_apps(&paths.custom_apps_dir, &cfg.custom_apps);
    let marketplace = get_marketplace_catalog(&paths, &cfg);
    Ok(DashboardPayload {
        status,
        config: cfg,
        themes,
        extensions,
        custom_apps,
        marketplace,
        spotify_running: is_spotify_running(),
        autostart_enabled: is_windows_autostart_enabled(),
    })
}

#[tauri::command]
fn cmd_backup() -> Result<Vec<String>, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    backup_spotify(&paths).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_apply(theme: Option<String>, scheme: Option<String>, restart: bool) -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    if let Some(t) = theme {
        cfg.current_theme = t;
    }
    if let Some(s) = scheme {
        cfg.color_scheme = s;
    }
    cfg.save(&paths).map_err(|e| e.to_string())?;
    kill_spotify();
    std::thread::sleep(std::time::Duration::from_millis(750));
    apply_patches(&paths, &cfg).map_err(|e| e.to_string())?;
    if restart {
        let _ = launch_spotify(&paths, &cfg.spotify_launch_flags);
    }
    Ok(format!("Applied {} ({})", cfg.current_theme, cfg.color_scheme))
}

#[tauri::command]
fn cmd_restore(restart: bool) -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    kill_spotify();
    std::thread::sleep(std::time::Duration::from_millis(750));
    restore_spotify(&paths).map_err(|e| e.to_string())?;
    if restart {
        let _ = launch_spotify(&paths, &cfg.spotify_launch_flags);
    }
    Ok("Restored Spotify to vanilla state".to_string())
}

#[tauri::command]
fn cmd_toggle_extension(filename: String, enabled: bool) -> Result<Vec<String>, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    cfg.extensions.retain(|e| e != &filename);
    if enabled {
        cfg.extensions.push(filename);
    }
    cfg.save(&paths).map_err(|e| e.to_string())?;
    Ok(cfg.extensions)
}

#[tauri::command]
fn cmd_toggle_custom_app(name: String, enabled: bool) -> Result<Vec<String>, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    cfg.custom_apps.retain(|a| a != &name);
    if enabled {
        cfg.custom_apps.push(name);
    }
    cfg.save(&paths).map_err(|e| e.to_string())?;
    Ok(cfg.custom_apps)
}

#[tauri::command]
fn cmd_install_marketplace_item(item: MarketplaceItem) -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    install_marketplace_item(&paths, &mut cfg, &item).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_sync_marketplace() -> Result<Vec<MarketplaceItem>, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    fetch_live_github_marketplace(&paths, &cfg).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_save_hook_settings(
    auto_open_on_spotify: bool,
    auto_reapply_on_update: bool,
    start_with_windows: bool,
    disable_sentry: bool,
    disable_ui_logging: bool,
    experimental_features: bool,
    home_config: bool,
    sidebar_config: bool,
    inject_css: bool,
    replace_colors: bool,
    inject_theme_js: bool,
) -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    cfg.auto_open_on_spotify = auto_open_on_spotify;
    cfg.auto_reapply_on_update = auto_reapply_on_update;
    cfg.start_with_windows = start_with_windows;
    cfg.disable_sentry = disable_sentry;
    cfg.disable_ui_logging = disable_ui_logging;
    cfg.experimental_features = experimental_features;
    cfg.home_config = home_config;
    cfg.sidebar_config = sidebar_config;
    cfg.inject_css = inject_css;
    cfg.replace_colors = replace_colors;
    cfg.inject_theme_js = inject_theme_js;
    cfg.save(&paths).map_err(|e| e.to_string())?;

    if let Ok(exe) = std::env::current_exe() {
        let exe_str = exe.to_string_lossy().to_string();
        let _ = set_windows_autostart(start_with_windows, &exe_str);
    }
    Ok("Settings saved (click Apply & Restart to push to Spotify)".to_string())
}

#[tauri::command]
fn cmd_set_spotify_path(path: String) -> Result<String, String> {
    let clean = path.trim().trim_matches('"').to_string();
    let paths = AquatifyPaths::resolve(Some(&clean)).map_err(|e| e.to_string())?;
    if paths.spotify_dir.is_none() {
        return Err(format!("No Spotify Apps folder found at: {}", clean));
    }
    let mut cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    cfg.spotify_path = clean.clone();
    cfg.save(&paths).map_err(|e| e.to_string())?;
    Ok(format!("Spotify path saved: {}", clean))
}

#[tauri::command]
fn cmd_launch_spotify() -> Result<String, String> {
    let paths = AquatifyPaths::resolve(None).map_err(|e| e.to_string())?;
    let cfg = AquatifyConfig::load_or_create(&paths).map_err(|e| e.to_string())?;
    launch_spotify(&paths, &cfg.spotify_launch_flags).map_err(|e| e.to_string())?;
    Ok("Spotify launched".to_string())
}


fn start_spotify_marketplace_bridge() {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    std::thread::spawn(|| {
        let Ok(listener) = TcpListener::bind("127.0.0.1:47921") else { return };
        for stream in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut buf = [0u8; 16384];
                let Ok(n) = stream.read(&mut buf) else { return };
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let parts: Vec<&str> = first_line.split_whitespace().collect();
                let method = parts.first().copied().unwrap_or("");
                let path = parts.get(1).copied().unwrap_or("/");

                let (status, body) = if method == "OPTIONS" {
                    ("204 No Content", String::new())
                } else if method == "GET" && path == "/catalog" {
                    let out = (|| -> anyhow::Result<String> {
                        let paths = AquatifyPaths::resolve(None)?;
                        let cfg = AquatifyConfig::load_or_create(&paths)?;
                        Ok(serde_json::to_string(&get_marketplace_catalog(&paths, &cfg))?)
                    })().unwrap_or_else(|_| "[]".into());
                    ("200 OK", out)
                } else if method == "GET" && path == "/sync" {
                    let out = (|| -> anyhow::Result<String> {
                        let paths = AquatifyPaths::resolve(None)?;
                        let cfg = AquatifyConfig::load_or_create(&paths)?;
                        Ok(serde_json::to_string(&fetch_live_github_marketplace(&paths, &cfg)?)?)
                    })().unwrap_or_else(|_| "[]".into());
                    ("200 OK", out)
                } else if method == "POST" && path == "/install" {
                    let json_body = req.split("\r\n\r\n").nth(1).unwrap_or("").trim_end_matches('\0');
                    let out = (|| -> anyhow::Result<String> {
                        let item: MarketplaceItem = serde_json::from_str(json_body)?;
                        let paths = AquatifyPaths::resolve(None)?;
                        let mut cfg = AquatifyConfig::load_or_create(&paths)?;
                        let msg = install_marketplace_item(&paths, &mut cfg, &item)?;
                        Ok(serde_json::json!({ "ok": true, "message": msg }).to_string())
                    })().unwrap_or_else(|e| serde_json::json!({ "ok": false, "error": e.to_string() }).to_string());
                    ("200 OK", out)
                } else if method == "POST" && path == "/apply" {
                    let out = (|| -> anyhow::Result<String> {
                        let paths = AquatifyPaths::resolve(None)?;
                        let cfg = AquatifyConfig::load_or_create(&paths)?;
                        kill_spotify();
                        std::thread::sleep(std::time::Duration::from_millis(750));
                        apply_patches(&paths, &cfg)?;
                        let _ = launch_spotify(&paths, &cfg.spotify_launch_flags);
                        Ok(r#"{"ok":true}"#.to_string())
                    })().unwrap_or_else(|e| serde_json::json!({ "ok": false, "error": e.to_string() }).to_string());
                    ("200 OK", out)
                } else {
                    ("404 Not Found", "{}".into())
                };

                let resp = format!(
                    "HTTP/1.1 {status}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            });
        }
    });
}

fn main() {
    let start_minimized = std::env::args().any(|a| a == "--minimized");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_dashboard,
            cmd_backup,
            cmd_apply,
            cmd_restore,
            cmd_toggle_extension,
            cmd_toggle_custom_app,
            cmd_install_marketplace_item,
            cmd_sync_marketplace,
            cmd_save_hook_settings,
            cmd_launch_spotify,
            cmd_set_spotify_path
        ])
        .setup(move |app| {
            // Seed bundled Themes, Extensions, CustomApps, and jsHelper into %APPDATA%\aquatify
            if let Ok(paths) = AquatifyPaths::resolve(None) {
                let res_dir = app.path().resource_dir().ok();
                seed_bundled_assets(&paths, res_dir.as_deref());
                let _ = AquatifyConfig::load_or_create(&paths);
            }

            if start_minimized {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
            }

            let show_item = MenuItem::with_id(app, "show", "Open Aquatify Studio", true, None::<&str>)?;
            let apply_item = MenuItem::with_id(app, "apply", "Apply Active Theme", true, None::<&str>)?;
            let launch_item = MenuItem::with_id(app, "launch", "Launch Spotify", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit Watcher", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &apply_item, &launch_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("Aquatify - Spotify Watcher")
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(win) = tray.app_handle().get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                })
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                    "apply" => {
                        if let Ok(paths) = AquatifyPaths::resolve(None) {
                            if let Ok(cfg) = AquatifyConfig::load_or_create(&paths) {
                                let _ = apply_patches(&paths, &cfg);
                                let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
                            }
                        }
                    }
                    "launch" => {
                        if let Ok(paths) = AquatifyPaths::resolve(None) {
                            if let Ok(cfg) = AquatifyConfig::load_or_create(&paths) {
                                let _ = launch_spotify(&paths, &cfg.spotify_launch_flags);
                            }
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            start_spotify_marketplace_bridge();

            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut was_running = is_spotify_running();
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    let running = is_spotify_running();
                    if running && !was_running {
                        if let Ok(paths) = AquatifyPaths::resolve(None) {
                            if let Ok(cfg) = AquatifyConfig::load_or_create(&paths) {
                                if cfg.auto_reapply_on_update {
                                    let st = get_status(&paths, &cfg);
                                    if st.state == SpotifyState::Vanilla {
                                        let _ = backup_spotify(&paths);
                                        let _ = apply_patches(&paths, &cfg);
                                        let _ = restart_spotify(&paths, &cfg.spotify_launch_flags);
                                    }
                                }
                                if cfg.auto_open_on_spotify {
                                    if let Some(win) = handle.get_webview_window("main") {
                                        let _ = win.show();
                                        let _ = win.unminimize();
                                        let _ = win.set_focus();
                                        let _ = handle.emit("spotify-launched", true);
                                    }
                                }
                            }
                        }
                    }
                    was_running = running;
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Aquatify Studio");
}
