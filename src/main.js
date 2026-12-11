import { intensityPill, intensitySlider, masterBtn, masterVolPill, masterVolSlider, quitBtn, resetEqBtn, toggleDialogue, toggleEq, toggleLeveler, toggleLoudness, togglePreamp } from "./js/dom.js";
import { buildSliders, buildSpeakersUI, initEq } from "./js/eq.js";
import { tr } from "./i18n.js";
import { initMedia, onMediaTabToggle, renderV131UI } from "./js/media.js";
import { buildPeqGrid, initPeq } from "./js/peq.js";
import { initProfiles } from "./js/profiles.js";
import { renderAll, renderMeta } from "./js/render.js";
import { appState, formatDb, invoke } from "./js/state.js";
import { initTest360, renderTestUI } from "./js/test360.js";
import { buildThemePresets, initThemes } from "./js/themes.js";
import { initUpdates, renderUpdatesUI } from "./js/updates.js";
import { initVisualizer } from "./js/visualizer.js";

// Pestañas
document.querySelectorAll("#tabs-nav .tab-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    const tab = btn.dataset.tab;
    document.querySelectorAll("#tabs-nav .tab-btn").forEach((b) => b.classList.toggle("active", b === btn));
    document.querySelectorAll(".tab-view").forEach((v) => v.classList.toggle("active", v.id === `tab-${tab}`));
    onMediaTabToggle(tab === "media");
  });
});

// Controles generales
masterBtn.addEventListener("click", async () => {
  appState.config = await invoke("set_master", { enabled: !appState.config.active.master_enabled });
  renderMeta();
});

quitBtn.addEventListener("click", async () => {
  await invoke("quit_app");
});

document.querySelectorAll(".profile-card").forEach((btn) => {
  btn.addEventListener("click", async () => {
    appState.activeSavedName = null;
    appState.config = await invoke("set_profile", { profile: btn.dataset.profile });
    renderAll();
  });
});

document.querySelectorAll("#spatial-segmented button, #test-spatial-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    appState.activeSavedName = null;
    appState.config = await invoke("set_spatial", { mode: btn.dataset.spatial });
    renderMeta();
  });
});

document.querySelectorAll("#headphone-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    appState.config = await invoke("set_headphone", { kind: btn.dataset.hp });
    renderMeta();
  });
});

intensitySlider.addEventListener("input", async () => {
  const pct = parseInt(intensitySlider.value, 10);
  intensityPill.textContent = `${tr("Intensidad", (appState.config && appState.config.language) || "en")}: ${pct}%`;
  appState.activeSavedName = null;
  appState.config = await invoke("set_intensity", { value: pct / 100 });
  renderMeta();
});

masterVolSlider.addEventListener("input", async () => {
  const db = parseFloat(masterVolSlider.value);
  masterVolPill.textContent = `${formatDb(db)} dB`;
  appState.config = await invoke("set_master_volume", { value: db });
});

toggleLoudness.addEventListener("change", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("set_loudness", { enabled: toggleLoudness.checked });
  renderMeta();
});

toggleDialogue.addEventListener("change", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("set_dialogue", { enabled: toggleDialogue.checked });
  renderMeta();
});

toggleLeveler.addEventListener("change", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("set_leveler", { enabled: toggleLeveler.checked });
  renderMeta();
});

toggleEq.addEventListener("change", async () => {
  appState.config = await invoke("set_eq_enabled", { enabled: toggleEq.checked });
  renderMeta();
});

togglePreamp.addEventListener("change", async () => {
  appState.config = await invoke("set_auto_preamp", { enabled: togglePreamp.checked });
  renderMeta();
});

resetEqBtn.addEventListener("click", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("reset_eq");
  renderAll();
});

// Sincronizacion en vivo si cambias algo desde la mini-ventana de Waybar
if (window.__TAURI__ && window.__TAURI__.event) {
  window.__TAURI__.event.listen("config-updated", (ev) => {
    if (ev && ev.payload) {
      appState.config = ev.payload;
      renderAll();
      renderTestUI();
      renderV131UI();
      renderUpdatesUI();
    }
  });
}

buildSliders();
buildPeqGrid();
buildSpeakersUI();
buildThemePresets();

initProfiles();
initPeq();
initEq();
initTest360();
initThemes();
initVisualizer();
initMedia();
initUpdates();

invoke("get_config").then((initial) => {
  appState.config = initial;
  renderAll();
  renderTestUI();
  renderV131UI();
  renderUpdatesUI();
});

const aboutKofiBtn = document.getElementById("about-kofi-btn");
if (aboutKofiBtn) {
  aboutKofiBtn.addEventListener("click", () => {
    invoke("open_project_link", { target: "kofi" }).catch(() => {});
  });
}
const aboutRepoBtn = document.getElementById("about-repo-btn");
if (aboutRepoBtn) {
  aboutRepoBtn.addEventListener("click", () => {
    invoke("open_project_link", { target: "repo" }).catch(() => {});
  });
}
