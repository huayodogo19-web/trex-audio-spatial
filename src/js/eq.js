import { anglesGrid, applySofaBtn, eqArea, eqDots, eqLine, preampPill, resetSpeakersBtn, roomPill, roomSlider, slidersGrid, sofaPathInput, speakersMixer } from "./dom.js";
import { renderAll, renderMeta } from "./render.js";
import { ANGLE_SPECS, FREQ_LABELS, SPEAKER_LABELS, angleInputs, angleVals, appState, formatDb, invoke, sliderInputs, speakerInputs, speakerVals, valueLabels } from "./state.js";

export function buildSliders() {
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
      appState.activeSavedName = null;
      if (appState.config) {
        appState.config.active.eq_bands[idx] = gain;
        drawCurve(appState.config.active.eq_bands);
        updatePreampReadout();
      }
      appState.config = await invoke("set_eq_band", { index: idx, gain });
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

export function buildSpeakersUI() {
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
      appState.activeSavedName = null;
      appState.config = await invoke("set_speaker_gain", { index: idx, gain: g });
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
      appState.activeSavedName = null;
      appState.config = await invoke("set_speaker_angle", { index: spec.idx, angle: ang });
      renderMeta();
    });

    row.append(head, slider);
    anglesGrid.appendChild(row);
    angleInputs[spec.idx] = slider;
    angleVals[spec.idx] = val;
  });
}

export function drawCurve(bands) {
  const accent = (appState.config && appState.config.theme && appState.config.theme.accent) || "#ff1e38";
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

export function updatePreampReadout() {
  if (!appState.config) return;
  const maxBoost = Math.max(0, ...config.active.eq_bands);
  const atten = appState.config.active.auto_preamp ? -maxBoost : 0;
  preampPill.textContent = `Auto-Preamp: ${atten.toFixed(1)} dB`;
}

export function initEq() {
  roomSlider.addEventListener("input", async () => {
    const pct = parseInt(roomSlider.value, 10);
    roomPill.textContent = `Sala: ${pct}%`;
    appState.config = await invoke("set_room_size", { value: pct / 100 });
  });

  resetSpeakersBtn.addEventListener("click", async () => {
    appState.config = await invoke("reset_speakers");
    renderAll();
  });

  applySofaBtn.addEventListener("click", async () => {
    appState.config = await invoke("set_sofa_path", { path: sofaPathInput.value.trim() });
    renderMeta();
  });
}
