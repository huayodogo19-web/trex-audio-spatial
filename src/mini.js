import { applyTheme } from "./theme.js";
import { applyLanguage, tr } from "./i18n.js";

const { invoke } = window.__TAURI__.core;

const powerBtn = document.getElementById("mini-power-btn");
const powerText = document.getElementById("mini-power-text");
const closeBtn = document.getElementById("mini-close-btn");
const openMainBtn = document.getElementById("mini-open-main");
const quitBtn = document.getElementById("mini-quit");
const savedList = document.getElementById("mini-saved-list");

let config = null;
let activeSaved = null;

function render() {
  if (!config) return;
  applyTheme(config.theme);
  const lang = config.language || "es";
  applyLanguage(lang);
  const s = config.active;

  powerBtn.classList.toggle("active", s.master_enabled);
  powerText.textContent = s.master_enabled ? tr("● ENCENDIDO", lang) : tr("○ APAGADO", lang);

  document.querySelectorAll("#mini-spatial button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.spatial === s.spatial);
  });

  document.querySelectorAll("#mini-builtin button").forEach((btn) => {
    btn.classList.toggle("active", !activeSaved && btn.dataset.profile === s.profile);
  });

  savedList.innerHTML = "";
  const list = config.saved_profiles || [];
  if (list.length === 0) {
    const empty = document.createElement("span");
    empty.className = "saved-empty";
    empty.textContent = tr("Sin presets propios guardados.", lang);
    savedList.appendChild(empty);
  } else {
    list.forEach((p) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "mini-preset-btn";
      if (activeSaved && activeSaved.toLowerCase() === p.name.toLowerCase()) {
        btn.classList.add("active");
      }
      btn.textContent = p.name;
      btn.addEventListener("click", async () => {
        activeSaved = p.name;
        config = await invoke("load_profile", { name: p.name });
        render();
      });
      savedList.appendChild(btn);
    });
  }
}

powerBtn.addEventListener("click", async () => {
  config = await invoke("set_master", { enabled: !config.active.master_enabled });
  render();
});

document.querySelectorAll("#mini-spatial button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    activeSaved = null;
    config = await invoke("set_spatial", { mode: btn.dataset.spatial });
    render();
  });
});

document.querySelectorAll("#mini-builtin button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    activeSaved = null;
    config = await invoke("set_profile", { profile: btn.dataset.profile });
    render();
  });
});

closeBtn.addEventListener("click", () => invoke("hide_mini_window"));
openMainBtn.addEventListener("click", () => invoke("open_main_window"));
quitBtn.addEventListener("click", () => invoke("quit_app"));

window.addEventListener("keydown", (e) => {
  if (e.key === "Escape") invoke("hide_mini_window");
});

if (window.__TAURI__ && window.__TAURI__.event) {
  window.__TAURI__.event.listen("config-updated", (ev) => {
    if (ev && ev.payload) {
      config = ev.payload;
      render();
    }
  });
}

invoke("get_config").then((initial) => {
  config = initial;
  render();
});
