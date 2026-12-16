import { activeProfilePill, appEl, intensityPill, intensitySlider, logoMode, masterBtn, masterLabel, masterVolPill, masterVolSlider, peqActiveBadge, roomPill, roomSlider, sofaPathInput, statusText, toggleDialogue, toggleEq, toggleLeveler, toggleLoudness, togglePreamp } from "./dom.js";
import { drawCurve, updatePreampReadout } from "./eq.js";
import { tr } from "../i18n.js";
import { renderPeqGraph, renderPeqInspector } from "./peq.js";
import { renderSavedProfiles } from "./profiles.js";
import { ANGLE_SPECS, MODE_BADGES, PROFILE_NAMES, angleInputs, angleVals, appState, formatDb, sliderInputs, speakerInputs, speakerVals, valueLabels } from "./state.js";
import { renderThemeUI } from "./themes.js";

export function renderMeta() {
  if (!appState.config) return;
  const s = appState.config.active;

  logoMode.textContent = MODE_BADGES[s.spatial] || "7.1";
  masterBtn.classList.toggle("active", s.master_enabled);
  const lang = (appState.config && appState.config.language) || "en";
  masterLabel.textContent = s.master_enabled ? tr("ENCENDIDO", lang) : tr("APAGADO", lang);
  appEl.classList.toggle("bypassed", !s.master_enabled);

  const hpLabel = s.headphone_type === "inear" ? "In-Ear" : tr("Diadema", lang);
  const eqTag = s.eq_mode === "parametric" ? tr("PEQ Pro", lang) : tr("EQ 10B", lang);
  statusText.textContent = s.master_enabled
    ? `PipeWire 48 kHz · ${MODE_BADGES[s.spatial] || "7.1"} · ${hpLabel} · ${eqTag}`
    : tr("PipeWire 48 kHz · Paso Directo (Bypass)", lang);

  activeProfilePill.textContent = appState.activeSavedName
    ? appState.activeSavedName.toUpperCase()
    : tr(PROFILE_NAMES[s.profile] || "PERSONALIZADO", lang);

  document.querySelectorAll(".profile-card").forEach((btn) => {
    btn.classList.toggle("active", !appState.activeSavedName && btn.dataset.profile === s.profile);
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
  const toggleCallBypass = document.getElementById("toggle-call-auto-bypass");
  if (toggleCallBypass) toggleCallBypass.checked = appState.config.call_auto_bypass !== false;
  const qVal = Number(appState.config.quantum_frames || 512);
  const qPill = document.getElementById("quantum-pill");
  if (qPill) {
    const ms = ((qVal / 48000) * 1000).toFixed(1);
    qPill.textContent = `${qVal} frames (~${ms} ms)`;
  }
  document.querySelectorAll("#quantum-segmented button").forEach((btn) => {
    btn.classList.toggle("active", Number(btn.dataset.quantum) === qVal);
  });
  const toggleNight = document.getElementById("toggle-night-mode");
  if (toggleNight) toggleNight.checked = Boolean(s.night_mode);
  const balSlider = document.getElementById("balance-slider");
  const balPill = document.getElementById("balance-pill");
  const balVal = Number(s.balance_db ?? 0);
  if (balSlider) balSlider.value = String(balVal);
  if (balPill) {
    if (Math.abs(balVal) < 0.05) balPill.textContent = lang === "en" ? "Center (0.0 dB)" : "Centro (0.0 dB)";
    else if (lang === "en") balPill.textContent = balVal < 0 ? `Left ${Math.abs(balVal).toFixed(1)} dB` : `Right ${balVal.toFixed(1)} dB`;
    else balPill.textContent = balVal < 0 ? `Izq ${Math.abs(balVal).toFixed(1)} dB` : `Der ${balVal.toFixed(1)} dB`;
  }
  toggleEq.checked = s.eq_enabled;
  togglePreamp.checked = s.auto_preamp;
  updatePreampReadout();
  renderSavedProfiles();
}

export function renderAll() {
  if (!appState.config) return;
  const s = appState.config.active;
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
