export const { invoke } = window.__TAURI__.core;

export const FREQ_LABELS = ["32", "64", "125", "250", "500", "1K", "2K", "4K", "8K", "16K"];

export const FREQ_VALUES = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

export const PROFILE_NAMES = {
  game: "JUEGO",
  movie: "PELÍCULA",
  music: "MÚSICA",
  voice: "VOZ",
  custom: "PERSONALIZADO",
};

export const MODE_BADGES = {
  surround71: "7.1",
  surround51: "5.1",
  stereo21: "2.1",
  speakers: "XTC",
  monitor: "MON",
  bypass: "2.0",
};

export const SPEAKER_LABELS = ["FL", "FR", "FC", "LFE", "RL", "RR", "SL", "SR"];

export const ANGLE_SPECS = [
  { idx: 0, label: "FL (Frontal Izq)", min: 5, max: 75 },
  { idx: 1, label: "FR (Frontal Der)", min: -75, max: -5 },
  { idx: 6, label: "SR (Lateral Der)", min: -120, max: -60 },
  { idx: 5, label: "SL (Lateral Izq)", min: 60, max: 120 },
  { idx: 3, label: "RL (Trasero Izq)", min: 105, max: 170 },
  { idx: 4, label: "RR (Trasero Der)", min: -170, max: -105 },
];

export const TEST_SIGNAL_NAMES = {
  beep: "Beep",
  pulse: "Pulso Suave",
  subbass: "Sub 55 Hz",
};

export const sliderInputs = [];

export const valueLabels = [];

export const speakerInputs = [];

export const speakerVals = [];

export const angleInputs = {};

export const angleVals = {};

export const CAVA_BARS = 36;

// VIS_CUSTOM_ENGINE_V131
export const VIS_STORAGE_KEY = "trex_cava_vis_v1";

export const appState = {
  config: null,
  activeSavedName: null,
  selectedPeqIdx: 0,
  mediaActiveTab: false,
  visCfg: {
  style: "bars",
  colorMode: "theme",
  sensitivity: 1.0,
  smoothing: 55,
  peaks: true,
  dynamicUiTint: false,
},
  coverColor: null,
  cavaTarget: new Array(CAVA_BARS).fill(0),
  cavaSmooth: new Array(CAVA_BARS).fill(0),
  cavaPeaks: new Array(CAVA_BARS).fill(0),
  visRafId: null,
};

try {
  const saved = JSON.parse(localStorage.getItem(VIS_STORAGE_KEY) || "null");
  if (saved && typeof saved === "object") {
    appState.visCfg = { ...visCfg, ...saved };
  }
} catch (_) {}

export function formatDb(v) {
  return (v > 0 ? "+" : "") + v.toFixed(1);
}

export function showToast(msg) {
  const old = document.querySelector(".autoeq-toast");
  if (old) old.remove();
  const el = document.createElement("div");
  el.className = "autoeq-toast";
  el.textContent = msg;
  document.body.appendChild(el);
  setTimeout(() => el.remove(), 3400);
}
