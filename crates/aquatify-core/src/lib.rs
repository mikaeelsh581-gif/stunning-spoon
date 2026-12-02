pub mod config;
pub mod marketplace;
pub mod patcher;
pub mod paths;
pub mod watcher;

pub use config::{AquatifyConfig, CustomAppInfo, ExtensionInfo, ThemeInfo};
pub use marketplace::{
    fetch_live_github_marketplace, get_marketplace_catalog, install_marketplace_item,
    MarketplaceItem,
};
pub use patcher::{PatchStatus, SpotifyState};
pub use paths::{seed_bundled_assets, AquatifyPaths};
pub use watcher::{
    is_spotify_running, is_windows_autostart_enabled, kill_spotify, launch_spotify, restart_spotify,
    set_windows_autostart,
};
