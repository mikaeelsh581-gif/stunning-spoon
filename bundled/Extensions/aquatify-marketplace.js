(function AquatifyInSpotifyMarketplace() {
  const BRIDGE = "http://127.0.0.1:47921";
  let catalog = [];
  let activeKind = "all";
  let searchQuery = "";

  const CSS = `
    #aquatify-mkt-btn {
      display: inline-flex;
      align-items: center;
      gap: 7px;
      height: 32px;
      padding: 0 13px;
      border-radius: 999px;
      border: 1px solid rgba(92, 225, 230, 0.35);
      background: rgba(19, 25, 36, 0.85);
      color: #5CE1E6;
      font-size: 12.5px;
      font-weight: 600;
      cursor: pointer;
      margin-right: 8px;
      transition: all 180ms cubic-bezier(0.22, 1, 0.36, 1);
      z-index: 50;
    }
    #aquatify-mkt-btn:hover {
      background: #5CE1E6;
      color: #061014;
      box-shadow: 0 0 16px rgba(92, 225, 230, 0.35);
    }
    #aquatify-mkt-btn svg { width: 15px; height: 15px; }

    #aquatify-mkt-overlay {
      position: fixed;
      inset: 0;
      z-index: 99999;
      background: rgba(5, 7, 11, 0.78);
      backdrop-filter: blur(14px);
      display: none;
      align-items: center;
      justify-content: center;
      padding: 28px;
      font-family: "Segoe UI Variable", "Inter", system-ui, sans-serif;
    }
    #aquatify-mkt-overlay.open { display: flex; }

    .aq-modal {
      width: min(1060px, 95vw);
      height: min(740px, 88vh);
      background: #090C12;
      border: 1px solid rgba(92, 225, 230, 0.28);
      border-radius: 18px;
      display: flex;
      flex-direction: column;
      overflow: hidden;
      color: #F1F5F9;
      box-shadow: 0 24px 80px rgba(0, 0, 0, 0.7);
    }
    .aq-header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 18px 24px;
      background: rgba(19, 25, 36, 0.85);
      border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    }
    .aq-title { font-size: 18px; font-weight: 700; display: flex; align-items: center; gap: 10px; }
    .aq-title span { color: #5CE1E6; }
    .aq-toolbar {
      display: flex;
      flex-wrap: wrap;
      justify-content: space-between;
      align-items: center;
      gap: 10px;
      padding: 14px 24px;
      border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    }
    .aq-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
    .aq-tab {
      padding: 7px 14px;
      border-radius: 999px;
      border: 1px solid rgba(255, 255, 255, 0.08);
      background: rgba(19, 25, 36, 0.7);
      color: #94A3B8;
      font-size: 12.5px;
      font-weight: 600;
      cursor: pointer;
    }
    .aq-tab.active { background: #5CE1E6; color: #061014; border-color: #5CE1E6; }
    .aq-controls { display: flex; gap: 8px; align-items: center; }
    .aq-search {
      padding: 8px 12px;
      border-radius: 10px;
      border: 1px solid rgba(255, 255, 255, 0.1);
      background: #131924;
      color: #F1F5F9;
      font-size: 13px;
      width: 220px;
      outline: none;
    }
    .aq-btn {
      padding: 8px 14px;
      border-radius: 10px;
      border: 1px solid rgba(92, 225, 230, 0.35);
      background: rgba(92, 225, 230, 0.14);
      color: #5CE1E6;
      font-size: 12.5px;
      font-weight: 600;
      cursor: pointer;
    }
    .aq-btn-primary {
      background: #5CE1E6;
      color: #061014;
      border-color: #5CE1E6;
    }
    .aq-grid {
      flex: 1;
      overflow-y: auto;
      padding: 20px 24px;
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
      gap: 14px;
      align-content: start;
    }
    .aq-card {
      background: rgba(19, 25, 36, 0.78);
      border: 1px solid rgba(255, 255, 255, 0.08);
      border-radius: 14px;
      padding: 16px;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
      gap: 12px;
    }
    .aq-card.installed { border-color: rgba(92, 225, 230, 0.4); }
    .aq-kind {
      font-size: 10.5px;
      text-transform: uppercase;
      letter-spacing: 0.06em;
      padding: 3px 8px;
      border-radius: 6px;
      background: rgba(92, 225, 230, 0.14);
      color: #5CE1E6;
      display: inline-block;
    }
    .aq-card-title { font-size: 14.5px; font-weight: 700; margin-top: 8px; }
    .aq-card-sub { font-size: 12px; color: #94A3B8; margin-top: 2px; }
    .aq-card-desc { font-size: 12.5px; color: #CBD5E1; margin-top: 8px; line-height: 1.45; }
  `;

  function injectStyles() {
    if (document.getElementById("aquatify-mkt-style")) return;
    const style = document.createElement("style");
    style.id = "aquatify-mkt-style";
    style.textContent = CSS;
    document.head.appendChild(style);
  }

  function ensureModal() {
    if (document.getElementById("aquatify-mkt-overlay")) return;
    const overlay = document.createElement("div");
    overlay.id = "aquatify-mkt-overlay";
    overlay.innerHTML = `
      <div class="aq-modal" role="dialog" aria-label="Aquatify Marketplace">
        <div class="aq-header">
          <div class="aq-title"><span>Aquatify</span> Marketplace</div>
          <div style="display:flex; gap:8px;">
            <button class="aq-btn aq-btn-primary" id="aq-apply-restart" type="button">Apply &amp; Restart Spotify</button>
            <button class="aq-btn" id="aq-close-modal" type="button">Close</button>
          </div>
        </div>
        <div class="aq-toolbar">
          <div class="aq-tabs">
            <button class="aq-tab active" data-kind="all" type="button">All</button>
            <button class="aq-tab" data-kind="extension" type="button">Extensions</button>
            <button class="aq-tab" data-kind="theme" type="button">Themes</button>
            <button class="aq-tab" data-kind="snippet" type="button">Snippets</button>
            <button class="aq-tab" data-kind="custom_app" type="button">Apps</button>
          </div>
          <div class="aq-controls">
            <input class="aq-search" id="aq-search-input" type="search" placeholder="Search mods &amp; plugins..." />
            <button class="aq-btn" id="aq-sync-gh" type="button">Sync GitHub</button>
          </div>
        </div>
        <div class="aq-grid" id="aq-mkt-grid"></div>
      </div>
    `;
    document.body.appendChild(overlay);

    overlay.querySelector("#aq-close-modal").addEventListener("click", () => {
      overlay.classList.remove("open");
    });
    overlay.addEventListener("click", (e) => {
      if (e.target === overlay) overlay.classList.remove("open");
    });
    overlay.querySelectorAll(".aq-tab").forEach((t) => {
      t.addEventListener("click", () => {
        overlay.querySelectorAll(".aq-tab").forEach((x) => x.classList.remove("active"));
        t.classList.add("active");
        activeKind = t.dataset.kind;
        renderGrid();
      });
    });
    overlay.querySelector("#aq-search-input").addEventListener("input", (e) => {
      searchQuery = e.target.value;
      renderGrid();
    });
    overlay.querySelector("#aq-sync-gh").addEventListener("click", async () => {
      const btn = overlay.querySelector("#aq-sync-gh");
      btn.textContent = "Syncing...";
      try {
        const res = await fetch(`${BRIDGE}/sync`);
        catalog = await res.json();
        renderGrid();
      } catch (e) {
        console.error("[Aquatify Marketplace] Sync error:", e);
      }
      btn.textContent = "Sync GitHub";
    });
    overlay.querySelector("#aq-apply-restart").addEventListener("click", async () => {
      await fetch(`${BRIDGE}/apply`, { method: "POST" });
    });
  }

  function renderGrid() {
    const grid = document.getElementById("aq-mkt-grid");
    if (!grid) return;
    const q = searchQuery.trim().toLowerCase();
    const list = catalog.filter((item) => {
      if (activeKind !== "all" && item.kind !== activeKind) return false;
      if (q) {
        const hay = `${item.name} ${item.author} ${item.description}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    grid.innerHTML = "";
    for (const item of list) {
      const card = document.createElement("div");
      card.className = `aq-card${item.enabled || item.installed ? " installed" : ""}`;
      card.innerHTML = `
        <div>
          <div style="display:flex; justify-content:space-between; align-items:center;">
            <span class="aq-kind">${item.kind.replace("_", " ")}</span>
            <span style="font-size:12px; color:#94A3B8;">★ ${item.stars || 0}</span>
          </div>
          <div class="aq-card-title">${item.name}</div>
          <div class="aq-card-sub">by ${item.author}</div>
          <div class="aq-card-desc">${item.description}</div>
        </div>
        <button class="aq-btn ${item.enabled ? "" : "aq-btn-primary"}" type="button">
          ${item.enabled ? "Enabled" : item.installed ? "Enable" : "Install"}
        </button>
      `;
      card.querySelector("button").addEventListener("click", async (e) => {
        const btn = e.currentTarget;
        btn.textContent = "Installing...";
        try {
          await fetch(`${BRIDGE}/install`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify(item),
          });
          await loadCatalog();
        } catch (err) {
          btn.textContent = "Retry";
        }
      });
      grid.appendChild(card);
    }
  }

  async function loadCatalog() {
    try {
      const res = await fetch(`${BRIDGE}/catalog`);
      catalog = await res.json();
      renderGrid();
    } catch (err) {
      const grid = document.getElementById("aq-mkt-grid");
      if (grid) {
        grid.innerHTML = `<div style="color:#94A3B8; padding:12px;">Keep Aquatify Studio running in the system tray to install mods directly from Spotify.</div>`;
      }
    }
  }

  function mountButton() {
    injectStyles();
    ensureModal();
    if (document.getElementById("aquatify-mkt-btn")) return;

    const anchor =
      document.querySelector(".main-topBar-topbarContentRight") ||
      document.querySelector('[data-testid="topbar-content-wrapper"]') ||
      document.querySelector("header");
    if (!anchor) return;

    const btn = document.createElement("button");
    btn.id = "aquatify-mkt-btn";
    btn.type = "button";
    btn.title = "Open Aquatify Marketplace";
    btn.innerHTML = `
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z"/><path d="M3 6h18"/><path d="M16 10a4 4 0 0 1-8 0"/>
      </svg>
      <span>Marketplace</span>
    `;
    btn.addEventListener("click", () => {
      document.getElementById("aquatify-mkt-overlay").classList.add("open");
      loadCatalog();
    });
    anchor.prepend(btn);
  }

  const obs = new MutationObserver(() => mountButton());
  obs.observe(document.documentElement, { childList: true, subtree: true });
  setInterval(mountButton, 2000);
  mountButton();
})();
