import { THEME_PRESETS, applyTheme } from "./theme.js";
import { applyLanguage, tr } from "./i18n.js";

const { invoke } = window.__TAURI__.core;

const FREQ_LABELS = ["32", "64", "125", "250", "500", "1K", "2K", "4K", "8K", "16K"];
const FREQ_VALUES = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
const PROFILE_NAMES = {
  game: "JUEGO",
  movie: "PELÍCULA",
  music: "MÚSICA",
  voice: "VOZ",
  custom: "PERSONALIZADO",
};
const MODE_BADGES = {
  surround71: "7.1",
  surround51: "5.1",
  stereo21: "2.1",
  bypass: "2.0",
};
const SPEAKER_LABELS = ["FL", "FR", "FC", "LFE", "RL", "RR", "SL", "SR"];
const ANGLE_SPECS = [
  { idx: 0, label: "FL (Frontal Izq)", min: 5, max: 75 },
  { idx: 1, label: "FR (Frontal Der)", min: -75, max: -5 },
  { idx: 6, label: "SR (Lateral Der)", min: -120, max: -60 },
  { idx: 5, label: "SL (Lateral Izq)", min: 60, max: 120 },
  { idx: 3, label: "RL (Trasero Izq)", min: 105, max: 170 },
  { idx: 4, label: "RR (Trasero Der)", min: -170, max: -105 },
];
const TEST_SIGNAL_NAMES = {
  beep: "Beep",
  pulse: "Pulso Suave",
  subbass: "Sub 55 Hz",
};

const appEl = document.querySelector(".app");
const logoMode = document.getElementById("logo-mode");
const masterBtn = document.getElementById("master-btn");
const masterLabel = document.getElementById("master-label");
const quitBtn = document.getElementById("quit-btn");
const statusText = document.getElementById("status-text");
const activeProfilePill = document.getElementById("active-profile-pill");
const intensityPill = document.getElementById("intensity-pill");
const intensitySlider = document.getElementById("intensity-slider");
const masterVolSlider = document.getElementById("master-vol-slider");
const masterVolPill = document.getElementById("master-vol-pill");
const preampPill = document.getElementById("preamp-pill");
const peqActiveBadge = document.getElementById("peq-active-badge");
const toggleLoudness = document.getElementById("toggle-loudness");
const toggleDialogue = document.getElementById("toggle-dialogue");
const toggleLeveler = document.getElementById("toggle-leveler");
const toggleEq = document.getElementById("toggle-eq");
const togglePreamp = document.getElementById("toggle-preamp");
const resetEqBtn = document.getElementById("reset-eq-btn");
const profileNameInput = document.getElementById("profile-name-input");
const saveProfileBtn = document.getElementById("save-profile-btn");
const savedProfilesList = document.getElementById("saved-profiles-list");
const proProfileNameInput = document.getElementById("pro-profile-name-input");
const proSaveProfileBtn = document.getElementById("pro-save-profile-btn");
const proSavedProfilesList = document.getElementById("pro-saved-profiles-list");
const slidersGrid = document.getElementById("sliders-grid");
const eqLine = document.getElementById("eq-line");
const eqArea = document.getElementById("eq-area");
const eqDots = document.getElementById("eq-dots");
const eqGradTop = document.getElementById("eq-grad-top");
const eqGradBot = document.getElementById("eq-grad-bot");
const peqGradTop = document.getElementById("peq-grad-top");
const peqGradBot = document.getElementById("peq-grad-bot");

// Experto Pro
const peqSvg = document.getElementById("peq-svg");
const peqGrid = document.getElementById("peq-grid");
const peqCurve = document.getElementById("peq-curve");
const peqArea = document.getElementById("peq-area");
const peqNodes = document.getElementById("peq-nodes");
const peqCountPill = document.getElementById("peq-count-pill");
const peqType = document.getElementById("peq-type");
const peqFreq = document.getElementById("peq-freq");
const peqFreqVal = document.getElementById("peq-freq-val");
const peqGain = document.getElementById("peq-gain");
const peqGainVal = document.getElementById("peq-gain-val");
const peqQ = document.getElementById("peq-q");
const peqQVal = document.getElementById("peq-q-val");
const peqEnabled = document.getElementById("peq-enabled");
const peqDeleteBtn = document.getElementById("peq-delete-btn");
const peqChips = document.getElementById("peq-chips");
const addPeqBtn = document.getElementById("add-peq-btn");
const copy10Btn = document.getElementById("copy-10-to-peq-btn");
const resetPeqBtn = document.getElementById("reset-peq-btn");
const speakersMixer = document.getElementById("speakers-mixer");
const anglesGrid = document.getElementById("angles-grid");
const resetSpeakersBtn = document.getElementById("reset-speakers-btn");
const roomSlider = document.getElementById("room-slider");
const roomPill = document.getElementById("room-pill");
const sofaPathInput = document.getElementById("sofa-path-input");
const applySofaBtn = document.getElementById("apply-sofa-btn");

// Pruebas 360
const testStatusPill = document.getElementById("test-status-pill");
const orbitBtn = document.getElementById("orbit-btn");
const stopTestBtn = document.getElementById("stop-test-btn");
const testGainSlider = document.getElementById("test-gain-slider");
const testGainLabel = document.getElementById("test-gain-label");
const testGainPill = document.getElementById("test-gain-pill");
const orbitDot = document.getElementById("orbit-dot");

// Temas
const themePresetsGrid = document.getElementById("theme-presets-grid");
const themeActivePill = document.getElementById("theme-active-pill");
const langActivePill = document.getElementById("lang-active-pill");
const resetThemeBtn = document.getElementById("reset-theme-btn");
const thAccent = document.getElementById("th-accent");
const thBg = document.getElementById("th-bg");
const thPanel = document.getElementById("th-panel");
const thBorder = document.getElementById("th-border");
const thText = document.getElementById("th-text");
const thWinOp = document.getElementById("th-win-op");
const thWinOpVal = document.getElementById("th-win-op-val");
const thPanOp = document.getElementById("th-pan-op");
const thPanOpVal = document.getElementById("th-pan-op-val");
const thGlow = document.getElementById("th-glow");
const thGlowVal = document.getElementById("th-glow-val");
const thRadius = document.getElementById("th-radius");
const thRadiusVal = document.getElementById("th-radius-val");

let config = null;
let activeSavedName = null;
let selectedPeqIdx = 0;
let draggingPeqIdx = -1;
let peqSyncTimer = null;
let themeSyncTimer = null;

const testSignalGains = { beep: 28, pulse: 35, subbass: 50 };
let testState = {
  target: { kind: "off" },
  signal: "beep",
  gain: 0.28,
};
let orbitRaf = null;
let orbitStartMs = 0;

const sliderInputs = [];
const valueLabels = [];
const speakerInputs = [];
const speakerVals = [];
const angleInputs = {};
const angleVals = {};

function formatDb(v) {
  return (v > 0 ? "+" : "") + v.toFixed(1);
}

function formatHz(f) {
  return f >= 1000 ? `${(f / 1000).toFixed(2)} kHz` : `${Math.round(f)} Hz`;
}

function freqToX(freq) {
  const f = Math.min(20000, Math.max(20, freq));
  return (Math.log10(f / 20) / Math.log10(1000)) * 1000;
}

function xToFreq(x) {
  const t = Math.min(1, Math.max(0, x / 1000));
  return 20 * Math.pow(1000, t);
}

function gainToY(db) {
  const clamped = Math.min(18, Math.max(-18, db));
  return 110 - (clamped / 18) * 94;
}

function yToGain(y) {
  const g = ((110 - y) / 94) * 18;
  return Math.round(Math.min(18, Math.max(-18, g)) * 5) / 5;
}

function freqToSlider(f) {
  return Math.round((Math.log10(Math.max(20, f) / 20) / Math.log10(1000)) * 1000);
}

function sliderToFreq(v) {
  return Math.round(20 * Math.pow(1000, v / 1000));
}

function calcBiquadCoeffs(band, fs = 48000) {
  const f0 = Math.min(fs * 0.45, Math.max(15, band.freq));
  const w0 = (2 * Math.PI * f0) / fs;
  const cw = Math.cos(w0);
  const sw = Math.sin(w0);
  const q = Math.min(18, Math.max(0.15, band.q));
  const g = Math.min(18, Math.max(-18, band.gain_db));
  const A = Math.pow(10, g / 40);
  let b0 = 1, b1 = 0, b2 = 0, a0 = 1, a1 = 0, a2 = 0;

  if (band.filter_type === "peaking") {
    const alpha = sw / (2 * q);
    b0 = 1 + alpha * A; b1 = -2 * cw; b2 = 1 - alpha * A;
    a0 = 1 + alpha / A; a1 = -2 * cw; a2 = 1 - alpha / A;
  } else if (band.filter_type === "lowshelf") {
    const s = Math.min(1, Math.max(0.2, q));
    const alpha = (sw * 0.5) * Math.sqrt(Math.max(0, (A + 1 / A) * (1 / s - 1) + 2));
    const k = 2 * Math.sqrt(A) * alpha;
    b0 = A * ((A + 1) - (A - 1) * cw + k);
    b1 = 2 * A * ((A - 1) - (A + 1) * cw);
    b2 = A * ((A + 1) - (A - 1) * cw - k);
    a0 = (A + 1) + (A - 1) * cw + k;
    a1 = -2 * ((A - 1) + (A + 1) * cw);
    a2 = (A + 1) + (A - 1) * cw - k;
  } else if (band.filter_type === "highshelf") {
    const s = Math.min(1, Math.max(0.2, q));
    const alpha = (sw * 0.5) * Math.sqrt(Math.max(0, (A + 1 / A) * (1 / s - 1) + 2));
    const k = 2 * Math.sqrt(A) * alpha;
    b0 = A * ((A + 1) + (A - 1) * cw + k);
    b1 = -2 * A * ((A - 1) + (A + 1) * cw);
    b2 = A * ((A + 1) + (A - 1) * cw - k);
    a0 = (A + 1) - (A - 1) * cw + k;
    a1 = 2 * ((A - 1) - (A + 1) * cw);
    a2 = (A + 1) - (A - 1) * cw - k;
  } else if (band.filter_type === "lowpass") {
    const alpha = sw / (2 * q);
    b0 = (1 - cw) * 0.5; b1 = 1 - cw; b2 = (1 - cw) * 0.5;
    a0 = 1 + alpha; a1 = -2 * cw; a2 = 1 - alpha;
  } else if (band.filter_type === "highpass") {
    const alpha = sw / (2 * q);
    b0 = (1 + cw) * 0.5; b1 = -(1 + cw); b2 = (1 + cw) * 0.5;
    a0 = 1 + alpha; a1 = -2 * cw; a2 = 1 - alpha;
  }
  return { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0 };
}

function evalMagDb(c, freq, fs = 48000) {
  const w = (2 * Math.PI * freq) / fs;
  const cw = Math.cos(w), sw = Math.sin(w);
  const c2 = Math.cos(2 * w), s2 = Math.sin(2 * w);
  const nr = c.b0 + c.b1 * cw + c.b2 * c2;
  const ni = -(c.b1 * sw + c.b2 * s2);
  const dr = 1 + c.a1 * cw + c.a2 * c2;
  const di = -(c.a1 * sw + c.a2 * s2);
  const ratio = (nr * nr + ni * ni) / Math.max(1e-12, dr * dr + di * di);
  return 10 * Math.log10(Math.max(1e-12, ratio));
}

function syncSvgAccent(accent) {
  const color = accent || "#ff1e38";
  if (eqGradTop) eqGradTop.setAttribute("stop-color", color);
  if (eqGradBot) eqGradBot.setAttribute("stop-color", color);
  if (peqGradTop) peqGradTop.setAttribute("stop-color", color);
  if (peqGradBot) peqGradBot.setAttribute("stop-color", color);
}

function buildPeqGrid() {
  const freqs = [30, 60, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  const dbs = [-12, -6, 0, 6, 12];
  let html = "";
  freqs.forEach((f) => {
    const x = freqToX(f).toFixed(1);
    const lbl = f >= 1000 ? `${f / 1000}k` : `${f}`;
    html += `<line x1="${x}" y1="0" x2="${x}" y2="220" class="peq-grid-line" />`;
    html += `<text x="${parseFloat(x) + 3}" y="214" class="peq-grid-label">${lbl}</text>`;
  });
  dbs.forEach((db) => {
    const y = gainToY(db).toFixed(1);
    const cls = db === 0 ? "peq-grid-zero" : "peq-grid-line";
    html += `<line x1="0" y1="${y}" x2="1000" y2="${y}" class="${cls}" />`;
    html += `<text x="6" y="${parseFloat(y) - 3}" class="peq-grid-label">${db > 0 ? "+" : ""}${db}dB</text>`;
  });
  peqGrid.innerHTML = html;
}

function renderPeqGraph() {
  if (!config) return;
  const bands = config.active.parametric_bands || [];
  const accent = (config.theme && config.theme.accent) || "#ff1e38";
  const lang = (config && config.language) || "en";
  peqCountPill.textContent = lang === "en" ? `${bands.length} band${bands.length === 1 ? "" : "s"}` : `${bands.length} banda${bands.length === 1 ? "" : "s"}`;

  const activeCoeffs = bands.filter((b) => b.enabled).map((b) => calcBiquadCoeffs(b));
  const samples = 150;
  let d = "";
  for (let i = 0; i <= samples; i++) {
    const x = (i / samples) * 1000;
    const freq = xToFreq(x);
    let totalDb = 0;
    for (let k = 0; k < activeCoeffs.length; k++) {
      totalDb += evalMagDb(activeCoeffs[k], freq);
    }
    const y = gainToY(totalDb);
    d += (i === 0 ? "M " : " L ") + `${x.toFixed(1)} ${y.toFixed(1)}`;
  }
  peqCurve.setAttribute("d", d);
  peqArea.setAttribute("d", `${d} L 1000 110 L 0 110 Z`);

  peqNodes.innerHTML = bands
    .map((b, i) => {
      const cx = freqToX(b.freq).toFixed(1);
      const isPass = b.filter_type === "lowpass" || b.filter_type === "highpass";
      const cy = gainToY(isPass ? 0 : b.gain_db).toFixed(1);
      const sel = i === selectedPeqIdx;
      const fill = !b.enabled ? "#475569" : sel ? "#ffffff" : accent;
      const stroke = sel ? accent : "#050508";
      const r = sel ? 8 : 6.5;
      return `<g data-idx="${i}">
        <circle class="peq-node-circle" data-idx="${i}" cx="${cx}" cy="${cy}" r="${r}" fill="${fill}" stroke="${stroke}" stroke-width="2.4" />
        <text x="${cx}" y="${parseFloat(cy) - 11}" text-anchor="middle" fill="${fill}" font-size="10" font-weight="700">${i + 1}</text>
      </g>`;
    })
    .join("");

  peqChips.innerHTML = "";
  bands.forEach((b, i) => {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "peq-chip";
    if (i === selectedPeqIdx) btn.classList.add("selected");
    if (!b.enabled) btn.classList.add("disabled");
    btn.textContent = `#${i + 1} · ${formatHz(b.freq)} (${formatDb(b.gain_db)} dB)`;
    btn.addEventListener("click", () => {
      selectedPeqIdx = i;
      renderPeqGraph();
      renderPeqInspector();
    });
    peqChips.appendChild(btn);
  });
}

function renderPeqInspector() {
  if (!config) return;
  const bands = config.active.parametric_bands || [];
  if (bands.length === 0) {
    peqFreqVal.textContent = "-";
    peqGainVal.textContent = "-";
    peqQVal.textContent = "-";
    return;
  }
  if (selectedPeqIdx >= bands.length) selectedPeqIdx = bands.length - 1;
  const b = bands[selectedPeqIdx];
  const isPass = b.filter_type === "lowpass" || b.filter_type === "highpass";

  peqType.value = b.filter_type;
  peqFreq.value = String(freqToSlider(b.freq));
  peqFreqVal.textContent = formatHz(b.freq);
  peqGain.disabled = isPass;
  peqGain.value = String(b.gain_db);
  peqGainVal.textContent = isPass ? "N/A" : `${formatDb(b.gain_db)} dB`;
  peqQ.value = String(b.q);
  peqQVal.textContent = b.q.toFixed(2);
  peqEnabled.checked = b.enabled;
}

function schedulePeqSync() {
  activeSavedName = null;
  if (peqSyncTimer) clearTimeout(peqSyncTimer);
  peqSyncTimer = setTimeout(async () => {
    if (!config) return;
    config = await invoke("set_parametric_bands", { bands: config.active.parametric_bands });
    renderMeta();
  }, 25);
}

function buildSliders() {
  slidersGrid.innerHTML = "";
  FREQ_LABELS.forEach((label, idx) => {
    const col = document.createElement("div");
    col.className = "band-col";

    const val = document.createElement("span");
    val.className = "band-val";
    val.textContent = "0.0";

    const input = document.createElement("input");
    input.type = "range";
    input.className = "band-slider";
    input.min = "-12";
    input.max = "12";
    input.step = "0.5";
    input.value = "0";

    input.addEventListener("input", async () => {
      const gain = parseFloat(input.value);
      val.textContent = formatDb(gain);
      activeSavedName = null;
      if (config) {
        config.active.eq_bands[idx] = gain;
        drawCurve(config.active.eq_bands);
        updatePreampReadout();
      }
      config = await invoke("set_eq_band", { index: idx, gain });
      renderMeta();
    });

    const freq = document.createElement("span");
    freq.className = "band-freq";
    freq.textContent = label;

    col.append(val, input, freq);
    slidersGrid.appendChild(col);
    sliderInputs.push(input);
    valueLabels.push(val);
  });
}

function buildSpeakersUI() {
  speakersMixer.innerHTML = "";
  SPEAKER_LABELS.forEach((lbl, idx) => {
    const cell = document.createElement("div");
    cell.className = "spk-cell";
    const head = document.createElement("div");
    head.className = "spk-cell-head";
    const title = document.createElement("strong");
    title.textContent = lbl;
    const val = document.createElement("span");
    val.textContent = "0.0 dB";
    head.append(title, val);

    const slider = document.createElement("input");
    slider.type = "range";
    slider.min = "-12";
    slider.max = "12";
    slider.step = "0.5";
    slider.value = "0";
    slider.addEventListener("input", async () => {
      const g = parseFloat(slider.value);
      val.textContent = `${formatDb(g)} dB`;
      activeSavedName = null;
      config = await invoke("set_speaker_gain", { index: idx, gain: g });
      renderMeta();
    });

    cell.append(head, slider);
    speakersMixer.appendChild(cell);
    speakerInputs.push(slider);
    speakerVals.push(val);
  });

  anglesGrid.innerHTML = "";
  ANGLE_SPECS.forEach((spec) => {
    const row = document.createElement("div");
    row.className = "angle-row";
    const head = document.createElement("div");
    head.className = "angle-row-head";
    const lbl = document.createElement("span");
    lbl.textContent = spec.label;
    const val = document.createElement("strong");
    val.textContent = "0°";
    head.append(lbl, val);

    const slider = document.createElement("input");
    slider.type = "range";
    slider.min = String(spec.min);
    slider.max = String(spec.max);
    slider.step = "1";
    slider.addEventListener("input", () => {
      val.textContent = `${slider.value}°`;
    });
    slider.addEventListener("change", async () => {
      const ang = parseFloat(slider.value);
      activeSavedName = null;
      config = await invoke("set_speaker_angle", { index: spec.idx, angle: ang });
      renderMeta();
    });

    row.append(head, slider);
    anglesGrid.appendChild(row);
    angleInputs[spec.idx] = slider;
    angleVals[spec.idx] = val;
  });
}

function buildThemePresets() {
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
      config = await invoke("set_theme", { theme: themePayload });
      renderThemeUI();
      renderPeqGraph();
      drawCurve(config.active.eq_bands);
    });
    themePresetsGrid.appendChild(card);
  });
}

function renderThemeUI() {
  if (!config || !config.theme) return;
  const t = config.theme;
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

  const lang = (config && config.language) || "en";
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

function scheduleThemeSync() {
  if (!config) return;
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
  config.theme = next;
  renderThemeUI();
  renderPeqGraph();
  drawCurve(config.active.eq_bands);

  if (themeSyncTimer) clearTimeout(themeSyncTimer);
  themeSyncTimer = setTimeout(async () => {
    config = await invoke("set_theme", { theme: next });
  }, 40);
}

function drawCurve(bands) {
  const accent = (config && config.theme && config.theme.accent) || "#ff1e38";
  const pts = bands.map((g, i) => [50 + i * 100, 50 - (g / 12) * 40]);
  let d = `M ${pts[0][0]} ${pts[0][1]}`;
  for (let i = 0; i < pts.length - 1; i++) {
    const [x1, y1] = pts[i];
    const [x2, y2] = pts[i + 1];
    const cx = (x1 + x2) / 2;
    d += ` C ${cx} ${y1}, ${cx} ${y2}, ${x2} ${y2}`;
  }
  eqLine.setAttribute("d", d);
  eqArea.setAttribute("d", `${d} L 950 100 L 50 100 Z`);
  eqDots.innerHTML = pts.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="4" fill="${accent}" />`).join("");
}

function updatePreampReadout() {
  if (!config) return;
  const maxBoost = Math.max(0, ...config.active.eq_bands);
  const atten = config.active.auto_preamp ? -maxBoost : 0;
  preampPill.textContent = `Auto-Preamp: ${atten.toFixed(1)} dB`;
}

function populateSavedContainer(container) {
  container.innerHTML = "";
  const list = (config && config.saved_profiles) || [];
  if (list.length === 0) {
    const empty = document.createElement("span");
    empty.className = "saved-empty";
    empty.textContent = tr("Aún no guardas presets propios.", (config && config.language) || "en");
    container.appendChild(empty);
    return;
  }

  list.forEach((item) => {
    const chip = document.createElement("div");
    chip.className = "saved-chip";
    if (activeSavedName && activeSavedName.toLowerCase() === item.name.toLowerCase()) {
      chip.classList.add("active");
    }

    const loadBtn = document.createElement("button");
    loadBtn.type = "button";
    loadBtn.className = "saved-chip-load";
    loadBtn.textContent = item.name;
    loadBtn.addEventListener("click", async () => {
      activeSavedName = item.name;
      profileNameInput.value = item.name;
      proProfileNameInput.value = item.name;
      config = await invoke("load_profile", { name: item.name });
      renderAll();
    });

    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "saved-chip-del";
    delBtn.title = tr("Eliminar preset", (config && config.language) || "en");
    delBtn.textContent = "×";
    delBtn.addEventListener("click", async () => {
      if (activeSavedName && activeSavedName.toLowerCase() === item.name.toLowerCase()) {
        activeSavedName = null;
      }
      config = await invoke("delete_profile", { name: item.name });
      renderSavedProfiles();
    });

    chip.append(loadBtn, delBtn);
    container.appendChild(chip);
  });
}

function renderSavedProfiles() {
  populateSavedContainer(savedProfilesList);
  populateSavedContainer(proSavedProfilesList);
}

function renderMeta() {
  if (!config) return;
  const s = config.active;

  logoMode.textContent = MODE_BADGES[s.spatial] || "7.1";
  masterBtn.classList.toggle("active", s.master_enabled);
  const lang = (config && config.language) || "en";
  masterLabel.textContent = s.master_enabled ? tr("ENCENDIDO", lang) : tr("APAGADO", lang);
  appEl.classList.toggle("bypassed", !s.master_enabled);

  const hpLabel = s.headphone_type === "inear" ? "In-Ear" : tr("Diadema", lang);
  const eqTag = s.eq_mode === "parametric" ? tr("PEQ Pro", lang) : tr("EQ 10B", lang);
  statusText.textContent = s.master_enabled
    ? `PipeWire 48 kHz · ${MODE_BADGES[s.spatial] || "7.1"} · ${hpLabel} · ${eqTag}`
    : tr("PipeWire 48 kHz · Paso Directo (Bypass)", lang);

  activeProfilePill.textContent = activeSavedName
    ? activeSavedName.toUpperCase()
    : tr(PROFILE_NAMES[s.profile] || "PERSONALIZADO", lang);

  document.querySelectorAll(".profile-card").forEach((btn) => {
    btn.classList.toggle("active", !activeSavedName && btn.dataset.profile === s.profile);
  });

  document.querySelectorAll("#spatial-segmented button, #test-spatial-segmented button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.spatial === s.spatial);
  });

  document.querySelectorAll("#headphone-segmented button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.hp === s.headphone_type);
  });

  document.querySelectorAll("#eq-mode-segmented button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.eqmode === s.eq_mode);
  });

  peqActiveBadge.classList.toggle("hidden", s.eq_mode !== "parametric");

  const pct = Math.round((s.spatial_intensity ?? 0.7) * 100);
  intensitySlider.value = String(pct);
  intensityPill.textContent = `${tr("Intensidad", lang)}: ${pct}%`;

  const mVol = s.master_volume_db ?? 0;
  masterVolSlider.value = String(mVol);
  masterVolPill.textContent = `${formatDb(mVol)} dB`;

  const roomPct = Math.round((s.room_size ?? 0.35) * 100);
  roomSlider.value = String(roomPct);
  roomPill.textContent = `${tr("Sala", lang)}: ${roomPct}%`;

  toggleLoudness.checked = s.loudness_boost;
  toggleDialogue.checked = s.dialogue_enhancer;
  toggleLeveler.checked = s.volume_leveler;
  toggleEq.checked = s.eq_enabled;
  togglePreamp.checked = s.auto_preamp;
  updatePreampReadout();
  renderSavedProfiles();
}

function renderAll() {
  if (!config) return;
  const s = config.active;
  renderThemeUI();
  renderMeta();
  s.eq_bands.forEach((g, i) => {
    sliderInputs[i].value = String(g);
    valueLabels[i].textContent = formatDb(g);
  });
  drawCurve(s.eq_bands);

  (s.speaker_gains_db || [0, 0, 0, 0, 0, 0, 0, 0]).forEach((g, i) => {
    if (speakerInputs[i]) {
      speakerInputs[i].value = String(g);
      speakerVals[i].textContent = `${formatDb(g)} dB`;
    }
  });

  const angs = s.speaker_angles || [30, -30, 0, 135, -135, 90, -90];
  ANGLE_SPECS.forEach((spec) => {
    const val = Math.round(angs[spec.idx] ?? 0);
    if (angleInputs[spec.idx]) {
      angleInputs[spec.idx].value = String(val);
      angleVals[spec.idx].textContent = `${val}°`;
    }
  });

  sofaPathInput.value = s.sofa_path || "";
  renderPeqGraph();
  renderPeqInspector();
}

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
  config = await invoke("set_master", { enabled: !config.active.master_enabled });
  renderMeta();
});

quitBtn.addEventListener("click", async () => {
  await invoke("quit_app");
});

document.querySelectorAll(".profile-card").forEach((btn) => {
  btn.addEventListener("click", async () => {
    activeSavedName = null;
    config = await invoke("set_profile", { profile: btn.dataset.profile });
    renderAll();
  });
});

document.querySelectorAll("#spatial-segmented button, #test-spatial-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    activeSavedName = null;
    config = await invoke("set_spatial", { mode: btn.dataset.spatial });
    renderMeta();
  });
});

document.querySelectorAll("#headphone-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    config = await invoke("set_headphone", { kind: btn.dataset.hp });
    renderMeta();
  });
});

intensitySlider.addEventListener("input", async () => {
  const pct = parseInt(intensitySlider.value, 10);
  intensityPill.textContent = `${tr("Intensidad", (config && config.language) || "en")}: ${pct}%`;
  activeSavedName = null;
  config = await invoke("set_intensity", { value: pct / 100 });
  renderMeta();
});

masterVolSlider.addEventListener("input", async () => {
  const db = parseFloat(masterVolSlider.value);
  masterVolPill.textContent = `${formatDb(db)} dB`;
  config = await invoke("set_master_volume", { value: db });
});

toggleLoudness.addEventListener("change", async () => {
  activeSavedName = null;
  config = await invoke("set_loudness", { enabled: toggleLoudness.checked });
  renderMeta();
});

toggleDialogue.addEventListener("change", async () => {
  activeSavedName = null;
  config = await invoke("set_dialogue", { enabled: toggleDialogue.checked });
  renderMeta();
});

toggleLeveler.addEventListener("change", async () => {
  activeSavedName = null;
  config = await invoke("set_leveler", { enabled: toggleLeveler.checked });
  renderMeta();
});

toggleEq.addEventListener("change", async () => {
  config = await invoke("set_eq_enabled", { enabled: toggleEq.checked });
  renderMeta();
});

togglePreamp.addEventListener("change", async () => {
  config = await invoke("set_auto_preamp", { enabled: togglePreamp.checked });
  renderMeta();
});

resetEqBtn.addEventListener("click", async () => {
  activeSavedName = null;
  config = await invoke("reset_eq");
  renderAll();
});

async function handleSavePresetFrom(inputEl) {
  const name = inputEl.value.trim();
  if (!name) return;
  activeSavedName = name;
  profileNameInput.value = name;
  proProfileNameInput.value = name;
  config = await invoke("save_profile", { name });
  renderMeta();
}

saveProfileBtn.addEventListener("click", () => handleSavePresetFrom(profileNameInput));
profileNameInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") handleSavePresetFrom(profileNameInput);
});

proSaveProfileBtn.addEventListener("click", () => handleSavePresetFrom(proProfileNameInput));
proProfileNameInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") handleSavePresetFrom(proProfileNameInput);
});

// Experto Pro (PEQ)
document.querySelectorAll("#eq-mode-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    config = await invoke("set_eq_mode", { mode: btn.dataset.eqmode });
    renderMeta();
  });
});

function getSvgCoords(e) {
  const rect = peqSvg.getBoundingClientRect();
  return {
    x: ((e.clientX - rect.left) / rect.width) * 1000,
    y: ((e.clientY - rect.top) / rect.height) * 220,
  };
}

peqSvg.addEventListener("pointerdown", async (e) => {
  if (!config) return;
  const target = e.target;
  if (target && target.dataset && target.dataset.idx !== undefined) {
    draggingPeqIdx = parseInt(target.dataset.idx, 10);
    selectedPeqIdx = draggingPeqIdx;
    peqSvg.setPointerCapture(e.pointerId);
    renderPeqGraph();
    renderPeqInspector();
    return;
  }
  if (config.active.parametric_bands.length >= 32) return;
  const { x, y } = getSvgCoords(e);
  config.active.parametric_bands.push({
    freq: Math.round(xToFreq(x)),
    gain_db: yToGain(y),
    q: 1.4,
    filter_type: "peaking",
    enabled: true,
  });
  selectedPeqIdx = config.active.parametric_bands.length - 1;
  draggingPeqIdx = selectedPeqIdx;
  peqSvg.setPointerCapture(e.pointerId);
  if (config.active.eq_mode !== "parametric") {
    config = await invoke("set_eq_mode", { mode: "parametric" });
  }
  renderPeqGraph();
  renderPeqInspector();
  schedulePeqSync();
});

peqSvg.addEventListener("pointermove", (e) => {
  if (draggingPeqIdx < 0 || !config) return;
  const b = config.active.parametric_bands[draggingPeqIdx];
  if (!b) return;
  const { x, y } = getSvgCoords(e);
  b.freq = Math.round(xToFreq(x));
  if (b.filter_type !== "lowpass" && b.filter_type !== "highpass") {
    b.gain_db = yToGain(y);
  }
  renderPeqGraph();
  renderPeqInspector();
  schedulePeqSync();
});

peqSvg.addEventListener("pointerup", () => {
  draggingPeqIdx = -1;
});

peqSvg.addEventListener("wheel", (e) => {
  if (!config || !config.active.parametric_bands[selectedPeqIdx]) return;
  e.preventDefault();
  const b = config.active.parametric_bands[selectedPeqIdx];
  const delta = e.deltaY < 0 ? 0.15 : -0.15;
  b.q = Math.round(Math.min(12, Math.max(0.2, b.q + delta)) * 20) / 20;
  renderPeqGraph();
  renderPeqInspector();
  schedulePeqSync();
});

function mutateSelectedPeq(fn) {
  if (!config || !config.active.parametric_bands[selectedPeqIdx]) return;
  fn(config.active.parametric_bands[selectedPeqIdx]);
  renderPeqGraph();
  renderPeqInspector();
  schedulePeqSync();
}

peqType.addEventListener("change", () => mutateSelectedPeq((b) => { b.filter_type = peqType.value; }));
peqFreq.addEventListener("input", () => mutateSelectedPeq((b) => { b.freq = sliderToFreq(parseFloat(peqFreq.value)); }));
peqGain.addEventListener("input", () => mutateSelectedPeq((b) => { b.gain_db = parseFloat(peqGain.value); }));
peqQ.addEventListener("input", () => mutateSelectedPeq((b) => { b.q = parseFloat(peqQ.value); }));
peqEnabled.addEventListener("change", () => mutateSelectedPeq((b) => { b.enabled = peqEnabled.checked; }));

peqDeleteBtn.addEventListener("click", () => {
  if (!config || config.active.parametric_bands.length <= 1) return;
  config.active.parametric_bands.splice(selectedPeqIdx, 1);
  selectedPeqIdx = Math.max(0, selectedPeqIdx - 1);
  renderPeqGraph();
  renderPeqInspector();
  schedulePeqSync();
});

addPeqBtn.addEventListener("click", async () => {
  if (!config || config.active.parametric_bands.length >= 32) return;
  config.active.parametric_bands.push({
    freq: 1000,
    gain_db: 0,
    q: 1.4,
    filter_type: "peaking",
    enabled: true,
  });
  selectedPeqIdx = config.active.parametric_bands.length - 1;
  if (config.active.eq_mode !== "parametric") {
    config = await invoke("set_eq_mode", { mode: "parametric" });
  }
  renderPeqGraph();
  renderPeqInspector();
  schedulePeqSync();
});

copy10Btn.addEventListener("click", async () => {
  if (!config) return;
  const imported = config.active.eq_bands.map((g, i) => ({
    freq: FREQ_VALUES[i],
    gain_db: g,
    q: 1.41,
    filter_type: "peaking",
    enabled: true,
  }));
  config.active.parametric_bands = imported;
  selectedPeqIdx = 0;
  config = await invoke("set_eq_mode", { mode: "parametric" });
  config = await invoke("set_parametric_bands", { bands: imported });
  renderAll();
});

resetPeqBtn.addEventListener("click", async () => {
  config = await invoke("reset_parametric_eq");
  selectedPeqIdx = 0;
  renderAll();
});

roomSlider.addEventListener("input", async () => {
  const pct = parseInt(roomSlider.value, 10);
  roomPill.textContent = `Sala: ${pct}%`;
  config = await invoke("set_room_size", { value: pct / 100 });
});

resetSpeakersBtn.addEventListener("click", async () => {
  config = await invoke("reset_speakers");
  renderAll();
});

applySofaBtn.addEventListener("click", async () => {
  config = await invoke("set_sofa_path", { path: sofaPathInput.value.trim() });
  renderMeta();
});

// Pruebas 360
function updateOrbitAnimation() {
  if (testState.target.kind !== "orbit360") {
    orbitDot.classList.add("hidden");
    if (orbitRaf) cancelAnimationFrame(orbitRaf);
    orbitRaf = null;
    return;
  }
  orbitDot.classList.remove("hidden");
  const elapsed = (performance.now() - orbitStartMs) / 1000;
  const deg = (elapsed * 60) % 360;
  const rad = ((deg - 90) * Math.PI) / 180;
  const r = 137;
  orbitDot.style.left = `${170 + r * Math.cos(rad)}px`;
  orbitDot.style.top = `${170 + r * Math.sin(rad)}px`;
  orbitRaf = requestAnimationFrame(updateOrbitAnimation);
}

function renderTestUI() {
  const kind = testState.target.kind;
  document.querySelectorAll(".spk-node").forEach((btn) => {
    const ch = parseInt(btn.dataset.ch, 10);
    btn.classList.toggle("active", kind === "channel" && testState.target.channel === ch);
  });

  const lang = (config && config.language) || "en";
  if (kind === "off") {
    testStatusPill.textContent = tr("DETENIDO", lang);
  } else if (kind === "orbit360") {
    testStatusPill.textContent = tr("ÓRBITA 360° ACTIVA", lang);
  } else {
    testStatusPill.textContent = `${tr("PROBANDO", lang)}: ${SPEAKER_LABELS[testState.target.channel]}`;
  }

  document.querySelectorAll("#test-signal-segmented button").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.sig === testState.signal);
  });

  const activePct = testSignalGains[testState.signal] ?? 28;
  testGainSlider.value = String(activePct);
  const sigName = tr(TEST_SIGNAL_NAMES[testState.signal] || "Beep", lang);
  testGainLabel.textContent = lang === "en" ? `${sigName} Volume` : `Volumen de ${sigName}`;
  testGainPill.textContent = activePct === 0 ? tr("Silencio", lang) : `${activePct}%`;
  updateOrbitAnimation();
}

async function applyTestState() {
  testState = await invoke("set_test_config", { test: testState });
  renderTestUI();
}

document.querySelectorAll(".spk-node").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const ch = parseInt(btn.dataset.ch, 10);
    if (testState.target.kind === "channel" && testState.target.channel === ch) {
      testState.target = { kind: "off" };
    } else {
      testState.target = { kind: "channel", channel: ch };
    }
    await applyTestState();
  });
});

orbitBtn.addEventListener("click", async () => {
  if (testState.target.kind === "orbit360") {
    testState.target = { kind: "off" };
  } else {
    orbitStartMs = performance.now();
    testState.target = { kind: "orbit360" };
  }
  await applyTestState();
});

stopTestBtn.addEventListener("click", async () => {
  testState = await invoke("stop_test");
  renderTestUI();
});

document.querySelectorAll("#test-signal-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    testState.signal = btn.dataset.sig;
    const savedPct = testSignalGains[testState.signal] ?? 28;
    testState.gain = savedPct / 100;
    if (testState.target.kind !== "off") {
      await applyTestState();
    } else {
      renderTestUI();
    }
  });
});

testGainSlider.addEventListener("input", async () => {
  const pct = parseInt(testGainSlider.value, 10);
  testSignalGains[testState.signal] = pct;
  testGainPill.textContent = pct === 0 ? tr("Silencio", (config && config.language) || "en") : `${pct}%`;
  testState.gain = pct / 100;
  if (testState.target.kind !== "off") {
    await applyTestState();
  }
});

// Eventos Temas
[thAccent, thBg, thPanel, thBorder, thText, thWinOp, thPanOp, thGlow, thRadius].forEach((el) => {
  el.addEventListener("input", scheduleThemeSync);
});

resetThemeBtn.addEventListener("click", async () => {
  config = await invoke("reset_theme");
  renderAll();
});

document.querySelectorAll("#lang-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    config = await invoke("set_language", { language: btn.dataset.lang });
    renderAll();
    renderTestUI();
    renderV131UI();
  });
});

// Sincronizacion en vivo si cambias algo desde la mini-ventana de Waybar
if (window.__TAURI__ && window.__TAURI__.event) {
  window.__TAURI__.event.listen("config-updated", (ev) => {
    if (ev && ev.payload) {
      config = ev.payload;
      renderAll();
      renderTestUI();
      renderV131UI();
    }
  });
}

buildSliders();
buildPeqGrid();
buildSpeakersUI();
buildThemePresets();
invoke("get_config").then((initial) => {
  config = initial;
  renderAll();
  renderTestUI();
  renderV131UI();
});


// ===== v1.3.1 ARRANQUE AUTOMÁTICO + GESTOR MULTIMEDIA Y VISUALIZADOR CAVA =====
const toggleAutostartEl = document.getElementById("toggle-autostart");
const autostartPillEl = document.getElementById("autostart-pill");

const mediaArtWrap = document.getElementById("media-art-wrap");
const mediaArtImg = document.getElementById("media-art-img");
const mediaArtFallback = document.getElementById("media-art-fallback");
const mediaTitleEl = document.getElementById("media-title");
const mediaArtistEl = document.getElementById("media-artist");
const mediaPlayerPill = document.getElementById("media-player-pill");
const mediaStatusPill = document.getElementById("media-status-pill");
const mediaPrevBtn = document.getElementById("media-prev-btn");
const mediaPlayBtn = document.getElementById("media-play-btn");
const mediaNextBtn = document.getElementById("media-next-btn");
const mediaSeekSlider = document.getElementById("media-seek-slider");
const mediaTimeCur = document.getElementById("media-time-cur");
const mediaTimeTot = document.getElementById("media-time-tot");
const mediaMuteBtn = document.getElementById("media-mute-btn");
const mediaVolSlider = document.getElementById("media-vol-slider");
const mediaVolVal = document.getElementById("media-vol-val");
const mediaVisCanvas = document.getElementById("media-vis-canvas");

let mediaActiveTab = false;
let mediaPollTimer = null;
let mediaVolDebounce = null;
let mediaVolDragging = false;
let lastMediaState = null;
let mediaSeekDragging = false;
let mediaPosSec = 0;
let mediaDurSec = 0;
let mediaIsPlaying = false;
let mediaLastSyncMs = Date.now();
let mediaTickTimer = null;

function formatMediaTime(sec) {
  if (!Number.isFinite(sec) || sec < 0) return "0:00";
  const total = Math.floor(sec);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }
  return `${m}:${String(s).padStart(2, "0")}`;
}

const CAVA_BARS = 36;
let cavaTarget = new Array(CAVA_BARS).fill(0);
let cavaSmooth = new Array(CAVA_BARS).fill(0);
let cavaPeaks = new Array(CAVA_BARS).fill(0);
let visRafId = null;

function renderV131UI() {
  const lang = (config && config.language) || "en";
  const enabled = Boolean(config && config.autostart);
  if (toggleAutostartEl) toggleAutostartEl.checked = enabled;
  if (autostartPillEl) {
    autostartPillEl.textContent = tr(enabled ? "ACTIVADO" : "DESACTIVADO", lang);
  }
  if (lastMediaState) {
    renderMediaState(lastMediaState);
  }
}

if (toggleAutostartEl) {
  toggleAutostartEl.addEventListener("change", async () => {
    config = await invoke("set_autostart", { enabled: toggleAutostartEl.checked });
    renderV131UI();
  });
}

function renderMediaState(m) {
  if (!m) return;
  lastMediaState = m;
  const lang = (config && config.language) || "en";
  const isPlaying = m.status === "Playing";
  const isPaused = m.status === "Paused";

  if (mediaStatusPill) {
    const labelEs = !m.has_player
      ? "SIN REPRODUCTOR"
      : isPlaying
      ? "REPRODUCIENDO"
      : isPaused
      ? "PAUSADO"
      : "DETENIDO";
    mediaStatusPill.textContent = tr(labelEs, lang);
  }

  if (mediaPlayerPill) {
    mediaPlayerPill.textContent = m.player ? m.player.toUpperCase() : "MPRIS";
  }

  if (mediaTitleEl) {
    mediaTitleEl.textContent = m.title || tr("Sin reproducción activa", lang);
  }

  if (mediaArtistEl) {
    const sub = [m.artist, m.album].filter(Boolean).join(" · ");
    mediaArtistEl.textContent =
      sub || tr("Abre Spotify, YouTube o tu reproductor multimedia", lang);
  }

  if (mediaPlayBtn) {
    mediaPlayBtn.textContent = isPlaying ? "⏸" : "▶";
  }

  if (mediaArtWrap) {
    mediaArtWrap.classList.toggle("playing", isPlaying);
  }

  if (mediaArtImg && mediaArtFallback) {
    if (m.art_url) {
      if (mediaArtImg.src !== m.art_url) {
        mediaArtImg.src = m.art_url;
      }
      mediaArtImg.classList.remove("hidden");
      mediaArtFallback.classList.add("hidden");
    } else {
      mediaArtImg.classList.add("hidden");
      mediaArtFallback.classList.remove("hidden");
      coverColor = null;
      syncDynamicUiTint();
    }
    syncV140MediaMirror(m);
  }

  if (!mediaVolDragging && mediaVolSlider && mediaVolVal) {
    mediaVolSlider.value = String(m.volume ?? 100);
    mediaVolVal.textContent = `${m.volume ?? 100}%`;
  }

  mediaPosSec = Number(m.position) || 0;
  mediaDurSec = Number(m.duration) || 0;
  mediaIsPlaying = isPlaying;
  mediaLastSyncMs = Date.now();

  if (mediaSeekSlider && mediaTimeCur && mediaTimeTot && !mediaSeekDragging) {
    if (m.has_player && mediaDurSec > 0) {
      mediaSeekSlider.disabled = false;
      mediaSeekSlider.max = String(Math.floor(mediaDurSec));
      mediaSeekSlider.value = String(Math.min(Math.floor(mediaDurSec), Math.floor(mediaPosSec)));
      mediaTimeCur.textContent = formatMediaTime(mediaPosSec);
      mediaTimeTot.textContent = formatMediaTime(mediaDurSec);
    } else {
      mediaSeekSlider.disabled = true;
      mediaSeekSlider.max = "100";
      mediaSeekSlider.value = "0";
      mediaTimeCur.textContent = m.has_player ? formatMediaTime(mediaPosSec) : "0:00";
      mediaTimeTot.textContent = m.has_player && mediaPosSec > 0 ? "--:--" : "0:00";
    }
  }

  if (mediaMuteBtn) {
    const isMuted = Boolean(m.muted) || (m.volume ?? 100) === 0;
    mediaMuteBtn.textContent = isMuted ? "🔇" : (m.volume ?? 100) < 50 ? "🔉" : "🔊";
    mediaMuteBtn.classList.toggle("muted", isMuted);
  }
}

let mediaFetchInFlight = false;
async function refreshMediaState() {
  if (mediaFetchInFlight) return;
  mediaFetchInFlight = true;
  try {
    const m = await invoke("get_media_state");
    renderMediaState(m);
  } catch (_) {
  } finally {
    mediaFetchInFlight = false;
  }
}

// VIS_CUSTOM_ENGINE_V131
const VIS_STORAGE_KEY = "trex_cava_vis_v1";
const visStyleBtns = document.querySelectorAll("#vis-style-bar .vis-style-btn");
const visColorBtns = document.querySelectorAll("#vis-color-pills .vis-mini-btn");
const visSensSlider = document.getElementById("vis-sens-slider");
const visSensVal = document.getElementById("vis-sens-val");
const visSmoothSlider = document.getElementById("vis-smooth-slider");
const visSmoothVal = document.getElementById("vis-smooth-val");
const visPeaksCheck = document.getElementById("vis-peaks-check");

let visCfg = {
  style: "bars",
  colorMode: "theme",
  sensitivity: 1.0,
  smoothing: 55,
  peaks: true,
  dynamicUiTint: false,
};
let coverColor = null;

try {
  const saved = JSON.parse(localStorage.getItem(VIS_STORAGE_KEY) || "null");
  if (saved && typeof saved === "object") {
    visCfg = { ...visCfg, ...saved };
  }
} catch (_) {}

function saveVisCfg() {
  try {
    localStorage.setItem(VIS_STORAGE_KEY, JSON.stringify(visCfg));
  } catch (_) {}
}

function syncVisControlsUI() {
  visStyleBtns.forEach((b) =>
    b.classList.toggle("active", b.dataset.visStyle === visCfg.style)
  );
  visColorBtns.forEach((b) =>
    b.classList.toggle("active", b.dataset.visColor === visCfg.colorMode)
  );
  if (visSensSlider && visSensVal) {
    visSensSlider.value = String(Math.round(visCfg.sensitivity * 100));
    visSensVal.textContent = `${visCfg.sensitivity.toFixed(1)}x`;
  }
  if (visSmoothSlider && visSmoothVal) {
    visSmoothSlider.value = String(visCfg.smoothing);
    visSmoothVal.textContent = `${visCfg.smoothing}%`;
  }
  if (visPeaksCheck) {
    visPeaksCheck.checked = Boolean(visCfg.peaks);
  }
}

visStyleBtns.forEach((btn) => {
  btn.addEventListener("click", () => {
    visCfg.style = btn.dataset.visStyle || "bars";
    saveVisCfg();
    syncVisControlsUI();
  });
});

visColorBtns.forEach((btn) => {
  btn.addEventListener("click", () => {
    visCfg.colorMode = btn.dataset.visColor || "theme";
    saveVisCfg();
    syncVisControlsUI();
  });
});

if (visSensSlider) {
  visSensSlider.addEventListener("input", () => {
    visCfg.sensitivity = Math.max(0.5, Math.min(2.5, parseInt(visSensSlider.value, 10) / 100));
    if (visSensVal) visSensVal.textContent = `${visCfg.sensitivity.toFixed(1)}x`;
    saveVisCfg();
  });
}

if (visSmoothSlider) {
  visSmoothSlider.addEventListener("input", () => {
    visCfg.smoothing = Math.max(10, Math.min(90, parseInt(visSmoothSlider.value, 10)));
    if (visSmoothVal) visSmoothVal.textContent = `${visCfg.smoothing}%`;
    saveVisCfg();
  });
}

if (visPeaksCheck) {
  visPeaksCheck.addEventListener("change", () => {
    visCfg.peaks = visPeaksCheck.checked;
    saveVisCfg();
  });
}

syncVisControlsUI();

function parseRgbTriplet(str) {
  const parts = (str || "255, 30, 56").split(",").map((n) => parseInt(n.trim(), 10));
  if (parts.length === 3 && parts.every((n) => Number.isFinite(n))) return parts;
  return [255, 30, 56];
}

function getVisPalette(i, total, accent, accentRgb, glowAlpha) {
  const t = total > 1 ? i / (total - 1) : 0;
  if (visCfg.colorMode === "cover" && coverColor) {
    const [r1, g1, b1] = coverColor.rgbArr;
    const r2 = Math.min(255, Math.round(r1 * 0.72 + 72));
    const g2 = Math.min(255, Math.round(g1 * 0.72 + 72));
    const b2 = Math.min(255, Math.round(b1 * 0.72 + 72));
    const r = Math.round(r1 + (r2 - r1) * t);
    const g = Math.round(g1 + (g2 - g1) * t);
    const b = Math.round(b1 + (b2 - b1) * t);
    const rgb = `${r}, ${g}, ${b}`;
    return {
      top: `rgb(${rgb})`,
      mid: `rgba(${rgb}, 0.78)`,
      bottom: `rgba(${rgb}, 0.22)`,
      glow: `rgba(${rgb}, ${Math.min(0.88, glowAlpha + 0.28)})`,
      solid: `rgb(${rgb})`,
    };
  }
  if (visCfg.colorMode === "rainbow") {
    const hue = Math.round(t * 300);
    return {
      top: `hsl(${hue}, 96%, 62%)`,
      mid: `hsla(${hue}, 92%, 55%, 0.78)`,
      bottom: `hsla(${hue}, 92%, 45%, 0.22)`,
      glow: `hsla(${hue}, 96%, 60%, ${Math.min(0.85, glowAlpha + 0.25)})`,
      solid: `hsl(${hue}, 96%, 66%)`,
    };
  }
  if (visCfg.colorMode === "cyber") {
    const [r1, g1, b1] = parseRgbTriplet(accentRgb);
    const isRedWarm = r1 >= b1;
    const r2 = isRedWarm ? 0 : 255;
    const g2 = isRedWarm ? 229 : 46;
    const b2 = isRedWarm ? 255 : 158;
    const r = Math.round(r1 + (r2 - r1) * t);
    const g = Math.round(g1 + (g2 - g1) * t);
    const b = Math.round(b1 + (b2 - b1) * t);
    const rgb = `${r}, ${g}, ${b}`;
    return {
      top: `rgb(${rgb})`,
      mid: `rgba(${rgb}, 0.78)`,
      bottom: `rgba(${rgb}, 0.22)`,
      glow: `rgba(${rgb}, ${Math.min(0.85, glowAlpha + 0.25)})`,
      solid: `rgb(${rgb})`,
    };
  }
  return {
    top: accent,
    mid: `rgba(${accentRgb}, 0.78)`,
    bottom: `rgba(${accentRgb}, 0.22)`,
    glow: `rgba(${accentRgb}, ${Math.min(0.85, glowAlpha + 0.25)})`,
    solid: accent,
  };
}

function drawCavaVisualizer() {
  if (!mediaActiveTab || !mediaVisCanvas) {
    visRafId = null;
    return;
  }

  const rect = mediaVisCanvas.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  const targetW = Math.max(300, Math.floor(rect.width * dpr));
  const targetH = Math.max(140, Math.floor(rect.height * dpr));
  if (mediaVisCanvas.width !== targetW || mediaVisCanvas.height !== targetH) {
    mediaVisCanvas.width = targetW;
    mediaVisCanvas.height = targetH;
  }

  const ctx = mediaVisCanvas.getContext("2d");
  const w = mediaVisCanvas.width;
  const h = mediaVisCanvas.height;
  ctx.clearRect(0, 0, w, h);

  const cs = getComputedStyle(document.documentElement);
  const accent = cs.getPropertyValue("--accent").trim() || "#ff1e38";
  const accentRgb = cs.getPropertyValue("--accent-rgb").trim() || "255, 30, 56";
  const glowAlpha = parseFloat(cs.getPropertyValue("--glow-alpha")) || 0.32;

  const lerp = 0.62 - (visCfg.smoothing / 100) * 0.48;
  for (let i = 0; i < CAVA_BARS; i++) {
    const rawVal = Math.min(100, (cavaTarget[i] || 0) * visCfg.sensitivity);
    cavaSmooth[i] += (rawVal - cavaSmooth[i]) * lerp;
    if (cavaSmooth[i] < 0.2) cavaSmooth[i] = 0;
    if (cavaSmooth[i] > cavaPeaks[i]) {
      cavaPeaks[i] = cavaSmooth[i];
    } else {
      cavaPeaks[i] = Math.max(0, cavaPeaks[i] - 0.85);
    }
  }

  const padX = 10 * dpr;
  const baseY = h - 10 * dpr;
  const maxBarH = h - 26 * dpr;
  const usableW = w - padX * 2;
  const step = usableW / CAVA_BARS;
  const barW = Math.max(4 * dpr, step * 0.62);
  const radius = Math.min(barW / 2, 6 * dpr);

  if (visCfg.style === "bars") {
    ctx.fillStyle = `rgba(${accentRgb}, 0.2)`;
    ctx.fillRect(padX, baseY + 2 * dpr, usableW, 1.5 * dpr);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, cavaSmooth[i] / 100);
      const barH = Math.max(3 * dpr, norm * maxBarH);
      const x = padX + i * step + (step - barW) / 2;
      const y = baseY - barH;

      const grad = ctx.createLinearGradient(0, baseY, 0, y);
      grad.addColorStop(0, pal.bottom);
      grad.addColorStop(0.55, pal.mid);
      grad.addColorStop(1, pal.top);

      ctx.save();
      ctx.shadowColor = pal.glow;
      ctx.shadowBlur = (7 + norm * 14) * dpr;
      ctx.fillStyle = grad;
      ctx.beginPath();
      ctx.moveTo(x, baseY);
      ctx.lineTo(x, y + radius);
      ctx.quadraticCurveTo(x, y, x + radius, y);
      ctx.lineTo(x + barW - radius, y);
      ctx.quadraticCurveTo(x + barW, y, x + barW, y + radius);
      ctx.lineTo(x + barW, baseY);
      ctx.closePath();
      ctx.fill();
      ctx.restore();

      if (visCfg.peaks && cavaPeaks[i] > 4) {
        const peakY = baseY - Math.min(1, cavaPeaks[i] / 100) * maxBarH - 3 * dpr;
        ctx.fillStyle = pal.solid;
        ctx.fillRect(x, peakY, barW, 2.2 * dpr);
      }
    }
  } else if (visCfg.style === "mirror") {
    const midY = h / 2;
    const halfMax = h * 0.42;

    ctx.fillStyle = `rgba(${accentRgb}, 0.22)`;
    ctx.fillRect(padX, midY - 0.75 * dpr, usableW, 1.5 * dpr);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, cavaSmooth[i] / 100);
      const halfH = Math.max(2.5 * dpr, norm * halfMax);
      const x = padX + i * step + (step - barW) / 2;

      const grad = ctx.createLinearGradient(0, midY - halfH, 0, midY + halfH);
      grad.addColorStop(0, pal.top);
      grad.addColorStop(0.5, pal.mid);
      grad.addColorStop(1, pal.top);

      ctx.save();
      ctx.shadowColor = pal.glow;
      ctx.shadowBlur = (6 + norm * 14) * dpr;
      ctx.fillStyle = grad;
      const topY = midY - halfH;
      const totalH = halfH * 2;
      const r = Math.min(barW / 2, totalH / 2, 6 * dpr);
      ctx.beginPath();
      ctx.roundRect(x, topY, barW, totalH, r);
      ctx.fill();
      ctx.restore();

      if (visCfg.peaks && cavaPeaks[i] > 5) {
        const pOff = Math.min(1, cavaPeaks[i] / 100) * halfMax + 3 * dpr;
        ctx.fillStyle = pal.solid;
        ctx.fillRect(x, midY - pOff, barW, 2 * dpr);
        ctx.fillRect(x, midY + pOff - 2 * dpr, barW, 2 * dpr);
      }
    }
  } else if (visCfg.style === "wave") {
    const pts = [];
    for (let i = 0; i < CAVA_BARS; i++) {
      const x = padX + (i / (CAVA_BARS - 1)) * usableW;
      const norm = Math.min(1, cavaSmooth[i] / 100);
      const y = baseY - Math.max(2 * dpr, norm * maxBarH);
      pts.push({ x, y, norm });
    }

    const strokeGrad = ctx.createLinearGradient(padX, 0, padX + usableW, 0);
    const fillGrad = ctx.createLinearGradient(0, baseY - maxBarH, 0, baseY);
    if (visCfg.colorMode === "rainbow") {
      strokeGrad.addColorStop(0, "hsl(0, 96%, 62%)");
      strokeGrad.addColorStop(0.35, "hsl(110, 95%, 58%)");
      strokeGrad.addColorStop(0.7, "hsl(210, 96%, 62%)");
      strokeGrad.addColorStop(1, "hsl(300, 96%, 62%)");
      fillGrad.addColorStop(0, "rgba(255, 255, 255, 0.25)");
      fillGrad.addColorStop(1, "rgba(255, 255, 255, 0.02)");
    } else {
      const palA = getVisPalette(0, CAVA_BARS, accent, accentRgb, glowAlpha);
      const palB = getVisPalette(CAVA_BARS - 1, CAVA_BARS, accent, accentRgb, glowAlpha);
      strokeGrad.addColorStop(0, palA.top);
      strokeGrad.addColorStop(1, palB.top);
      fillGrad.addColorStop(0, palA.mid);
      fillGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
    }

    ctx.beginPath();
    ctx.moveTo(pts[0].x, baseY);
    ctx.lineTo(pts[0].x, pts[0].y);
    for (let i = 0; i < pts.length - 1; i++) {
      const mx = (pts[i].x + pts[i + 1].x) / 2;
      const my = (pts[i].y + pts[i + 1].y) / 2;
      ctx.quadraticCurveTo(pts[i].x, pts[i].y, mx, my);
    }
    const last = pts[pts.length - 1];
    ctx.lineTo(last.x, last.y);
    ctx.lineTo(last.x, baseY);
    ctx.closePath();
    ctx.fillStyle = fillGrad;
    ctx.fill();

    ctx.save();
    ctx.beginPath();
    ctx.moveTo(pts[0].x, pts[0].y);
    for (let i = 0; i < pts.length - 1; i++) {
      const mx = (pts[i].x + pts[i + 1].x) / 2;
      const my = (pts[i].y + pts[i + 1].y) / 2;
      ctx.quadraticCurveTo(pts[i].x, pts[i].y, mx, my);
    }
    ctx.lineTo(last.x, last.y);
    ctx.strokeStyle = strokeGrad;
    ctx.lineWidth = 2.8 * dpr;
    ctx.shadowColor = `rgba(${accentRgb}, ${Math.min(0.9, glowAlpha + 0.3)})`;
    ctx.shadowBlur = 14 * dpr;
    ctx.stroke();
    ctx.restore();

    if (visCfg.peaks) {
      for (let i = 0; i < CAVA_BARS; i++) {
        if (cavaPeaks[i] < 6) continue;
        const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
        const py = baseY - Math.min(1, cavaPeaks[i] / 100) * maxBarH;
        ctx.fillStyle = pal.solid;
        ctx.beginPath();
        ctx.arc(pts[i].x, py, 2.3 * dpr, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  } else if (visCfg.style === "led") {
    const segments = 14;
    const segStep = maxBarH / segments;
    const segH = Math.max(2 * dpr, segStep * 0.66);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, cavaSmooth[i] / 100);
      const lit = Math.round(norm * segments);
      const x = padX + i * step + (step - barW) / 2;

      for (let s = 0; s < segments; s++) {
        const y = baseY - (s + 1) * segStep + (segStep - segH);
        if (s < lit) {
          ctx.save();
          ctx.globalAlpha = 0.42 + (s / segments) * 0.58;
          ctx.fillStyle = pal.top;
          if (s >= lit - 2) {
            ctx.shadowColor = pal.glow;
            ctx.shadowBlur = 9 * dpr;
          }
          ctx.beginPath();
          ctx.roundRect(x, y, barW, segH, 2 * dpr);
          ctx.fill();
          ctx.restore();
        } else {
          ctx.fillStyle = `rgba(${accentRgb}, 0.08)`;
          ctx.beginPath();
          ctx.roundRect(x, y, barW, segH, 2 * dpr);
          ctx.fill();
        }
      }

      if (visCfg.peaks && cavaPeaks[i] > 5) {
        const peakSeg = Math.min(segments - 1, Math.floor((cavaPeaks[i] / 100) * segments));
        const py = baseY - (peakSeg + 1) * segStep + (segStep - segH);
        ctx.fillStyle = pal.solid;
        ctx.beginPath();
        ctx.roundRect(x, py, barW, segH, 2 * dpr);
        ctx.fill();
      }
    }
  } else if (visCfg.style === "radial") {
    const cx = w / 2;
    const cy = h / 2;
    const minDim = Math.min(w, h);
    let bassAvg = 0;
    for (let b = 0; b < 6; b++) bassAvg += cavaSmooth[b] || 0;
    const bassNorm = Math.min(1, bassAvg / 600);

    const baseR = minDim * 0.22 + bassNorm * 7 * dpr;
    const maxLen = minDim * 0.24;

    // Halo central reactivo a graves
    const coreGrad = ctx.createRadialGradient(cx, cy, baseR * 0.15, cx, cy, baseR * 1.15);
    coreGrad.addColorStop(0, `rgba(${accentRgb}, ${0.18 + bassNorm * 0.28})`);
    coreGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
    ctx.fillStyle = coreGrad;
    ctx.beginPath();
    ctx.arc(cx, cy, baseR * 1.15, 0, Math.PI * 2);
    ctx.fill();

    ctx.strokeStyle = `rgba(${accentRgb}, 0.45)`;
    ctx.lineWidth = 1.6 * dpr;
    ctx.beginPath();
    ctx.arc(cx, cy, baseR, 0, Math.PI * 2);
    ctx.stroke();

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const ang = (i / CAVA_BARS) * Math.PI * 2 - Math.PI / 2;
      const norm = Math.min(1, cavaSmooth[i] / 100);
      const len = Math.max(4 * dpr, norm * maxLen);

      const x1 = cx + Math.cos(ang) * (baseR + 3 * dpr);
      const y1 = cy + Math.sin(ang) * (baseR + 3 * dpr);
      const x2 = cx + Math.cos(ang) * (baseR + 3 * dpr + len);
      const y2 = cy + Math.sin(ang) * (baseR + 3 * dpr + len);

      ctx.save();
      ctx.strokeStyle = pal.top;
      ctx.lineWidth = Math.max(3 * dpr, (minDim * 0.018));
      ctx.lineCap = "round";
      ctx.shadowColor = pal.glow;
      ctx.shadowBlur = (6 + norm * 12) * dpr;
      ctx.beginPath();
      ctx.moveTo(x1, y1);
      ctx.lineTo(x2, y2);
      ctx.stroke();
      ctx.restore();

      if (visCfg.peaks && cavaPeaks[i] > 5) {
        const pLen = Math.min(1, cavaPeaks[i] / 100) * maxLen + 7 * dpr;
        const px = cx + Math.cos(ang) * (baseR + 3 * dpr + pLen);
        const py = cy + Math.sin(ang) * (baseR + 3 * dpr + pLen);
        ctx.fillStyle = pal.solid;
        ctx.beginPath();
        ctx.arc(px, py, 2.2 * dpr, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  } else if (visCfg.style === "dots") {
    ctx.fillStyle = `rgba(${accentRgb}, 0.16)`;
    ctx.fillRect(padX, baseY + 2 * dpr, usableW, 1.5 * dpr);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, cavaSmooth[i] / 100);
      const barH = Math.max(4 * dpr, norm * maxBarH);
      const cx = padX + i * step + step / 2;
      const y = baseY - barH;

      // Tallo sutil
      ctx.strokeStyle = pal.bottom;
      ctx.lineWidth = 1.6 * dpr;
      ctx.beginPath();
      ctx.moveTo(cx, baseY);
      ctx.lineTo(cx, y);
      ctx.stroke();

      // Orbe neón principal
      ctx.save();
      ctx.fillStyle = pal.top;
      ctx.shadowColor = pal.glow;
      ctx.shadowBlur = (10 + norm * 14) * dpr;
      ctx.beginPath();
      ctx.arc(cx, y, (3.6 + norm * 2.8) * dpr, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();

      if (visCfg.peaks && cavaPeaks[i] > 6) {
        const py = baseY - Math.min(1, cavaPeaks[i] / 100) * maxBarH - 6 * dpr;
        ctx.strokeStyle = pal.solid;
        ctx.lineWidth = 1.4 * dpr;
        ctx.beginPath();
        ctx.arc(cx, py, 2.6 * dpr, 0, Math.PI * 2);
        ctx.stroke();
      }
    }
  }

  visRafId = requestAnimationFrame(drawCavaVisualizer);
}

function onMediaTabToggle(active) {
  mediaActiveTab = active;
  if (active) {
    refreshMediaState();
    refreshAudioOutputs();
    invoke("set_visualizer_active", { active: true }).catch(() => {});
    if (!mediaPollTimer) {
      mediaPollTimer = setInterval(refreshMediaState, 1500);
    }
    if (!mediaTickTimer) {
      mediaTickTimer = setInterval(() => {
        if (!mediaActiveTab || !mediaIsPlaying || mediaSeekDragging || mediaDurSec <= 0) return;
        const elapsed = (Date.now() - mediaLastSyncMs) / 1000;
        const cur = Math.min(mediaDurSec, mediaPosSec + elapsed);
        if (mediaSeekSlider) mediaSeekSlider.value = String(Math.floor(cur));
        if (mediaTimeCur) mediaTimeCur.textContent = formatMediaTime(cur);
      }, 250);
    }
    if (!visRafId) {
      visRafId = requestAnimationFrame(drawCavaVisualizer);
    }
  } else {
    invoke("set_visualizer_active", { active: false }).catch(() => {});
    if (mediaPollTimer) {
      clearInterval(mediaPollTimer);
      mediaPollTimer = null;
    }
    if (mediaTickTimer) {
      clearInterval(mediaTickTimer);
      mediaTickTimer = null;
    }
    if (visRafId) {
      cancelAnimationFrame(visRafId);
      visRafId = null;
    }
    cavaTarget.fill(0);
  }
}

document.addEventListener("visibilitychange", () => {
  if (document.hidden && mediaActiveTab) {
    invoke("set_visualizer_active", { active: false }).catch(() => {});
  } else if (!document.hidden && mediaActiveTab) {
    refreshMediaState();
    invoke("set_visualizer_active", { active: true }).catch(() => {});
  }
});

if (mediaPrevBtn) {
  mediaPrevBtn.addEventListener("click", async () => {
    renderMediaState(await invoke("media_control", { action: "previous" }));
  });
}
if (mediaPlayBtn) {
  mediaPlayBtn.addEventListener("click", async () => {
    renderMediaState(await invoke("media_control", { action: "play-pause" }));
  });
}
if (mediaNextBtn) {
  mediaNextBtn.addEventListener("click", async () => {
    renderMediaState(await invoke("media_control", { action: "next" }));
  });
}
if (mediaMuteBtn) {
  mediaMuteBtn.addEventListener("click", async () => {
    renderMediaState(await invoke("toggle_system_mute"));
  });
}
if (mediaVolSlider) {
  mediaVolSlider.addEventListener("pointerdown", () => {
    mediaVolDragging = true;
  });
  window.addEventListener("pointerup", () => {
    mediaVolDragging = false;
  });
  mediaVolSlider.addEventListener("input", () => {
    const pct = parseInt(mediaVolSlider.value, 10);
    if (mediaVolVal) mediaVolVal.textContent = `${pct}%`;
    clearTimeout(mediaVolDebounce);
    mediaVolDebounce = setTimeout(async () => {
      try {
        renderMediaState(await invoke("set_system_volume", { percent: pct }));
      } catch (_) {}
    }, 55);
  });
}

if (window.__TAURI__ && window.__TAURI__.event) {
  window.__TAURI__.event.listen("cava-frame", (ev) => {
    if (!mediaActiveTab || !Array.isArray(ev.payload)) return;
    const arr = ev.payload;
    for (let i = 0; i < CAVA_BARS; i++) {
      cavaTarget[i] = arr[i] ?? 0;
    }
  });
}

if (mediaSeekSlider) {
  mediaSeekSlider.addEventListener("pointerdown", () => {
    mediaSeekDragging = true;
  });
  window.addEventListener("pointerup", () => {
    mediaSeekDragging = false;
  });
  mediaSeekSlider.addEventListener("input", () => {
    const val = parseFloat(mediaSeekSlider.value) || 0;
    if (mediaTimeCur) mediaTimeCur.textContent = formatMediaTime(val);
  });
  mediaSeekSlider.addEventListener("change", async () => {
    const val = parseFloat(mediaSeekSlider.value) || 0;
    mediaSeekDragging = false;
    mediaPosSec = val;
    mediaLastSyncMs = Date.now();
    try {
      renderMediaState(await invoke("media_seek", { seconds: val }));
    } catch (_) {}
  });
}


// ===== MEDIA_AND_EQ_CONTROLS =====
const clipMeterEl = document.getElementById("clip-meter");
const clipLabelEl = document.getElementById("clip-label");
const mediaPlayerSelect = document.getElementById("media-player-select");
const audioOutputSelect = document.getElementById("audio-output-select");
const refreshAudioOutBtn = document.getElementById("refresh-audio-out-btn");
const visDynUiCheck = document.getElementById("vis-dyn-ui-check");
const visFocusBtn = document.getElementById("vis-focus-btn");
const focusHudEl = document.getElementById("focus-hud");
const focusArtImg = document.getElementById("focus-art-img");
const focusArtFallback = document.getElementById("focus-art-fallback");
const focusTitleEl = document.getElementById("focus-title");
const focusArtistEl = document.getElementById("focus-artist");
const focusPrevBtn = document.getElementById("focus-prev-btn");
const focusPlayBtn = document.getElementById("focus-play-btn");
const focusNextBtn = document.getElementById("focus-next-btn");
const focusExitBtn = document.getElementById("focus-exit-btn");
const importAutoeqBtn = document.getElementById("import-autoeq-btn");
const autoeqFileInput = document.getElementById("autoeq-file-input");

function showToast(msg) {
  const old = document.querySelector(".autoeq-toast");
  if (old) old.remove();
  const el = document.createElement("div");
  el.className = "autoeq-toast";
  el.textContent = msg;
  document.body.appendChild(el);
  setTimeout(() => el.remove(), 3400);
}

// 1) Color dinamico de caratula + Tinte UI
function rgbToHex(r, g, b) {
  return "#" + [r, g, b].map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, "0")).join("");
}

function extractCoverColor(img) {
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
    coverColor = {
      rgbArr: arr,
      rgb: arr.join(", "),
      hex: rgbToHex(arr[0], arr[1], arr[2]),
    };
    syncDynamicUiTint();
  } catch (_) {
    coverColor = null;
  }
}

const dynThemePill = document.getElementById("dyn-theme-pill");
const dynThemeSwatch = document.getElementById("dyn-theme-swatch");
let lastCoverArtUrl = "";

function loadCoverColorFromUrl(url) {
  if (!url) {
    if (!lastCoverArtUrl && !coverColor) return;
    lastCoverArtUrl = "";
    coverColor = null;
    syncDynamicUiTint();
    return;
  }
  if (url === lastCoverArtUrl && coverColor) return;
  lastCoverArtUrl = url;
  const probe = new Image();
  probe.onload = () => extractCoverColor(probe);
  probe.src = url;
}

function applyDynamicTintOverlay() {
  const lang = (config && config.language) || "en";
  const active = Boolean(visCfg.dynamicUiTint);
  if (visDynUiCheck) visDynUiCheck.checked = active;
  if (dynThemePill) dynThemePill.textContent = tr(active ? "ACTIVADO" : "DESACTIVADO", lang);
  if (dynThemeSwatch) {
    if (coverColor) {
      dynThemeSwatch.style.background = coverColor.hex;
      dynThemeSwatch.style.boxShadow = "0 0 10px rgba(" + coverColor.rgb + ", 0.75)";
    } else {
      dynThemeSwatch.style.background = "";
      dynThemeSwatch.style.boxShadow = "";
    }
  }
  if (active && coverColor) {
    const root = document.documentElement;
    const [r, g, b] = coverColor.rgbArr;
    const br = Math.max(18, Math.round(r * 0.34));
    const bg = Math.max(18, Math.round(g * 0.34));
    const bb = Math.max(18, Math.round(b * 0.34));
    const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    root.style.setProperty("--accent", coverColor.hex);
    root.style.setProperty("--accent-rgb", coverColor.rgb);
    root.style.setProperty("--border", rgbToHex(br, bg, bb));
    root.style.setProperty("--border-rgb", br + ", " + bg + ", " + bb);
    root.style.setProperty("--on-accent", lum > 0.62 ? "#07070a" : "#ffffff");
  }
}

function syncDynamicUiTint() {
  if (visCfg.dynamicUiTint) {
    applyDynamicTintOverlay();
  } else {
    if (config && config.theme) applyTheme(config.theme);
    applyDynamicTintOverlay();
  }
}

if (visDynUiCheck) {
  visDynUiCheck.checked = Boolean(visCfg.dynamicUiTint);
  visDynUiCheck.addEventListener("change", () => {
    visCfg.dynamicUiTint = visDynUiCheck.checked;
    saveVisCfg();
    syncDynamicUiTint();
    if (visCfg.dynamicUiTint) refreshMediaState();
  });
}

const themePresetsGridEl = document.getElementById("theme-presets-grid");
if (themePresetsGridEl) {
  themePresetsGridEl.addEventListener("click", (ev) => {
    if (ev.target && ev.target.closest("button") && visCfg.dynamicUiTint) {
      visCfg.dynamicUiTint = false;
      saveVisCfg();
      applyDynamicTintOverlay();
    }
  });
}
if (typeof resetThemeBtn !== "undefined" && resetThemeBtn) {
  resetThemeBtn.addEventListener("click", () => {
    if (visCfg.dynamicUiTint) {
      visCfg.dynamicUiTint = false;
      saveVisCfg();
      applyDynamicTintOverlay();
    }
  });
}

setInterval(() => {
  if (visCfg.dynamicUiTint && !mediaActiveTab && !document.hidden) {
    refreshMediaState();
  }
}, 3000);

applyDynamicTintOverlay();
if (visCfg.dynamicUiTint) {
  setTimeout(refreshMediaState, 500);
}

// 2) Selector de reproductor MPRIS + espejo de HUD en Modo Enfoque
function syncV140MediaMirror(m) {
  loadCoverColorFromUrl(m.art_url || "");
  const lang = (config && config.language) || "en";
  if (mediaPlayerSelect) {
    const players = Array.isArray(m.players) ? m.players : [];
    const wantedVal = m.selected_player || "";
    const sig = players.join("|") + "::" + wantedVal + "::" + lang;
    if (mediaPlayerSelect.dataset.sig !== sig) {
      mediaPlayerSelect.dataset.sig = sig;
      mediaPlayerSelect.innerHTML = "";
      const autoOpt = document.createElement("option");
      autoOpt.value = "";
      autoOpt.textContent = tr("Automático", lang) + (m.player && !wantedVal ? ` (${m.player})` : "");
      mediaPlayerSelect.appendChild(autoOpt);

      players.forEach((pl) => {
        const opt = document.createElement("option");
        opt.value = pl;
        opt.textContent = pl;
        mediaPlayerSelect.appendChild(opt);
      });
      mediaPlayerSelect.value = wantedVal;
    }
  }

  if (focusTitleEl) {
    focusTitleEl.textContent = m.title || tr("Sin reproducción activa", lang);
  }
  if (focusArtistEl) {
    const sub = [m.artist, m.album].filter(Boolean).join(" · ");
    focusArtistEl.textContent = sub || (m.player ? m.player.toUpperCase() : "T-REX AUDIO SPATIAL");
  }
  if (focusPlayBtn) {
    focusPlayBtn.textContent = m.status === "Playing" ? "⏸" : "▶";
  }
  if (focusArtImg && focusArtFallback) {
    if (m.art_url) {
      if (focusArtImg.src !== m.art_url) focusArtImg.src = m.art_url;
      focusArtImg.classList.remove("hidden");
      focusArtFallback.classList.add("hidden");
    } else {
      focusArtImg.classList.add("hidden");
      focusArtFallback.classList.remove("hidden");
    }
  }
}

if (mediaPlayerSelect) {
  mediaPlayerSelect.addEventListener("change", async () => {
    try {
      const m = await invoke("set_media_player", { player: mediaPlayerSelect.value });
      renderMediaState(m);
    } catch (_) {}
  });
}

// 3) Selector de salida fisica de audio (PipeWire/pactl)
async function refreshAudioOutputs() {
  if (!audioOutputSelect) return;
  try {
    const res = await invoke("list_audio_outputs");
    const outputs = Array.isArray(res.outputs) ? res.outputs : [];
    audioOutputSelect.innerHTML = "";
    if (!outputs.length) {
      const opt = document.createElement("option");
      opt.value = "";
      opt.textContent = "Sin salidas detectadas";
      audioOutputSelect.appendChild(opt);
      return;
    }
    outputs.forEach((dev) => {
      const opt = document.createElement("option");
      opt.value = dev.name;
      opt.textContent = dev.description || dev.name;
      audioOutputSelect.appendChild(opt);
    });
    if (res.active) {
      audioOutputSelect.value = res.active;
    }
  } catch (_) {}
}

if (audioOutputSelect) {
  audioOutputSelect.addEventListener("change", async () => {
    if (!audioOutputSelect.value) return;
    try {
      const res = await invoke("set_audio_output", { sinkName: audioOutputSelect.value });
      if (res && res.active) audioOutputSelect.value = res.active;
      const label = audioOutputSelect.options[audioOutputSelect.selectedIndex]?.textContent || res.active;
      showToast(`Salida: ${label}`);
    } catch (_) {}
  });
}

if (refreshAudioOutBtn) {
  refreshAudioOutBtn.addEventListener("click", () => {
    refreshAudioOutputs();
    refreshMediaState();
  });
}

// 4) Modo Enfoque / Ambiente
function setFocusMode(enabled) {
  document.body.classList.toggle("focus-mode", enabled);
  if (focusHudEl) focusHudEl.classList.toggle("hidden", !enabled);
  if (enabled && !mediaActiveTab) {
  const mediaBtn = document.querySelector('#tabs-nav .tab-btn[data-tab="media"]');
    if (mediaBtn) mediaBtn.click();
  }
}

if (visFocusBtn) {
  visFocusBtn.addEventListener("click", () => {
    setFocusMode(!document.body.classList.contains("focus-mode"));
  });
}
if (focusExitBtn) {
  focusExitBtn.addEventListener("click", () => setFocusMode(false));
}
if (focusPrevBtn) {
  focusPrevBtn.addEventListener("click", async () => {
    renderMediaState(await invoke("media_control", { action: "previous" }));
  });
}
if (focusPlayBtn) {
  focusPlayBtn.addEventListener("click", async () => {
    renderMediaState(await invoke("media_control", { action: "play-pause" }));
  });
}
if (focusNextBtn) {
  focusNextBtn.addEventListener("click", async () => {
    renderMediaState(await invoke("media_control", { action: "next" }));
  });
}
window.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && document.body.classList.contains("focus-mode")) {
    setFocusMode(false);
  }
});

// 5) Importador AutoEQ (.txt de Equalizer APO / squig.link)
function parseAutoEqText(raw) {
  const lines = (raw || "").split(String.fromCharCode(10));
  let preampDb = null;
  const bands = [];

  for (const rawLine of lines) {
    const line = rawLine.trim();
    if (!line || line.startsWith("#")) continue;

    if (line.toLowerCase().startsWith("preamp:")) {
      const parts = line.split(":");
      if (parts[1]) {
        const val = parseFloat(parts[1].trim());
        if (Number.isFinite(val)) preampDb = val;
      }
      continue;
    }

    if (!line.toLowerCase().startsWith("filter")) continue;
    const colonIdx = line.indexOf(":");
    if (colonIdx === -1) continue;
    const body = line.slice(colonIdx + 1).trim();
    const tokens = body.split(/[ 	]+/);
    if (tokens.length < 4) continue;

    const stateTok = tokens[0].toUpperCase();
    const enabled = stateTok !== "OFF";
    const typeTok = tokens[1].toUpperCase();

    let filterType = "peaking";
    if (typeTok === "LSC" || typeTok === "LS" || typeTok === "LSQ") filterType = "lowshelf";
    else if (typeTok === "HSC" || typeTok === "HS" || typeTok === "HSQ") filterType = "highshelf";
    else if (typeTok === "LP" || typeTok === "LPQ") filterType = "lowpass";
    else if (typeTok === "HP" || typeTok === "HPQ") filterType = "highpass";
    else if (typeTok === "PK" || typeTok === "PEQ") filterType = "peaking";
    else continue;

    let freq = NaN;
    let gain = 0.0;
    let q = 1.41;

    for (let i = 2; i < tokens.length; i++) {
      const tok = tokens[i].toUpperCase();
      if (tok === "FC" && i + 1 < tokens.length) {
        freq = parseFloat(tokens[i + 1]);
      } else if (tok === "GAIN" && i + 1 < tokens.length) {
        gain = parseFloat(tokens[i + 1]);
      } else if (tok === "Q" && i + 1 < tokens.length) {
        q = parseFloat(tokens[i + 1]);
      }
    }

    if (!Number.isFinite(freq)) continue;
    if (!Number.isFinite(gain)) gain = 0.0;
    if (!Number.isFinite(q) || q <= 0) q = 1.41;

    bands.push({
      freq: Math.max(20, Math.min(20000, freq)),
      gain_db: Math.max(-24, Math.min(24, gain)),
      q: Math.max(0.1, Math.min(20, q)),
      filter_type: filterType,
      enabled,
    });

    if (bands.length >= 32) break;
  }

  return { bands, preampDb };
}

if (importAutoeqBtn && autoeqFileInput) {
  importAutoeqBtn.addEventListener("click", () => {
    autoeqFileInput.value = "";
    autoeqFileInput.click();
  });

  autoeqFileInput.addEventListener("change", async () => {
    const file = autoeqFileInput.files && autoeqFileInput.files[0];
    if (!file) return;
    try {
      const text = await file.text();
      const parsed = parseAutoEqText(text);
      if (!parsed.bands.length) {
        showToast("No se encontraron filtros válidos en el archivo AutoEQ.");
        return;
      }
      config = await invoke("set_eq_mode", { mode: "parametric" });
      config = await invoke("set_parametric_bands", { bands: parsed.bands });
      if (typeof selectedPeqIdx !== "undefined") selectedPeqIdx = 0;
      renderAll();
      const preMsg = parsed.preampDb !== null ? ` · Preamp ref: ${parsed.preampDb.toFixed(1)} dB` : "";
      showToast(`AutoEQ importado: ${parsed.bands.length} bandas${preMsg}`);
    } catch (err) {
      showToast("Error al importar archivo AutoEQ.");
    }
  });
}

// 6) Indicador de Clipping en vivo
let clipHoldUntil = 0;
if (clipMeterEl) {
  clipMeterEl.addEventListener("click", () => {
    clipHoldUntil = 0;
    clipMeterEl.classList.remove("clipping", "hot");
    if (clipLabelEl) clipLabelEl.textContent = "OK";
  });
}

setInterval(async () => {
  if (document.hidden || !clipMeterEl || !clipLabelEl) return;
  try {
    const m = await invoke("get_audio_meter");
    const now = Date.now();
    if (m.clipped) {
      clipHoldUntil = now + 1800;
    }
    const isClipping = now < clipHoldUntil;
    const isHot = !isClipping && m.peak_db > -2.0;
    clipMeterEl.classList.toggle("clipping", isClipping);
    clipMeterEl.classList.toggle("hot", isHot);

    if (isClipping) {
      clipLabelEl.textContent = "CLIP!";
    } else if (m.peak_db <= -60) {
      clipLabelEl.textContent = "OK";
    } else {
      clipLabelEl.textContent = `${m.peak_db.toFixed(0)} dB`;
    }
  } catch (_) {}
}, 180);
