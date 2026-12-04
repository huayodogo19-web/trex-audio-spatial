export const THEME_PRESETS = [
  {
    preset_id: "tron-red",
    name: "Tron Rojo",
    desc: "Rojo neón intenso + negro profundo",
    accent: "#ff1e38",
    bg: "#050508",
    panel: "#0d090c",
    border: "#3d121a",
    text: "#f8fafc",
    window_opacity: 0.94,
    panel_opacity: 0.88,
    glow_strength: 0.78,
    border_radius: 14,
  },
  {
    preset_id: "tron-glass",
    name: "Tron Cristal KDE",
    desc: "Rojo neón translúcido para blur",
    accent: "#ff2442",
    bg: "#050407",
    panel: "#12090e",
    border: "#591826",
    text: "#f8fafc",
    window_opacity: 0.72,
    panel_opacity: 0.64,
    glow_strength: 0.85,
    border_radius: 16,
  },
  {
    preset_id: "tron-cyan",
    name: "Tron Cian",
    desc: "Azul eléctrico clásico de red",
    accent: "#00e5ff",
    bg: "#04070d",
    panel: "#08121f",
    border: "#123a54",
    text: "#f0f9ff",
    window_opacity: 0.93,
    panel_opacity: 0.86,
    glow_strength: 0.72,
    border_radius: 14,
  },
  {
    preset_id: "matrix-green",
    name: "Fósforo Verde",
    desc: "Terminal táctico verde neón",
    accent: "#00ff6a",
    bg: "#030805",
    panel: "#08140d",
    border: "#124227",
    text: "#ecfdf5",
    window_opacity: 0.92,
    panel_opacity: 0.85,
    glow_strength: 0.70,
    border_radius: 10,
  },
  {
    preset_id: "synth-violet",
    name: "Synthwave Neón",
    desc: "Magenta vibrante + púrpura oscuro",
    accent: "#e83cff",
    bg: "#080410",
    panel: "#140a24",
    border: "#4b1d6e",
    text: "#faf5ff",
    window_opacity: 0.90,
    panel_opacity: 0.82,
    glow_strength: 0.78,
    border_radius: 16,
  },
  {
    preset_id: "amber-studio",
    name: "Ámbar Estudio",
    desc: "Consola analógica cálida",
    accent: "#ff9f1c",
    bg: "#080604",
    panel: "#14100a",
    border: "#4a3214",
    text: "#fffbeb",
    window_opacity: 0.95,
    panel_opacity: 0.88,
    glow_strength: 0.62,
    border_radius: 12,
  },
  {
    preset_id: "obsidian-clean",
    name: "Obsidiana Minimal",
    desc: "Monocromo limpio sin saturación",
    accent: "#e2e8f0",
    bg: "#060608",
    panel: "#111116",
    border: "#2c2c38",
    text: "#f8fafc",
    window_opacity: 0.90,
    panel_opacity: 0.84,
    glow_strength: 0.35,
    border_radius: 12,
  },
];

function hexToRgb(hex, fallback) {
  const clean = (hex || "").replace("#", "").trim();
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return fallback;
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  return `${r}, ${g}, ${b}`;
}

function getLuminance(hex) {
  const clean = (hex || "").replace("#", "").trim();
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return 0.5;
  const r = parseInt(clean.slice(0, 2), 16) / 255;
  const g = parseInt(clean.slice(2, 4), 16) / 255;
  const b = parseInt(clean.slice(4, 6), 16) / 255;
  return 0.299 * r + 0.587 * g + 0.114 * b;
}

export function applyTheme(theme) {
  const t = theme || THEME_PRESETS[0];
  const root = document.documentElement;
  const accentRgb = hexToRgb(t.accent, "255, 30, 56");
  const bgRgb = hexToRgb(t.bg, "5, 5, 8");
  const panelRgb = hexToRgb(t.panel, "13, 9, 12");
  const borderRgb = hexToRgb(t.border, "61, 18, 26");
  const glow = Math.min(1, Math.max(0, t.glow_strength ?? 0.75));
  const winOp = Math.min(1, Math.max(0.25, t.window_opacity ?? 0.94));
  const panOp = Math.min(1, Math.max(0.20, t.panel_opacity ?? 0.88));
  const radius = Math.min(24, Math.max(0, t.border_radius ?? 14));
  const onAccent = getLuminance(t.accent) > 0.62 ? "#07070a" : "#ffffff";

  root.style.setProperty("--accent", t.accent || "#ff1e38");
  root.style.setProperty("--accent-rgb", accentRgb);
  root.style.setProperty("--on-accent", onAccent);
  root.style.setProperty("--bg-rgb", bgRgb);
  root.style.setProperty("--panel-rgb", panelRgb);
  root.style.setProperty("--border", t.border || "#3d121a");
  root.style.setProperty("--border-rgb", borderRgb);
  root.style.setProperty("--text", t.text || "#f8fafc");
  root.style.setProperty("--win-opacity", String(winOp));
  root.style.setProperty("--panel-opacity", String(panOp));
  root.style.setProperty("--glow-alpha", (glow * 0.42).toFixed(3));
  root.style.setProperty("--glow-px", `${Math.round(6 + glow * 18)}px`);
  root.style.setProperty("--radius", `${radius}px`);
  root.style.setProperty("--radius-sm", `${Math.max(4, Math.round(radius * 0.65))}px`);
}
