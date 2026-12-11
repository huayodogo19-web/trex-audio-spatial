import { appState, invoke } from "./state.js";

const toggleUpdateCheckEl = document.getElementById("toggle-update-check");
const updateCheckPillEl = document.getElementById("update-check-pill");
const checkUpdatesBtn = document.getElementById("check-updates-btn");
const openUpdateBtn = document.getElementById("open-update-btn");
const skipUpdateBtn = document.getElementById("skip-update-btn");
const updateStatusText = document.getElementById("update-status-text");
const updateBadgeBtn = document.getElementById("update-badge-btn");

let lastResult = null;
let startupChecked = false;

function isEn() {
  return Boolean(appState.config && appState.config.language === "en");
}

function t(es, en) {
  return isEn() ? en : es;
}

function renderResult() {
  if (!lastResult) {
    if (updateBadgeBtn) updateBadgeBtn.hidden = true;
    if (openUpdateBtn) openUpdateBtn.hidden = true;
    if (skipUpdateBtn) skipUpdateBtn.hidden = true;
    return;
  }

  const skippedNow =
    appState.config &&
    appState.config.skipped_update_version &&
    appState.config.skipped_update_version === lastResult.latest_version;
  const showAvailable = Boolean(lastResult.update_available && !skippedNow);

  if (updateBadgeBtn) {
    updateBadgeBtn.hidden = !showAvailable;
    if (showAvailable) {
      updateBadgeBtn.textContent = `v${lastResult.latest_version}`;
      updateBadgeBtn.title = t(
        `Nueva versión v${lastResult.latest_version} disponible`,
        `New version v${lastResult.latest_version} available`
      );
    }
  }

  if (openUpdateBtn) {
    openUpdateBtn.hidden = !showAvailable;
    openUpdateBtn.textContent = t("Ver en GitHub", "View on GitHub");
  }
  if (skipUpdateBtn) {
    skipUpdateBtn.hidden = !showAvailable;
    skipUpdateBtn.textContent = t("Omitir versión", "Skip version");
  }

  if (updateStatusText) {
    if (showAvailable) {
      updateStatusText.textContent = t(
        `Disponible: v${lastResult.latest_version} (actual: v${lastResult.current_version})`,
        `Available: v${lastResult.latest_version} (current: v${lastResult.current_version})`
      );
    } else if (lastResult.skipped || skippedNow) {
      updateStatusText.textContent = t(
        `Versión v${lastResult.latest_version} omitida`,
        `Version v${lastResult.latest_version} skipped`
      );
    } else {
      updateStatusText.textContent = t(
        `Al día (v${lastResult.current_version})`,
        `Up to date (v${lastResult.current_version})`
      );
    }
  }
}

export function renderUpdatesUI() {
  const enabled = Boolean(appState.config && appState.config.update_check_enabled);
  if (toggleUpdateCheckEl) toggleUpdateCheckEl.checked = enabled;
  if (updateCheckPillEl) {
    updateCheckPillEl.textContent = enabled ? t("ACTIVADO", "ENABLED") : t("DESACTIVADO", "DISABLED");
  }
  if (checkUpdatesBtn) {
    checkUpdatesBtn.textContent = t("Buscar ahora", "Check now");
  }
  renderResult();

  if (!startupChecked && appState.config) {
    startupChecked = true;
    if (enabled) {
      runCheck(false);
    }
  }
}

async function runCheck(manual) {
  if (manual && updateStatusText) {
    updateStatusText.textContent = t("Comprobando...", "Checking...");
  }
  if (checkUpdatesBtn) checkUpdatesBtn.disabled = true;
  try {
    lastResult = await invoke("check_for_updates", { manual });
    renderResult();
  } catch (_err) {
    if (manual && updateStatusText) {
      updateStatusText.textContent = t(
        "No se pudo comprobar en este momento",
        "Could not check right now"
      );
    }
  } finally {
    if (checkUpdatesBtn) checkUpdatesBtn.disabled = false;
  }
}

export function initUpdates() {
  if (toggleUpdateCheckEl) {
    toggleUpdateCheckEl.addEventListener("change", async () => {
      appState.config = await invoke("set_update_check_enabled", {
        enabled: toggleUpdateCheckEl.checked,
      });
      renderUpdatesUI();
    });
  }

  if (checkUpdatesBtn) {
    checkUpdatesBtn.addEventListener("click", () => {
      runCheck(true);
    });
  }

  if (openUpdateBtn) {
    openUpdateBtn.addEventListener("click", () => {
      if (lastResult && lastResult.release_url) {
        invoke("open_update_url", { url: lastResult.release_url }).catch(() => {});
      }
    });
  }

  if (skipUpdateBtn) {
    skipUpdateBtn.addEventListener("click", async () => {
      if (!lastResult || !lastResult.latest_version) return;
      appState.config = await invoke("skip_update_version", {
        version: lastResult.latest_version,
      });
      renderUpdatesUI();
    });
  }

  if (updateBadgeBtn) {
    updateBadgeBtn.addEventListener("click", () => {
      const themesTab = document.querySelector("#tabs-nav .tab-btn[data-tab="themes"]");
      if (themesTab) themesTab.click();
    });
  }
}
