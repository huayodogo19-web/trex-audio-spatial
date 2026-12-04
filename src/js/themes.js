import { dynThemePill, dynThemeSwatch, langActivePill, resetThemeBtn, thAccent, thBg, thBorder, thGlow, thGlowVal, thPanOp, thPanOpVal, thPanel, thRadius, thRadiusVal, thText, thWinOp, thWinOpVal, themeActivePill, themePresetsGrid, visDynUiCheck } from "./dom.js";
import { drawCurve } from "./eq.js";
import { applyLanguage, tr } from "../i18n.js";
import { refreshMediaState, renderV131UI } from "./media.js";
import { renderPeqGraph, syncSvgAccent } from "./peq.js";
import { renderAll } from "./render.js";
import { appState, invoke } from "./state.js";
import { renderTestUI } from "./test360.js";
import { THEME_PRESETS, applyTheme } from "../theme.js";
import { saveVisCfg } from "./visualizer.js";

let themeSyncTimer = null;

export function buildThemePresets() {
  themePresetsGrid.innerHTML = "";
  THEME_PRESETS.forEach((p) => {
    const card = document.createElement("button");
    card.type = "button";
    card.className = "theme-card";
    card.dataset.themeid = p.preset_id;
    card.innerHTML = `
      <div class="theme-swatches">
        <span class="swatch" style="background:${p.accent}"></span>
        <span class="swatch" style="background:${p.bg}"></span>
        <span class="swatch" style="background:${p.panel}"></span>
        <span class="swatch" style="background:${p.border}"></span>
      </div>
      <strong>${p.name}</strong>
      <span>${p.desc}</span>
    `;
    card.addEventListener("click", async () => {
      const themePayload = {
        preset_id: p.preset_id,
        accent: p.accent,
        bg: p.bg,
        panel: p.panel,
        border: p.border,
        text: p.text,
        window_opacity: p.window_opacity,
        panel_opacity: p.panel_opacity,
        glow_strength: p.glow_strength,
        border_radius: p.border_radius,
      };
      applyTheme(themePayload);
      syncSvgAccent(themePayload.accent);
      appState.config = await invoke("set_theme", { theme: themePayload });
      renderThemeUI();
      renderPeqGraph();
      drawCurve(appState.config.active.eq_bands);
    });
    themePresetsGrid.appendChild(card);
  });
}

export function renderThemeUI() {
  if (!appState.config || !appState.config.theme) return;
  const t = appState.config.theme;
  applyTheme(t); if (typeof applyDynamicTintOverlay === "function") applyDynamicTintOverlay();
  syncSvgAccent(t.accent);

  thAccent.value = t.accent || "#ff1e38";
  thBg.value = t.bg || "#050508";
  thPanel.value = t.panel || "#0d090c";
  thBorder.value = t.border || "#3d121a";
  thText.value = t.text || "#f8fafc";

  const wPct = Math.round((t.window_opacity ?? 0.94) * 100);
  const pPct = Math.round((t.panel_opacity ?? 0.88) * 100);
  const gPct = Math.round((t.glow_strength ?? 0.75) * 100);
  const rad = Math.round(t.border_radius ?? 14);

  thWinOp.value = String(wPct);
  thWinOpVal.textContent = `${wPct}%`;
  thPanOp.value = String(pPct);
  thPanOpVal.textContent = `${pPct}%`;
  thGlow.value = String(gPct);
  thGlowVal.textContent = `${gPct}%`;
  thRadius.value = String(rad);
  thRadiusVal.textContent = `${rad} px`;

  const lang = (appState.config && appState.config.language) || "en";
  applyLanguage(lang);
  if (langActivePill) langActivePill.textContent = lang === "en" ? "ENGLISH" : "ESPAÑOL";
  document.querySelectorAll("#lang-segmented button").forEach((b) => {
    b.classList.toggle("active", b.dataset.lang === lang);
  });
  const match = THEME_PRESETS.find((p) => p.preset_id === t.preset_id);
  themeActivePill.textContent = tr(match ? match.name.toUpperCase() : "PERSONALIZADO", lang);
  document.querySelectorAll(".theme-card").forEach((c) => {
    c.classList.toggle("active", c.dataset.themeid === t.preset_id);
  });
}

export function scheduleThemeSync() {
  if (!appState.config) return;
  const next = {
    preset_id: "custom",
    accent: thAccent.value,
    bg: thBg.value,
    panel: thPanel.value,
    border: thBorder.value,
    text: thText.value,
    window_opacity: parseInt(thWinOp.value, 10) / 100,
    panel_opacity: parseInt(thPanOp.value, 10) / 100,
    glow_strength: parseInt(thGlow.value, 10) / 100,
    border_radius: parseInt(thRadius.value, 10),
  };
  appState.config.theme = next;
  renderThemeUI();
  renderPeqGraph();
  drawCurve(appState.config.active.eq_bands);

  if (themeSyncTimer) clearTimeout(themeSyncTimer);
  themeSyncTimer = setTimeout(async () => {
    appState.config = await invoke("set_theme", { theme: next });
  }, 40);
}

// 1) Color dinamico de caratula + Tinte UI
export function rgbToHex(r, g, b) {
  return "#" + [r, g, b].map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, "0")).join("");
}

export function extractCoverColor(img) {
  try {
    const c = document.createElement("canvas");
    c.width = 24;
    c.height = 24;
    const ctx = c.getContext("2d", { willReadFrequently: true });
    ctx.drawImage(img, 0, 0, 24, 24);
    const data = ctx.getImageData(0, 0, 24, 24).data;

    let bestScore = -1;
    let best = [255, 30, 56];
    let rSum = 0, gSum = 0, bSum = 0, wSum = 0;

    for (let i = 0; i < data.length; i += 4) {
      const a = data[i + 3];
      if (a < 180) continue;
      const r = data[i], g = data[i + 1], b = data[i + 2];
      const max = Math.max(r, g, b);
      const min = Math.min(r, g, b);
      const sat = max === 0 ? 0 : (max - min) / max;
      const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
      if (lum < 0.12 || lum > 0.92) continue;

      const weight = sat * sat * (0.4 + Math.sin(lum * Math.PI));
      rSum += r * weight;
      gSum += g * weight;
      bSum += b * weight;
      wSum += weight;

      if (weight > bestScore) {
        bestScore = weight;
        best = [r, g, b];
      }
    }

    let r = best[0], g = best[1], b = best[2];
    if (wSum > 0.25) {
      r = rSum / wSum;
      g = gSum / wSum;
      b = bSum / wSum;
    }

    // Impulso neon sutil para asegurar buen brillo sobre fondo oscuro
    const peak = Math.max(r, g, b, 1);
    if (peak < 210) {
      const boost = 225 / peak;
      r = Math.min(255, r * boost);
      g = Math.min(255, g * boost);
      b = Math.min(255, b * boost);
    }

    const arr = [Math.round(r), Math.round(g), Math.round(b)];
    appState.coverColor = {
      rgbArr: arr,
      rgb: arr.join(", "),
      hex: rgbToHex(arr[0], arr[1], arr[2]),
    };
    syncDynamicUiTint();
  } catch (_) {
    appState.coverColor = null;
  }
}

let lastCoverArtUrl = "";

export function loadCoverColorFromUrl(url) {
  if (!url) {
    if (!lastCoverArtUrl && !appState.coverColor) return;
    lastCoverArtUrl = "";
    appState.coverColor = null;
    syncDynamicUiTint();
    return;
  }
  if (url === lastCoverArtUrl && appState.coverColor) return;
  lastCoverArtUrl = url;
  const probe = new Image();
  probe.onload = () => extractCoverColor(probe);
  probe.src = url;
}

export function applyDynamicTintOverlay() {
  const lang = (appState.config && appState.config.language) || "en";
  const active = Boolean(appState.visCfg.dynamicUiTint);
  if (visDynUiCheck) visDynUiCheck.checked = active;
  if (dynThemePill) dynThemePill.textContent = tr(active ? "ACTIVADO" : "DESACTIVADO", lang);
  if (dynThemeSwatch) {
    if (appState.coverColor) {
      dynThemeSwatch.style.background = appState.coverColor.hex;
      dynThemeSwatch.style.boxShadow = "0 0 10px rgba(" + appState.coverColor.rgb + ", 0.75)";
    } else {
      dynThemeSwatch.style.background = "";
      dynThemeSwatch.style.boxShadow = "";
    }
  }
  if (active && appState.coverColor) {
    const root = document.documentElement;
    const [r, g, b] = appState.coverColor.rgbArr;
    const br = Math.max(18, Math.round(r * 0.34));
    const bg = Math.max(18, Math.round(g * 0.34));
    const bb = Math.max(18, Math.round(b * 0.34));
    const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    root.style.setProperty("--accent", appState.coverColor.hex);
    root.style.setProperty("--accent-rgb", appState.coverColor.rgb);
    root.style.setProperty("--border", rgbToHex(br, bg, bb));
    root.style.setProperty("--border-rgb", br + ", " + bg + ", " + bb);
    root.style.setProperty("--on-accent", lum > 0.62 ? "#07070a" : "#ffffff");
  }
}

export function syncDynamicUiTint() {
  if (appState.visCfg.dynamicUiTint) {
    applyDynamicTintOverlay();
  } else {
    if (appState.config && appState.config.theme) applyTheme(appState.config.theme);
    applyDynamicTintOverlay();
  }
}

export function initThemes() {
  // Eventos Temas
  [thAccent, thBg, thPanel, thBorder, thText, thWinOp, thPanOp, thGlow, thRadius].forEach((el) => {
    el.addEventListener("input", scheduleThemeSync);
  });

  resetThemeBtn.addEventListener("click", async () => {
    appState.config = await invoke("reset_theme");
    renderAll();
  });

  document.querySelectorAll("#lang-segmented button").forEach((btn) => {
    btn.addEventListener("click", async () => {
      appState.config = await invoke("set_language", { language: btn.dataset.lang });
      renderAll();
      renderTestUI();
      renderV131UI();
    });
  });

  if (visDynUiCheck) {
    visDynUiCheck.checked = Boolean(appState.visCfg.dynamicUiTint);
    visDynUiCheck.addEventListener("change", () => {
      appState.visCfg.dynamicUiTint = visDynUiCheck.checked;
      saveVisCfg();
      syncDynamicUiTint();
      if (appState.visCfg.dynamicUiTint) refreshMediaState();
    });
  }

  const themePresetsGridEl = document.getElementById("theme-presets-grid");

  if (themePresetsGridEl) {
    themePresetsGridEl.addEventListener("click", (ev) => {
      if (ev.target && ev.target.closest("button") && appState.visCfg.dynamicUiTint) {
        appState.visCfg.dynamicUiTint = false;
        saveVisCfg();
        applyDynamicTintOverlay();
      }
    });
  }

  if (typeof resetThemeBtn !== "undefined" && resetThemeBtn) {
    resetThemeBtn.addEventListener("click", () => {
      if (appState.visCfg.dynamicUiTint) {
        appState.visCfg.dynamicUiTint = false;
        saveVisCfg();
        applyDynamicTintOverlay();
      }
    });
  }

  setInterval(() => {
    if (appState.visCfg.dynamicUiTint && !appState.mediaActiveTab && !document.hidden) {
      refreshMediaState();
    }
  }, 3000);

  applyDynamicTintOverlay();

  if (appState.visCfg.dynamicUiTint) {
    setTimeout(refreshMediaState, 500);
  }
}
