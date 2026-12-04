import { orbitBtn, orbitDot, stopTestBtn, testGainLabel, testGainPill, testGainSlider, testStatusPill } from "./dom.js";
import { tr } from "../i18n.js";
import { SPEAKER_LABELS, TEST_SIGNAL_NAMES, appState, invoke } from "./state.js";

const testSignalGains = { beep: 28, pulse: 35, subbass: 50 };

let testState = {
  target: { kind: "off" },
  signal: "beep",
  gain: 0.28,
};

let orbitRaf = null;

let orbitStartMs = 0;

// Pruebas 360
export function updateOrbitAnimation() {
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

export function renderTestUI() {
  const kind = testState.target.kind;
  document.querySelectorAll(".spk-node").forEach((btn) => {
    const ch = parseInt(btn.dataset.ch, 10);
    btn.classList.toggle("active", kind === "channel" && testState.target.channel === ch);
  });

  const lang = (appState.config && appState.config.language) || "en";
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

export async function applyTestState() {
  testState = await invoke("set_test_config", { test: testState });
  renderTestUI();
}

export function initTest360() {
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
    testGainPill.textContent = pct === 0 ? tr("Silencio", (appState.config && appState.config.language) || "en") : `${pct}%`;
    testState.gain = pct / 100;
    if (testState.target.kind !== "off") {
      await applyTestState();
    }
  });
}
