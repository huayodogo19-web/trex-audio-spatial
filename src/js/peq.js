import { addPeqBtn, autoeqFileInput, copy10Btn, eqGradBot, eqGradTop, importAutoeqBtn, peqArea, peqChips, peqCountPill, peqCurve, peqDeleteBtn, peqEnabled, peqFreq, peqFreqVal, peqGain, peqGainVal, peqGradBot, peqGradTop, peqGrid, peqNodes, peqQ, peqQVal, peqSvg, peqType, resetPeqBtn } from "./dom.js";
import { renderAll, renderMeta } from "./render.js";
import { FREQ_VALUES, appState, formatDb, invoke, showToast } from "./state.js";

let draggingPeqIdx = -1;

let peqSyncTimer = null;

export function formatHz(f) {
  return f >= 1000 ? `${(f / 1000).toFixed(2)} kHz` : `${Math.round(f)} Hz`;
}

export function freqToX(freq) {
  const f = Math.min(20000, Math.max(20, freq));
  return (Math.log10(f / 20) / Math.log10(1000)) * 1000;
}

export function xToFreq(x) {
  const t = Math.min(1, Math.max(0, x / 1000));
  return 20 * Math.pow(1000, t);
}

export function gainToY(db) {
  const clamped = Math.min(18, Math.max(-18, db));
  return 110 - (clamped / 18) * 94;
}

export function yToGain(y) {
  const g = ((110 - y) / 94) * 18;
  return Math.round(Math.min(18, Math.max(-18, g)) * 5) / 5;
}

export function freqToSlider(f) {
  return Math.round((Math.log10(Math.max(20, f) / 20) / Math.log10(1000)) * 1000);
}

export function sliderToFreq(v) {
  return Math.round(20 * Math.pow(1000, v / 1000));
}

export function calcBiquadCoeffs(band, fs = 48000) {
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

export function evalMagDb(c, freq, fs = 48000) {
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

export function syncSvgAccent(accent) {
  const color = accent || "#ff1e38";
  if (eqGradTop) eqGradTop.setAttribute("stop-color", color);
  if (eqGradBot) eqGradBot.setAttribute("stop-color", color);
  if (peqGradTop) peqGradTop.setAttribute("stop-color", color);
  if (peqGradBot) peqGradBot.setAttribute("stop-color", color);
}

export function buildPeqGrid() {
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

export function renderPeqGraph() {
  if (!appState.config) return;
  const bands = appState.config.active.parametric_bands || [];
  const accent = (appState.config.theme && appState.config.theme.accent) || "#ff1e38";
  const lang = (appState.config && appState.config.language) || "en";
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
      const sel = i === appState.selectedPeqIdx;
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
    if (i === appState.selectedPeqIdx) btn.classList.add("selected");
    if (!b.enabled) btn.classList.add("disabled");
    btn.textContent = `#${i + 1} · ${formatHz(b.freq)} (${formatDb(b.gain_db)} dB)`;
    btn.addEventListener("click", () => {
      appState.selectedPeqIdx = i;
      renderPeqGraph();
      renderPeqInspector();
    });
    peqChips.appendChild(btn);
  });
}

export function renderPeqInspector() {
  if (!appState.config) return;
  const bands = appState.config.active.parametric_bands || [];
  if (bands.length === 0) {
    peqFreqVal.textContent = "-";
    peqGainVal.textContent = "-";
    peqQVal.textContent = "-";
    return;
  }
  if (appState.selectedPeqIdx >= bands.length) appState.selectedPeqIdx = bands.length - 1;
  const b = bands[appState.selectedPeqIdx];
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

export function schedulePeqSync() {
  appState.activeSavedName = null;
  if (peqSyncTimer) clearTimeout(peqSyncTimer);
  peqSyncTimer = setTimeout(async () => {
    if (!appState.config) return;
    appState.config = await invoke("set_parametric_bands", { bands: appState.config.active.parametric_bands });
    renderMeta();
  }, 25);
}

export function getSvgCoords(e) {
  const rect = peqSvg.getBoundingClientRect();
  return {
    x: ((e.clientX - rect.left) / rect.width) * 1000,
    y: ((e.clientY - rect.top) / rect.height) * 220,
  };
}

export function mutateSelectedPeq(fn) {
  if (!appState.config || !appState.config.active.parametric_bands[appState.selectedPeqIdx]) return;
  fn(appState.config.active.parametric_bands[appState.selectedPeqIdx]);
  renderPeqGraph();
  renderPeqInspector();
  schedulePeqSync();
}

// 5) Importador AutoEQ (.txt de Equalizer APO / squig.link)
export function parseAutoEqText(raw) {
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

export function initPeq() {
  // Experto Pro (PEQ)
  document.querySelectorAll("#eq-mode-segmented button").forEach((btn) => {
    btn.addEventListener("click", async () => {
      appState.config = await invoke("set_eq_mode", { mode: btn.dataset.eqmode });
      renderMeta();
    });
  });

  peqSvg.addEventListener("pointerdown", async (e) => {
    if (!appState.config) return;
    const target = e.target;
    if (target && target.dataset && target.dataset.idx !== undefined) {
      draggingPeqIdx = parseInt(target.dataset.idx, 10);
      appState.selectedPeqIdx = draggingPeqIdx;
      peqSvg.setPointerCapture(e.pointerId);
      renderPeqGraph();
      renderPeqInspector();
      return;
    }
    if (appState.config.active.parametric_bands.length >= 32) return;
    const { x, y } = getSvgCoords(e);
    appState.config.active.parametric_bands.push({
      freq: Math.round(xToFreq(x)),
      gain_db: yToGain(y),
      q: 1.4,
      filter_type: "peaking",
      enabled: true,
    });
    appState.selectedPeqIdx = appState.config.active.parametric_bands.length - 1;
    draggingPeqIdx = appState.selectedPeqIdx;
    peqSvg.setPointerCapture(e.pointerId);
    if (appState.config.active.eq_mode !== "parametric") {
      appState.config = await invoke("set_eq_mode", { mode: "parametric" });
    }
    renderPeqGraph();
    renderPeqInspector();
    schedulePeqSync();
  });

  peqSvg.addEventListener("pointermove", (e) => {
    if (draggingPeqIdx < 0 || !appState.config) return;
    const b = appState.config.active.parametric_bands[draggingPeqIdx];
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
    if (!appState.config || !appState.config.active.parametric_bands[appState.selectedPeqIdx]) return;
    e.preventDefault();
    const b = appState.config.active.parametric_bands[appState.selectedPeqIdx];
    const delta = e.deltaY < 0 ? 0.15 : -0.15;
    b.q = Math.round(Math.min(12, Math.max(0.2, b.q + delta)) * 20) / 20;
    renderPeqGraph();
    renderPeqInspector();
    schedulePeqSync();
  });

  peqType.addEventListener("change", () => mutateSelectedPeq((b) => { b.filter_type = peqType.value; }));

  peqFreq.addEventListener("input", () => mutateSelectedPeq((b) => { b.freq = sliderToFreq(parseFloat(peqFreq.value)); }));

  peqGain.addEventListener("input", () => mutateSelectedPeq((b) => { b.gain_db = parseFloat(peqGain.value); }));

  peqQ.addEventListener("input", () => mutateSelectedPeq((b) => { b.q = parseFloat(peqQ.value); }));

  peqEnabled.addEventListener("change", () => mutateSelectedPeq((b) => { b.enabled = peqEnabled.checked; }));

  peqDeleteBtn.addEventListener("click", () => {
    if (!appState.config || appState.config.active.parametric_bands.length <= 1) return;
    appState.config.active.parametric_bands.splice(appState.selectedPeqIdx, 1);
    appState.selectedPeqIdx = Math.max(0, appState.selectedPeqIdx - 1);
    renderPeqGraph();
    renderPeqInspector();
    schedulePeqSync();
  });

  addPeqBtn.addEventListener("click", async () => {
    if (!appState.config || appState.config.active.parametric_bands.length >= 32) return;
    appState.config.active.parametric_bands.push({
      freq: 1000,
      gain_db: 0,
      q: 1.4,
      filter_type: "peaking",
      enabled: true,
    });
    appState.selectedPeqIdx = appState.config.active.parametric_bands.length - 1;
    if (appState.config.active.eq_mode !== "parametric") {
      appState.config = await invoke("set_eq_mode", { mode: "parametric" });
    }
    renderPeqGraph();
    renderPeqInspector();
    schedulePeqSync();
  });

  copy10Btn.addEventListener("click", async () => {
    if (!appState.config) return;
    const imported = appState.config.active.eq_bands.map((g, i) => ({
      freq: FREQ_VALUES[i],
      gain_db: g,
      q: 1.41,
      filter_type: "peaking",
      enabled: true,
    }));
    appState.config.active.parametric_bands = imported;
    appState.selectedPeqIdx = 0;
    appState.config = await invoke("set_eq_mode", { mode: "parametric" });
    appState.config = await invoke("set_parametric_bands", { bands: imported });
    renderAll();
  });

  resetPeqBtn.addEventListener("click", async () => {
    appState.config = await invoke("reset_parametric_eq");
    appState.selectedPeqIdx = 0;
    renderAll();
  });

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
        appState.config = await invoke("set_eq_mode", { mode: "parametric" });
        appState.config = await invoke("set_parametric_bands", { bands: parsed.bands });
        if (typeof appState.selectedPeqIdx !== "undefined") appState.selectedPeqIdx = 0;
        renderAll();
        const preMsg = parsed.preampDb !== null ? ` · Preamp ref: ${parsed.preampDb.toFixed(1)} dB` : "";
        showToast(`AutoEQ importado: ${parsed.bands.length} bandas${preMsg}`);
      } catch (err) {
        showToast("Error al importar archivo AutoEQ.");
      }
    });
  }
}
