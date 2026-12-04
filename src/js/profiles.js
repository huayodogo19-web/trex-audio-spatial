import { proProfileNameInput, proSaveProfileBtn, proSavedProfilesList, profileNameInput, saveProfileBtn, savedProfilesList } from "./dom.js";
import { tr } from "../i18n.js";
import { renderAll, renderMeta } from "./render.js";
import { appState, invoke } from "./state.js";

export function populateSavedContainer(container) {
  container.innerHTML = "";
  const list = (appState.config && appState.config.saved_profiles) || [];
  if (list.length === 0) {
    const empty = document.createElement("span");
    empty.className = "saved-empty";
    empty.textContent = tr("Aún no guardas presets propios.", (appState.config && appState.config.language) || "en");
    container.appendChild(empty);
    return;
  }

  list.forEach((item) => {
    const chip = document.createElement("div");
    chip.className = "saved-chip";
    if (appState.activeSavedName && appState.activeSavedName.toLowerCase() === item.name.toLowerCase()) {
      chip.classList.add("active");
    }

    const loadBtn = document.createElement("button");
    loadBtn.type = "button";
    loadBtn.className = "saved-chip-load";
    loadBtn.textContent = item.name;
    loadBtn.addEventListener("click", async () => {
      appState.activeSavedName = item.name;
      profileNameInput.value = item.name;
      proProfileNameInput.value = item.name;
      appState.config = await invoke("load_profile", { name: item.name });
      renderAll();
    });

    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "saved-chip-del";
    delBtn.title = tr("Eliminar preset", (appState.config && appState.config.language) || "en");
    delBtn.textContent = "×";
    delBtn.addEventListener("click", async () => {
      if (appState.activeSavedName && appState.activeSavedName.toLowerCase() === item.name.toLowerCase()) {
        appState.activeSavedName = null;
      }
      appState.config = await invoke("delete_profile", { name: item.name });
      renderSavedProfiles();
    });

    chip.append(loadBtn, delBtn);
    container.appendChild(chip);
  });
}

export function renderSavedProfiles() {
  populateSavedContainer(savedProfilesList);
  populateSavedContainer(proSavedProfilesList);
}

export async function handleSavePresetFrom(inputEl) {
  const name = inputEl.value.trim();
  if (!name) return;
  appState.activeSavedName = name;
  profileNameInput.value = name;
  proProfileNameInput.value = name;
  appState.config = await invoke("save_profile", { name });
  renderMeta();
}

export function initProfiles() {
  saveProfileBtn.addEventListener("click", () => handleSavePresetFrom(profileNameInput));

  profileNameInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") handleSavePresetFrom(profileNameInput);
  });

  proSaveProfileBtn.addEventListener("click", () => handleSavePresetFrom(proProfileNameInput));

  proProfileNameInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") handleSavePresetFrom(proProfileNameInput);
  });
}
