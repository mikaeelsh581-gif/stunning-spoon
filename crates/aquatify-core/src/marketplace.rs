use crate::config::AquatifyConfig;
use crate::paths::AquatifyPaths;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read};
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketplaceItem {
    pub id: String,
    pub name: String,
    pub kind: String, // "extension" | "theme" | "snippet" | "custom_app"
    pub author: String,
    pub description: String,
    pub stars: u64,
    pub tags: Vec<String>,
    pub repo_url: String,
    pub download_url: String,
    pub css_snippet: Option<String>,
    pub installed: bool,
    pub enabled: bool,
}

pub fn get_marketplace_catalog(paths: &AquatifyPaths, cfg: &AquatifyConfig) -> Vec<MarketplaceItem> {
    let items = vec![
        // Custom Apps (including Spicetify Marketplace + all bundled CustomApps)
        MarketplaceItem {
            id: "spicetify-marketplace".into(),
            name: "Spicetify Marketplace".into(),
            kind: "custom_app".into(),
            author: "spicetify".into(),
            description: "Official in-Spotify Marketplace tab for themes, extensions, apps, and snippets.".into(),
            stars: 4900,
            tags: vec!["official".into(), "marketplace".into()],
            repo_url: "https://github.com/spicetify/marketplace".into(),
            download_url: "https://github.com/spicetify/marketplace/releases/latest/download/marketplace.zip".into(),
            css_snippet: None,
            installed: paths.custom_apps_dir.join("marketplace").exists(),
            enabled: cfg.custom_apps.iter().any(|a| a == "marketplace"),
        },
        MarketplaceItem {
            id: "lyrics-plus".into(),
            name: "Lyrics Plus".into(),
            kind: "custom_app".into(),
            author: "spicetify".into(),
            description: "Synced, unsynced, and karaoke lyrics from Musixmatch, Genius, Netease, and LRCLIB.".into(),
            stars: 1850,
            tags: vec!["lyrics".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:CustomApps/lyrics-plus".into(),
            css_snippet: None,
            installed: paths.custom_apps_dir.join("lyrics-plus").exists(),
            enabled: cfg.custom_apps.iter().any(|a| a == "lyrics-plus"),
        },
        MarketplaceItem {
            id: "new-releases".into(),
            name: "New Releases".into(),
            kind: "custom_app".into(),
            author: "spicetify".into(),
            description: "Aggregates new album, single, and podcast releases from followed artists.".into(),
            stars: 920,
            tags: vec!["releases".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:CustomApps/new-releases".into(),
            css_snippet: None,
            installed: paths.custom_apps_dir.join("new-releases").exists(),
            enabled: cfg.custom_apps.iter().any(|a| a == "new-releases"),
        },
        MarketplaceItem {
            id: "reddit".into(),
            name: "Reddit Music Feeds".into(),
            kind: "custom_app".into(),
            author: "spicetify".into(),
            description: "Browse and play tracks directly from music subreddits inside Spotify.".into(),
            stars: 640,
            tags: vec!["social".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:CustomApps/reddit".into(),
            css_snippet: None,
            installed: paths.custom_apps_dir.join("reddit").exists(),
            enabled: cfg.custom_apps.iter().any(|a| a == "reddit"),
        },
        // Themes
        MarketplaceItem {
            id: "Glassify".into(),
            name: "Glassify".into(),
            kind: "theme".into(),
            author: "sanoojes".into(),
            description: "Fluid glassmorphic theme for Spotify with translucent surfaces and smooth animations.".into(),
            stars: 61,
            tags: vec!["glass".into(), "fluid".into()],
            repo_url: "https://github.com/sanoojes/spicetify-glassify".into(),
            download_url: "github-theme:sanoojes/spicetify-glassify:".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("Glassify").exists(),
            enabled: cfg.current_theme == "Glassify",
        },
        MarketplaceItem {
            id: "Mikaeel Them".into(),
            name: "Mikaeel Them".into(),
            kind: "theme".into(),
            author: "Mikaeel2114".into(),
            description: "Signature 60-30-10 Obsidian Glass & Light Aqua theme with MidnightViolet and EmeraldGlass schemes.".into(),
            stars: 5000,
            tags: vec!["featured".into(), "aqua".into(), "bundled".into()],
            repo_url: "https://github.com/Mikaeel2114".into(),
            download_url: "bundled:Themes/Mikaeel Them".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("Mikaeel Them").exists(),
            enabled: cfg.current_theme == "Mikaeel Them",
        },
        MarketplaceItem {
            id: "AquatifyObsidian".into(),
            name: "Aquatify Obsidian".into(),
            kind: "theme".into(),
            author: "Mikaeel2114".into(),
            description: "60-30-10 Deep Obsidian & Light Aqua glassmorphic theme built for Aquatify Studio.".into(),
            stars: 999,
            tags: vec!["dark".into(), "aqua".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/spicetify-themes".into(),
            download_url: "bundled:Themes/AquatifyObsidian".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("AquatifyObsidian").exists(),
            enabled: cfg.current_theme == "AquatifyObsidian",
        },
        MarketplaceItem {
            id: "SpicetifyDefault".into(),
            name: "Spicetify Default".into(),
            kind: "theme".into(),
            author: "spicetify".into(),
            description: "Classic Spicetify color-scheme base theme with green-dark palette.".into(),
            stars: 1400,
            tags: vec!["classic".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Themes/SpicetifyDefault".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("SpicetifyDefault").exists(),
            enabled: cfg.current_theme == "SpicetifyDefault",
        },
        MarketplaceItem {
            id: "catppuccin".into(),
            name: "Catppuccin".into(),
            kind: "theme".into(),
            author: "catppuccin".into(),
            description: "Soothing pastel theme for Spotify (Mocha, Macchiato, Frappe, Latte).".into(),
            stars: 2100,
            tags: vec!["pastel".into(), "dark".into()],
            repo_url: "https://github.com/catppuccin/spicetify".into(),
            download_url: "github-theme:catppuccin/spicetify:catppuccin".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("catppuccin").exists(),
            enabled: cfg.current_theme == "catppuccin",
        },
        MarketplaceItem {
            id: "Comfy".into(),
            name: "Comfy".into(),
            kind: "theme".into(),
            author: "Comfy-Themes".into(),
            description: "Clean rounded cards, translucent gradients, and customizable Spotify layout.".into(),
            stars: 1950,
            tags: vec!["glass".into(), "modern".into()],
            repo_url: "https://github.com/Comfy-Themes/Spicetify".into(),
            download_url: "github-theme:Comfy-Themes/Spicetify:Comfy".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("Comfy").exists(),
            enabled: cfg.current_theme == "Comfy",
        },
        MarketplaceItem {
            id: "Bloom".into(),
            name: "Bloom".into(),
            kind: "theme".into(),
            author: "nimsandu".into(),
            description: "Fluent Design / Windows 11 Mica-inspired theme for Spotify.".into(),
            stars: 1620,
            tags: vec!["fluent".into(), "windows".into()],
            repo_url: "https://github.com/nimsandu/spicetify-bloom".into(),
            download_url: "github-theme:nimsandu/spicetify-bloom:src".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("Bloom").exists(),
            enabled: cfg.current_theme == "Bloom",
        },
        MarketplaceItem {
            id: "StarryNight".into(),
            name: "StarryNight".into(),
            kind: "theme".into(),
            author: "spicetify".into(),
            description: "Deep midnight sky palette with animated starlight accents.".into(),
            stars: 1380,
            tags: vec!["dark".into(), "animated".into()],
            repo_url: "https://github.com/spicetify/spicetify-themes".into(),
            download_url: "github-theme:spicetify/spicetify-themes:StarryNight".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("StarryNight").exists(),
            enabled: cfg.current_theme == "StarryNight",
        },
        MarketplaceItem {
            id: "Sleek".into(),
            name: "Sleek".into(),
            kind: "theme".into(),
            author: "spicetify".into(),
            description: "Minimalist high-contrast theme with multiple curated color schemes.".into(),
            stars: 1290,
            tags: vec!["minimal".into(), "dark".into()],
            repo_url: "https://github.com/spicetify/spicetify-themes".into(),
            download_url: "github-theme:spicetify/spicetify-themes:Sleek".into(),
            css_snippet: None,
            installed: paths.themes_dir.join("Sleek").exists(),
            enabled: cfg.current_theme == "Sleek",
        },
        // Extensions (Community + ALL 10 bundled Spicetify extensions)
        MarketplaceItem {
            id: "adblock.js".into(),
            name: "Adblockify".into(),
            kind: "extension".into(),
            author: "rxri".into(),
            description: "Blocks Spotify audio, video, and UI banner ads seamlessly.".into(),
            stars: 3400,
            tags: vec!["adblock".into(), "popular".into()],
            repo_url: "https://github.com/rxri/spicetify-extensions".into(),
            download_url: "https://raw.githubusercontent.com/rxri/spicetify-extensions/main/adblock/adblock.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("adblock.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "adblock.js"),
        },
        MarketplaceItem {
            id: "fullAppDisplay.js".into(),
            name: "Full App Display".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Minimalist full-screen album art and now-playing visualizer.".into(),
            stars: 1500,
            tags: vec!["display".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/fullAppDisplay.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("fullAppDisplay.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "fullAppDisplay.js"),
        },
        MarketplaceItem {
            id: "popupLyrics.js".into(),
            name: "Popup Lyrics".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Floating Picture-in-Picture synced lyrics window.".into(),
            stars: 1320,
            tags: vec!["lyrics".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/popupLyrics.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("popupLyrics.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "popupLyrics.js"),
        },
        MarketplaceItem {
            id: "shuffle+.js".into(),
            name: "Shuffle+".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "True Fisher-Yates unbiased playlist, album, and artist shuffling.".into(),
            stars: 1180,
            tags: vec!["playback".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/shuffle+.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("shuffle+.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "shuffle+.js"),
        },
        MarketplaceItem {
            id: "keyboardShortcut.js".into(),
            name: "Keyboard Shortcut".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Vim-style and power-user keyboard shortcuts for navigating Spotify.".into(),
            stars: 890,
            tags: vec!["navigation".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/keyboardShortcut.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("keyboardShortcut.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "keyboardShortcut.js"),
        },
        MarketplaceItem {
            id: "bookmark.js".into(),
            name: "Bookmark".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Save track timestamps, albums, and episodes for quick recall.".into(),
            stars: 760,
            tags: vec!["utility".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/bookmark.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("bookmark.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "bookmark.js"),
        },
        MarketplaceItem {
            id: "loopyLoop.js".into(),
            name: "Loopy Loop".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Set custom A-B loop start and end markers on any track.".into(),
            stars: 710,
            tags: vec!["playback".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/loopyLoop.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("loopyLoop.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "loopyLoop.js"),
        },
        MarketplaceItem {
            id: "trashbin.js".into(),
            name: "Trash Bin".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Auto-skip disliked songs and artists with one click.".into(),
            stars: 690,
            tags: vec!["playback".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/trashbin.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("trashbin.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "trashbin.js"),
        },
        MarketplaceItem {
            id: "autoSkipExplicit.js".into(),
            name: "Auto Skip Explicit".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Automatically skips tracks marked as explicit.".into(),
            stars: 520,
            tags: vec!["filter".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/autoSkipExplicit.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("autoSkipExplicit.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "autoSkipExplicit.js"),
        },
        MarketplaceItem {
            id: "autoSkipVideo.js".into(),
            name: "Auto Skip Video".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Automatically skips video-only episodes and music videos.".into(),
            stars: 480,
            tags: vec!["filter".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/autoSkipVideo.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("autoSkipVideo.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "autoSkipVideo.js"),
        },
        MarketplaceItem {
            id: "webnowplaying.js".into(),
            name: "WebNowPlaying".into(),
            kind: "extension".into(),
            author: "spicetify".into(),
            description: "Broadcasts now-playing metadata to Rainmeter, OBS, and desktop widgets.".into(),
            stars: 830,
            tags: vec!["integration".into(), "bundled".into()],
            repo_url: "https://github.com/spicetify/cli".into(),
            download_url: "bundled:Extensions/webnowplaying.js".into(),
            css_snippet: None,
            installed: paths.extensions_dir.join("webnowplaying.js").exists(),
            enabled: cfg.extensions.iter().any(|e| e == "webnowplaying.js"),
        },
        // CSS Snippets
        MarketplaceItem {
            id: "snippet-hide-upgrade".into(),
            name: "Hide Upgrade Button".into(),
            kind: "snippet".into(),
            author: "spicetify".into(),
            description: "Removes the Upgrade to Premium button from the top bar.".into(),
            stars: 950,
            tags: vec!["cleanup".into(), "css".into()],
            repo_url: "https://github.com/spicetify/marketplace".into(),
            download_url: "snippet".into(),
            css_snippet: Some(".main-topBar-UpgradeButton, button[title*='Upgrade'] { display: none !important; }".into()),
            installed: is_snippet_enabled(paths, "snippet-hide-upgrade"),
            enabled: is_snippet_enabled(paths, "snippet-hide-upgrade"),
        },
        MarketplaceItem {
            id: "snippet-rounded-covers".into(),
            name: "Rounded Album Art".into(),
            kind: "snippet".into(),
            author: "spicetify".into(),
            description: "Adds smooth 12px border radius to album art and playlist cards.".into(),
            stars: 840,
            tags: vec!["ui".into(), "css".into()],
            repo_url: "https://github.com/spicetify/marketplace".into(),
            download_url: "snippet".into(),
            css_snippet: Some(".main-image-image, .main-cardImage-image { border-radius: 12px !important; }".into()),
            installed: is_snippet_enabled(paths, "snippet-rounded-covers"),
            enabled: is_snippet_enabled(paths, "snippet-rounded-covers"),
        },
        MarketplaceItem {
            id: "snippet-hide-ads-banner".into(),
            name: "Hide Home & Leaderboard Banners".into(),
            kind: "snippet".into(),
            author: "spicetify".into(),
            description: "Collapses sponsored home banners and ad containers.".into(),
            stars: 1120,
            tags: vec!["cleanup".into(), "css".into()],
            repo_url: "https://github.com/spicetify/marketplace".into(),
            download_url: "snippet".into(),
            css_snippet: Some(".main-leaderboardComponent-container, .sponsor-container { display: none !important; }".into()),
            installed: is_snippet_enabled(paths, "snippet-hide-ads-banner"),
            enabled: is_snippet_enabled(paths, "snippet-hide-ads-banner"),
        },
    ];

    items
}

pub fn fetch_live_github_marketplace(
    paths: &AquatifyPaths,
    cfg: &AquatifyConfig,
) -> Result<Vec<MarketplaceItem>> {
    let mut all = get_marketplace_catalog(paths, cfg);
    let mut seen: std::collections::HashSet<String> = all.iter().map(|i| i.id.clone()).collect();

    // Query GitHub Spicetify topics for live community mods
    let queries = [
        ("spicetify-extensions", "extension"),
        ("spicetify-themes", "theme"),
        ("spicetify-apps", "custom_app"),
    ];

    for (topic, kind) in queries {
        let url = format!(
            "https://api.github.com/search/repositories?q=topic:{topic}&sort=stars&order=desc&per_page=25"
        );
        if let Ok(resp) = ureq::get(&url)
            .set("User-Agent", "Aquatify-Studio/1.0")
            .set("Accept", "application/vnd.github+json")
            .call()
        {
            if let Ok(raw) = resp.into_string() {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                    if let Some(repos) = json.get("items").and_then(|v| v.as_array()) {
                    for repo in repos {
                        let name = repo.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let full_name = repo.get("full_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let owner = repo.get("owner").and_then(|o| o.get("login")).and_then(|v| v.as_str()).unwrap_or("community").to_string();
                        let desc = repo.get("description").and_then(|v| v.as_str()).unwrap_or("Community Spicetify mod").to_string();
                        let stars = repo.get("stargazers_count").and_then(|v| v.as_u64()).unwrap_or(0);
                        let html_url = repo.get("html_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let branch = repo.get("default_branch").and_then(|v| v.as_str()).unwrap_or("main").to_string();

                        if name.is_empty() || seen.contains(&name) {
                            continue;
                        }
                        seen.insert(name.clone());

                        let installed = match kind {
                            "theme" => paths.themes_dir.join(&name).exists(),
                            "custom_app" => paths.custom_apps_dir.join(&name).exists(),
                            _ => paths.extensions_dir.join(format!("{name}.js")).exists(),
                        };
                        let enabled = match kind {
                            "theme" => cfg.current_theme == name,
                            "custom_app" => cfg.custom_apps.iter().any(|a| a == &name),
                            _ => cfg.extensions.iter().any(|e| e == &format!("{name}.js")),
                        };

                        all.push(MarketplaceItem {
                            id: format!("gh:{full_name}"),
                            name,
                            kind: kind.to_string(),
                            author: owner,
                            description: desc,
                            stars,
                            tags: vec!["github".into(), kind.to_string()],
                            repo_url: html_url,
                            download_url: format!("github-repo:{full_name}:{branch}"),
                            css_snippet: None,
                            installed,
                            enabled,
                        });
                        }
                    }
                }
            }
        }
    }

    // Fetch official Spicetify Marketplace snippets.json
    if let Ok(resp) = ureq::get("https://raw.githubusercontent.com/spicetify/marketplace/main/resources/snippets.json")
        .set("User-Agent", "Aquatify-Studio/1.0")
        .call()
    {
        if let Ok(raw) = resp.into_string() {
            if let Ok(snippets) = serde_json::from_str::<Vec<serde_json::Value>>(&raw) {
                for sn in snippets.into_iter().take(30) {
                let title = sn.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let desc = sn.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let code = sn.get("code").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if title.is_empty() || code.is_empty() {
                    continue;
                }
                let id = format!("snippet-{}", title.to_lowercase().replace(' ', "-"));
                if seen.contains(&id) {
                    continue;
                }
                seen.insert(id.clone());
                let active = is_snippet_enabled(paths, &id);
                all.push(MarketplaceItem {
                    id,
                    name: title,
                    kind: "snippet".into(),
                    author: "spicetify-marketplace".into(),
                    description: desc,
                    stars: 500,
                    tags: vec!["snippet".into(), "css".into()],
                    repo_url: "https://github.com/spicetify/marketplace".into(),
                    download_url: "snippet".into(),
                    css_snippet: Some(code),
                    installed: active,
                    enabled: active,
                });
                }
            }
        }
    }

    Ok(all)
}

pub fn install_marketplace_item(
    paths: &AquatifyPaths,
    cfg: &mut AquatifyConfig,
    item: &MarketplaceItem,
) -> Result<String> {
    if item.kind == "snippet" {
        if let Some(css) = &item.css_snippet {
            toggle_snippet(paths, &item.id, css)?;
            return Ok(format!("Toggled snippet: {}", item.name));
        }
    }

    if item.download_url.starts_with("bundled:") {
        match item.kind.as_str() {
            "custom_app" => {
                if !cfg.custom_apps.iter().any(|a| a == &item.id) {
                    cfg.custom_apps.push(item.id.clone());
                }
            }
            "extension" => {
                if !cfg.extensions.iter().any(|e| e == &item.id) {
                    cfg.extensions.push(item.id.clone());
                }
            }
            "theme" => {
                cfg.current_theme = item.id.clone();
            }
            _ => {}
        }
        cfg.save(paths)?;
        return Ok(format!("Enabled {}", item.name));
    }

    if item.id == "spicetify-marketplace" {
        let resp = ureq::get(&item.download_url)
            .set("User-Agent", "Aquatify-Studio/1.0")
            .call()
            .context("Failed to download Spicetify Marketplace")?;
        let mut bytes = Vec::new();
        resp.into_reader().read_to_end(&mut bytes)?;
        let dest = paths.custom_apps_dir.join("marketplace");
        if dest.exists() {
            std::fs::remove_dir_all(&dest)?;
        }
        std::fs::create_dir_all(&dest)?;
        let mut archive = ZipArchive::new(Cursor::new(bytes))?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let Some(rel) = entry.enclosed_name() else { continue };
            let mut comps = rel.components();
            let first = comps.next();
            let stripped = match first {
                Some(std::path::Component::Normal(name))
                    if name == "marketplace-dist" || name == "marketplace" =>
                {
                    comps.as_path()
                }
                _ => rel.as_path(),
            };
            if stripped.as_os_str().is_empty() {
                continue;
            }
            let out_path = dest.join(stripped);
            if entry.is_dir() {
                std::fs::create_dir_all(&out_path)?;
            } else {
                if let Some(p) = out_path.parent() {
                    std::fs::create_dir_all(p)?;
                }
                let mut f = std::fs::File::create(&out_path)?;
                std::io::copy(&mut entry, &mut f)?;
            }
        }
        if !cfg.custom_apps.iter().any(|a| a == "marketplace") {
            cfg.custom_apps.push("marketplace".to_string());
        }
        cfg.save(paths)?;
        return Ok("Installed & enabled Spicetify Marketplace".to_string());
    }

    if item.download_url.starts_with("github-theme:") {
        let parts: Vec<&str> = item.download_url.split(':').collect();
        let repo = parts.get(1).copied().unwrap_or("");
        let subpath = parts.get(2).copied().unwrap_or("");
        let theme_dir = paths.themes_dir.join(&item.id);
        std::fs::create_dir_all(&theme_dir)?;

        let base_prefix = if !subpath.is_empty() {
            format!("{subpath}/")
        } else {
            String::new()
        };

        let mut got_any = false;
        for file in ["color.ini", "user.css", "theme.js"] {
            for branch in ["main", "master", "dist"] {
                let raw_url = format!("https://raw.githubusercontent.com/{repo}/{branch}/{base_prefix}{file}");
                if let Ok(resp) = ureq::get(&raw_url).set("User-Agent", "Aquatify-Studio/1.0").call() {
                    if let Ok(txt) = resp.into_string() {
                        std::fs::write(theme_dir.join(file), txt)?;
                        got_any = true;
                        break;
                    }
                }
            }
        }
        // Fallback: check manifest.json for compiled usercss / schemes / include URLs
        if !theme_dir.join("user.css").exists() {
            for branch in ["main", "master"] {
                let man_url = format!("https://raw.githubusercontent.com/{repo}/{branch}/{base_prefix}manifest.json");
                if let Ok(resp) = ureq::get(&man_url).set("User-Agent", "Aquatify-Studio/1.0").call() {
                    if let Ok(raw) = resp.into_string() {
                        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                            let entry = if json.is_array() { json.as_array().and_then(|a| a.first()).cloned() } else { Some(json) };
                            if let Some(obj) = entry {
                                let resolve_url = |u: &str| -> String {
                                    if u.starts_with("http") { u.to_string() }
                                    else { format!("https://raw.githubusercontent.com/{repo}/{branch}/{base_prefix}{}", u.trim_start_matches("./")) }
                                };
                                for (key, dest_name) in [("usercss", "user.css"), ("schemes", "color.ini")] {
                                    if let Some(u) = obj.get(key).and_then(|v| v.as_str()) {
                                        if let Ok(r) = ureq::get(&resolve_url(u)).set("User-Agent", "Aquatify-Studio/1.0").call() {
                                            if let Ok(txt) = r.into_string() {
                                                let _ = std::fs::write(theme_dir.join(dest_name), txt);
                                                got_any = true;
                                            }
                                        }
                                    }
                                }
                                if let Some(inc) = obj.get("include").and_then(|v| v.as_array()).and_then(|a| a.first()).and_then(|v| v.as_str()) {
                                    if let Ok(r) = ureq::get(&resolve_url(inc)).set("User-Agent", "Aquatify-Studio/1.0").call() {
                                        if let Ok(txt) = r.into_string() {
                                            let _ = std::fs::write(theme_dir.join("theme.js"), txt);
                                            got_any = true;
                                        }
                                    }
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }
        if !got_any {
            bail!("Could not download theme files from {}", item.repo_url);
        }
        cfg.current_theme = item.id.clone();
        if let Ok(ini) = std::fs::read_to_string(theme_dir.join("color.ini")) {
            for line in ini.lines() {
                let t = line.trim();
                if t.starts_with('[') && t.ends_with(']') {
                    cfg.color_scheme = t[1..t.len() - 1].trim().to_string();
                    break;
                }
            }
        }
        cfg.save(paths)?;
        return Ok(format!("Installed & selected theme {}", item.name));
    }

    if item.download_url.starts_with("https://") && item.kind == "extension" {
        let resp = ureq::get(&item.download_url)
            .set("User-Agent", "Aquatify-Studio/1.0")
            .call()
            .context("Failed to download extension")?;
        let js = resp.into_string()?;
        let filename = item
            .download_url
            .rsplit('/')
            .next()
            .unwrap_or("extension.js")
            .to_string();
        std::fs::write(paths.extensions_dir.join(&filename), js)?;
        if !cfg.extensions.iter().any(|e| e == &filename) {
            cfg.extensions.push(filename);
        }
        cfg.save(paths)?;
        return Ok(format!("Installed & enabled {}", item.name));
    }

    if item.download_url.starts_with("github-repo:") {
        let parts: Vec<&str> = item.download_url.split(':').collect();
        let repo = parts.get(1).copied().unwrap_or("");
        let branch = parts.get(2).copied().unwrap_or("main");
        // Try manifest.json or direct <name>.js
        let manifest_url = format!("https://raw.githubusercontent.com/{repo}/{branch}/manifest.json");
        if let Ok(resp) = ureq::get(&manifest_url).set("User-Agent", "Aquatify-Studio/1.0").call() {
            if let Ok(raw) = resp.into_string() {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(arr) = json.as_array().and_then(|a| a.first()) {
                    if let Some(main_file) = arr.get("main").and_then(|v| v.as_str()) {
                        let raw_url = format!("https://raw.githubusercontent.com/{repo}/{branch}/{main_file}");
                        if let Ok(r2) = ureq::get(&raw_url).set("User-Agent", "Aquatify-Studio/1.0").call() {
                            if let Ok(content) = r2.into_string() {
                                let fname = main_file.rsplit('/').next().unwrap_or("mod.js").to_string();
                                std::fs::write(paths.extensions_dir.join(&fname), content)?;
                                if !cfg.extensions.iter().any(|e| e == &fname) {
                                    cfg.extensions.push(fname);
                                }
                                cfg.save(paths)?;
                                return Ok(format!("Installed & enabled {}", item.name));
                            }
                        }
                    }
                }
                }
            }
        }
        bail!("Repo {} uses a custom build layout; open {} to download release.", item.name, item.repo_url);
    }

    bail!("Unsupported item type")
}

fn is_snippet_enabled(paths: &AquatifyPaths, id: &str) -> bool {
    let file = paths.config_dir.join("snippets.css");
    let Ok(content) = std::fs::read_to_string(file) else {
        return false;
    };
    content.contains(&format!("/* aquatify-snippet:{id} */"))
}

fn toggle_snippet(paths: &AquatifyPaths, id: &str, css: &str) -> Result<()> {
    let file = paths.config_dir.join("snippets.css");
    let mut content = std::fs::read_to_string(&file).unwrap_or_default();
    let start_tag = format!("/* aquatify-snippet:{id} */");
    let end_tag = format!("/* /aquatify-snippet:{id} */");

    if let (Some(s), Some(e)) = (content.find(&start_tag), content.find(&end_tag)) {
        let remove_end = e + end_tag.len();
        content.replace_range(s..remove_end, "");
    } else {
        content.push_str(&format!("\n{start_tag}\n{css}\n{end_tag}\n"));
    }
    std::fs::write(file, content.trim().to_string())?;
    Ok(())
}
