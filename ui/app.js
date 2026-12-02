const tauriInvoke = window.__TAURI__?.core?.invoke;
const tauriListen = window.__TAURI__?.event?.listen;

const state = { dashboard: null, mktItems: [], mktKind: 'all', mktQuery: '', mktSort: 'stars' };

function logLine(msg) {
  const box = document.getElementById("console-log");
  const ts = new Date().toLocaleTimeString();
  box.textContent += `\n[${ts}] ${msg}`;
  box.scrollTop = box.scrollHeight;
}

function showToast(msg) {
  const toast = document.getElementById("toast");
  toast.textContent = msg;
  toast.classList.add("show");
  setTimeout(() => toast.classList.remove("show"), 2800);
}

async function invokeOrMock(cmd, args = {}) {
  if (tauriInvoke) {
    return await tauriInvoke(cmd, args);
  }
  return `Preview mode executed: ${cmd}`;
}

function renderDashboard(data) {
  if (!data || !data.status) return;
  state.dashboard = data;
  const { status, config, themes, extensions, custom_apps, marketplace, spotify_running } = data;

  document.getElementById("kpi-state").textContent = status.state;
  document.getElementById("kpi-path").textContent = status.spotify_path || "Spotify path not detected";
  const pathInput = document.getElementById("input-spotify-path");
  if (pathInput && document.activeElement !== pathInput && status.spotify_path) {
    pathInput.value = status.spotify_path;
  }

  document.getElementById("kpi-theme").textContent = status.active_theme;
  document.getElementById("kpi-scheme").textContent = `Scheme: ${status.active_scheme || "Default"}`;
  document.getElementById("kpi-ext-count").textContent = String(status.enabled_extensions_count);
  document.getElementById("kpi-apps-meta").textContent = `${status.enabled_custom_apps_count || 0} custom apps`;
  document.getElementById("kpi-watcher").textContent = config.auto_open_on_spotify ? "Auto-Open On" : "Tray Only";

  const dot = document.getElementById("spotify-dot");
  const liveText = document.getElementById("spotify-live-text");
  dot.classList.toggle("online", spotify_running);
  liveText.textContent = spotify_running ? "Spotify Running" : "Spotify Idle";

  document.getElementById("chk-auto-open").checked = config.auto_open_on_spotify;
  document.getElementById("chk-auto-reapply").checked = config.auto_reapply_on_update;
  document.getElementById("chk-autostart").checked = config.start_with_windows;
  document.getElementById("chk-exp-features").checked = config.experimental_features;
  document.getElementById("chk-home-config").checked = config.home_config;
  document.getElementById("chk-sidebar-config").checked = config.sidebar_config;
  document.getElementById("chk-inject-css").checked = config.inject_css;
  document.getElementById("chk-inject-js").checked = config.inject_theme_js;
  document.getElementById("chk-sentry").checked = config.disable_sentry;

  // Render Marketplace
  if (state.mktItems.length === 0 && Array.isArray(marketplace)) {
    state.mktItems = marketplace;
  }
  renderMarketplaceGrid();

  // Render Themes
  const themeGrid = document.getElementById("theme-grid");
  document.getElementById("theme-count-badge").textContent = `${themes.length} themes`;
  themeGrid.innerHTML = "";
  for (const theme of themes) {
    const isActive = theme.name === config.current_theme;
    const card = document.createElement("div");
    card.className = `theme-card${isActive ? " active" : ""}`;
    const swatches = Object.values(theme.preview_colors || {})
      .slice(0, 5)
      .map((hex) => `<span class="swatch" style="background:#${hex.replace("#", "")}"></span>`)
      .join("");
    card.innerHTML = `
      <div>
        <div class="action-title">${theme.name}</div>
        <div class="action-desc">${(theme.schemes || []).join(", ") || "Default scheme"}</div>
      </div>
      <div class="swatch-row">${swatches}</div>
      <button class="btn ${isActive ? "btn-secondary" : "btn-primary"}" type="button">
        ${isActive ? "Active Theme" : "Apply Theme"}
      </button>
    `;
    card.querySelector("button").addEventListener("click", async () => {
      const scheme = theme.schemes?.[0] || "";
      const res = await invokeOrMock("cmd_apply", { theme: theme.name, scheme, restart: true });
      logLine(String(res));
      showToast(`Applied ${theme.name}`);
      await refresh();
    });
    themeGrid.appendChild(card);
  }

  // Render Custom Apps
  const appsList = document.getElementById("custom-apps-list");
  document.getElementById("app-count-badge").textContent = `${(custom_apps || []).length} apps`;
  appsList.innerHTML = "";
  for (const app of custom_apps || []) {
    const row = document.createElement("label");
    row.className = "ext-row";
    row.innerHTML = `
      <div>
        <div class="toggle-title">${app.name}</div>
        <div class="toggle-desc">${app.has_manifest ? "manifest.json detected" : "Custom app folder"}</div>
      </div>
      <input type="checkbox" ${app.enabled ? "checked" : ""} />
    `;
    row.querySelector("input").addEventListener("change", async (e) => {
      await invokeOrMock("cmd_toggle_custom_app", { name: app.name, enabled: e.target.checked });
      logLine(`${e.target.checked ? "Enabled" : "Disabled"} custom app: ${app.name}`);
      showToast(`${app.name} ${e.target.checked ? "enabled" : "disabled"}`);
    });
    appsList.appendChild(row);
  }

  // Render Extensions
  const extList = document.getElementById("ext-list");
  document.getElementById("ext-count-badge").textContent = `${extensions.length} available`;
  extList.innerHTML = "";
  for (const ext of extensions) {
    const row = document.createElement("label");
    row.className = "ext-row";
    row.innerHTML = `
      <div>
        <div class="toggle-title">${ext.filename}</div>
        <div class="toggle-desc">${(ext.size_bytes / 1024).toFixed(1)} KB</div>
      </div>
      <input type="checkbox" ${ext.enabled ? "checked" : ""} />
    `;
    row.querySelector("input").addEventListener("change", async (e) => {
      await invokeOrMock("cmd_toggle_extension", { filename: ext.filename, enabled: e.target.checked });
      logLine(`${e.target.checked ? "Enabled" : "Disabled"} extension: ${ext.filename}`);
      showToast(`${ext.filename} ${e.target.checked ? "enabled" : "disabled"}`);
    });
    extList.appendChild(row);
  }
}

async function refresh() {
  try {
    const data = await invokeOrMock("get_dashboard");
    renderDashboard(data);
  } catch (err) {
    logLine(`Error: ${err}`);
  }
}

document.querySelectorAll(".nav-item").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById(`tab-${btn.dataset.tab}`).classList.add("active");
    document.getElementById("page-title").textContent = btn.querySelector("span").textContent;
  });
});

document.getElementById("btn-apply-now").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_apply", { theme: null, scheme: null, restart: true });
    logLine(String(res));
    showToast("Patches applied & Spotify restarted");
    await refresh();
  } catch (err) {
    logLine(`Apply failed: ${err}`);
  }
});

document.getElementById("btn-launch-spotify").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_launch_spotify");
    logLine(String(res));
    showToast("Launching Spotify...");
  } catch (err) {
    logLine(`Launch failed: ${err}`);
  }
});

document.getElementById("btn-backup").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_backup");
    logLine(`Backup complete: ${JSON.stringify(res)}`);
    showToast("Backup created");
    await refresh();
  } catch (err) {
    logLine(`Backup error: ${err}`);
  }
});

document.getElementById("btn-restore").addEventListener("click", async () => {
  try {
    const res = await invokeOrMock("cmd_restore", { restart: true });
    logLine(String(res));
    showToast("Restored vanilla Spotify");
    await refresh();
  } catch (err) {
    logLine(`Restore error: ${err}`);
  }
});

document.getElementById("btn-save-path").addEventListener("click", async () => {
  const val = document.getElementById("input-spotify-path").value.trim();
  if (!val) return;
  try {
    const res = await invokeOrMock("cmd_set_spotify_path", { path: val });
    logLine(String(res));
    showToast("Spotify path saved");
    await refresh();
  } catch (err) {
    logLine(`Path error: ${err}`);
    showToast(String(err));
  }
});

document.getElementById("btn-save-hooks").addEventListener("click", async () => {
  try {
    const sentry = document.getElementById("chk-sentry").checked;
    const injectCss = document.getElementById("chk-inject-css").checked;
    const res = await invokeOrMock("cmd_save_hook_settings", {
      autoOpenOnSpotify: document.getElementById("chk-auto-open").checked,
      autoReapplyOnUpdate: document.getElementById("chk-auto-reapply").checked,
      startWithWindows: document.getElementById("chk-autostart").checked,
      disableSentry: sentry,
      disableUiLogging: sentry,
      experimentalFeatures: document.getElementById("chk-exp-features").checked,
      homeConfig: document.getElementById("chk-home-config").checked,
      sidebarConfig: document.getElementById("chk-sidebar-config").checked,
      injectCss: injectCss,
      replaceColors: injectCss,
      injectThemeJs: document.getElementById("chk-inject-js").checked,
    });
    logLine(String(res));
    showToast("Settings saved");
  } catch (err) {
    logLine(`Save error: ${err}`);
  }
});

document.getElementById("btn-clear-log").addEventListener("click", () => {
  document.getElementById("console-log").textContent = "[aquatify] Console cleared.";
});

if (tauriListen) {
  tauriListen("spotify-launched", () => {
    logLine("Spotify.exe launch detected — Aquatify opened automatically.");
    refresh();
  });
}

refresh();
if (tauriInvoke) {
  setInterval(refresh, 4000);
}

function renderMarketplaceGrid() {
  const mktGrid = document.getElementById("marketplace-grid");
  const q = state.mktQuery.trim().toLowerCase();
  let list = (state.mktItems || []).filter((item) => {
    if (state.mktKind === "installed") {
      if (!item.installed && !item.enabled) return false;
    } else if (state.mktKind !== "all" && item.kind !== state.mktKind) {
      return false;
    }
    if (q) {
      const hay = `${item.name} ${item.author} ${item.description} ${(item.tags || []).join(" ")}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });

  if (state.mktSort === "name") {
    list.sort((a, b) => a.name.localeCompare(b.name));
  } else {
    list.sort((a, b) => (b.stars || 0) - (a.stars || 0));
  }

  document.getElementById("market-count-badge").textContent = `${list.length} mods`;
  mktGrid.innerHTML = "";
  for (const item of list) {
    const card = document.createElement("article");
    card.className = `mkt-card${item.enabled || item.installed ? " installed" : ""}`;
    const tagsHtml = (item.tags || []).slice(0, 3).map((t) => `<span class="mkt-tag">${t}</span>`).join("");
    const btnLabel = item.enabled ? "Enabled" : item.installed ? "Enable" : "Install";
    card.innerHTML = `
      <div>
        <div class="mkt-card-top">
          <span class="mkt-kind-pill">${item.kind.replace("_", " ")}</span>
          <span class="mkt-stars">
            <svg viewBox="0 0 24 24" fill="currentColor"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
            ${item.stars || 0}
          </span>
        </div>
        <div class="action-title" style="margin-top:10px;">${item.name}</div>
        <div class="action-desc">by ${item.author}</div>
        <div class="action-desc" style="margin-top:8px;">${item.description}</div>
      </div>
      <div style="display:flex; flex-direction:column; gap:10px;">
        <div class="mkt-tags">${tagsHtml}</div>
        <button class="btn ${item.enabled ? "btn-secondary" : "btn-primary"}" type="button">${btnLabel}</button>
      </div>
    `;
    card.querySelector("button").addEventListener("click", async () => {
      try {
        showToast(`Installing ${item.name}...`);
        const res = await invokeOrMock("cmd_install_marketplace_item", { item });
        logLine(String(res));
        showToast(String(res));
        state.mktItems = [];
        await refresh();
      } catch (err) {
        logLine(`Install failed: ${err}`);
        showToast(String(err));
      }
    });
    mktGrid.appendChild(card);
  }
}

document.querySelectorAll(".mkt-subtab").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".mkt-subtab").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
    state.mktKind = btn.dataset.mktKind;
    renderMarketplaceGrid();
  });
});

document.getElementById("mkt-search").addEventListener("input", (e) => {
  state.mktQuery = e.target.value;
  renderMarketplaceGrid();
});

document.getElementById("mkt-sort").addEventListener("change", (e) => {
  state.mktSort = e.target.value;
  renderMarketplaceGrid();
});

document.getElementById("btn-sync-mkt").addEventListener("click", async () => {
  try {
    showToast("Syncing live Spicetify Marketplace from GitHub...");
    const items = await invokeOrMock("cmd_sync_marketplace");
    if (Array.isArray(items)) {
      state.mktItems = items;
      renderMarketplaceGrid();
      logLine(`Synced ${items.length} mods from Spicetify GitHub Marketplace.`);
      showToast(`Synced ${items.length} mods`);
    }
  } catch (err) {
    logLine(`Sync error: ${err}`);
    showToast(String(err));
  }
});
