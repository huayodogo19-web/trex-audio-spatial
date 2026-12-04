import { mediaVisCanvas, visColorBtns, visPeaksCheck, visSensSlider, visSensVal, visSmoothSlider, visSmoothVal, visStyleBtns } from "./dom.js";
import { CAVA_BARS, VIS_STORAGE_KEY, appState } from "./state.js";

export function saveVisCfg() {
  try {
    localStorage.setItem(VIS_STORAGE_KEY, JSON.stringify(appState.visCfg));
  } catch (_) {}
}

export function syncVisControlsUI() {
  visStyleBtns.forEach((b) =>
    b.classList.toggle("active", b.dataset.visStyle === appState.visCfg.style)
  );
  visColorBtns.forEach((b) =>
    b.classList.toggle("active", b.dataset.visColor === appState.visCfg.colorMode)
  );
  if (visSensSlider && visSensVal) {
    visSensSlider.value = String(Math.round(appState.visCfg.sensitivity * 100));
    visSensVal.textContent = `${appState.visCfg.sensitivity.toFixed(1)}x`;
  }
  if (visSmoothSlider && visSmoothVal) {
    visSmoothSlider.value = String(appState.visCfg.smoothing);
    visSmoothVal.textContent = `${appState.visCfg.smoothing}%`;
  }
  if (visPeaksCheck) {
    visPeaksCheck.checked = Boolean(appState.visCfg.peaks);
  }
}

export function parseRgbTriplet(str) {
  const parts = (str || "255, 30, 56").split(",").map((n) => parseInt(n.trim(), 10));
  if (parts.length === 3 && parts.every((n) => Number.isFinite(n))) return parts;
  return [255, 30, 56];
}

export function getVisPalette(i, total, accent, accentRgb, glowAlpha) {
  const t = total > 1 ? i / (total - 1) : 0;
  if (appState.visCfg.colorMode === "cover" && appState.coverColor) {
    const [r1, g1, b1] = appState.coverColor.rgbArr;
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
  if (appState.visCfg.colorMode === "rainbow") {
    const hue = Math.round(t * 300);
    return {
      top: `hsl(${hue}, 96%, 62%)`,
      mid: `hsla(${hue}, 92%, 55%, 0.78)`,
      bottom: `hsla(${hue}, 92%, 45%, 0.22)`,
      glow: `hsla(${hue}, 96%, 60%, ${Math.min(0.85, glowAlpha + 0.25)})`,
      solid: `hsl(${hue}, 96%, 66%)`,
    };
  }
  if (appState.visCfg.colorMode === "cyber") {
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

export function drawCavaVisualizer() {
  if (!appState.mediaActiveTab || !mediaVisCanvas) {
    appState.visRafId = null;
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

  const lerp = 0.62 - (appState.visCfg.smoothing / 100) * 0.48;
  for (let i = 0; i < CAVA_BARS; i++) {
    const rawVal = Math.min(100, (appState.cavaTarget[i] || 0) * appState.visCfg.sensitivity);
    appState.cavaSmooth[i] += (rawVal - appState.cavaSmooth[i]) * lerp;
    if (appState.cavaSmooth[i] < 0.2) appState.cavaSmooth[i] = 0;
    if (appState.cavaSmooth[i] > appState.cavaPeaks[i]) {
      appState.cavaPeaks[i] = appState.cavaSmooth[i];
    } else {
      appState.cavaPeaks[i] = Math.max(0, appState.cavaPeaks[i] - 0.85);
    }
  }

  const padX = 10 * dpr;
  const baseY = h - 10 * dpr;
  const maxBarH = h - 26 * dpr;
  const usableW = w - padX * 2;
  const step = usableW / CAVA_BARS;
  const barW = Math.max(4 * dpr, step * 0.62);
  const radius = Math.min(barW / 2, 6 * dpr);

  if (appState.visCfg.style === "bars") {
    ctx.fillStyle = `rgba(${accentRgb}, 0.2)`;
    ctx.fillRect(padX, baseY + 2 * dpr, usableW, 1.5 * dpr);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, appState.cavaSmooth[i] / 100);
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

      if (appState.visCfg.peaks && appState.cavaPeaks[i] > 4) {
        const peakY = baseY - Math.min(1, appState.cavaPeaks[i] / 100) * maxBarH - 3 * dpr;
        ctx.fillStyle = pal.solid;
        ctx.fillRect(x, peakY, barW, 2.2 * dpr);
      }
    }
  } else if (appState.visCfg.style === "mirror") {
    const midY = h / 2;
    const halfMax = h * 0.42;

    ctx.fillStyle = `rgba(${accentRgb}, 0.22)`;
    ctx.fillRect(padX, midY - 0.75 * dpr, usableW, 1.5 * dpr);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, appState.cavaSmooth[i] / 100);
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

      if (appState.visCfg.peaks && appState.cavaPeaks[i] > 5) {
        const pOff = Math.min(1, appState.cavaPeaks[i] / 100) * halfMax + 3 * dpr;
        ctx.fillStyle = pal.solid;
        ctx.fillRect(x, midY - pOff, barW, 2 * dpr);
        ctx.fillRect(x, midY + pOff - 2 * dpr, barW, 2 * dpr);
      }
    }
  } else if (appState.visCfg.style === "wave") {
    const pts = [];
    for (let i = 0; i < CAVA_BARS; i++) {
      const x = padX + (i / (CAVA_BARS - 1)) * usableW;
      const norm = Math.min(1, appState.cavaSmooth[i] / 100);
      const y = baseY - Math.max(2 * dpr, norm * maxBarH);
      pts.push({ x, y, norm });
    }

    const strokeGrad = ctx.createLinearGradient(padX, 0, padX + usableW, 0);
    const fillGrad = ctx.createLinearGradient(0, baseY - maxBarH, 0, baseY);
    if (appState.visCfg.colorMode === "rainbow") {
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

    if (appState.visCfg.peaks) {
      for (let i = 0; i < CAVA_BARS; i++) {
        if (appState.cavaPeaks[i] < 6) continue;
        const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
        const py = baseY - Math.min(1, appState.cavaPeaks[i] / 100) * maxBarH;
        ctx.fillStyle = pal.solid;
        ctx.beginPath();
        ctx.arc(pts[i].x, py, 2.3 * dpr, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  } else if (appState.visCfg.style === "led") {
    const segments = 14;
    const segStep = maxBarH / segments;
    const segH = Math.max(2 * dpr, segStep * 0.66);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, appState.cavaSmooth[i] / 100);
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

      if (appState.visCfg.peaks && appState.cavaPeaks[i] > 5) {
        const peakSeg = Math.min(segments - 1, Math.floor((appState.cavaPeaks[i] / 100) * segments));
        const py = baseY - (peakSeg + 1) * segStep + (segStep - segH);
        ctx.fillStyle = pal.solid;
        ctx.beginPath();
        ctx.roundRect(x, py, barW, segH, 2 * dpr);
        ctx.fill();
      }
    }
  } else if (appState.visCfg.style === "radial") {
    const cx = w / 2;
    const cy = h / 2;
    const minDim = Math.min(w, h);
    let bassAvg = 0;
    for (let b = 0; b < 6; b++) bassAvg += appState.cavaSmooth[b] || 0;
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
      const norm = Math.min(1, appState.cavaSmooth[i] / 100);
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

      if (appState.visCfg.peaks && appState.cavaPeaks[i] > 5) {
        const pLen = Math.min(1, appState.cavaPeaks[i] / 100) * maxLen + 7 * dpr;
        const px = cx + Math.cos(ang) * (baseR + 3 * dpr + pLen);
        const py = cy + Math.sin(ang) * (baseR + 3 * dpr + pLen);
        ctx.fillStyle = pal.solid;
        ctx.beginPath();
        ctx.arc(px, py, 2.2 * dpr, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  } else if (appState.visCfg.style === "dots") {
    ctx.fillStyle = `rgba(${accentRgb}, 0.16)`;
    ctx.fillRect(padX, baseY + 2 * dpr, usableW, 1.5 * dpr);

    for (let i = 0; i < CAVA_BARS; i++) {
      const pal = getVisPalette(i, CAVA_BARS, accent, accentRgb, glowAlpha);
      const norm = Math.min(1, appState.cavaSmooth[i] / 100);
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

      if (appState.visCfg.peaks && appState.cavaPeaks[i] > 6) {
        const py = baseY - Math.min(1, appState.cavaPeaks[i] / 100) * maxBarH - 6 * dpr;
        ctx.strokeStyle = pal.solid;
        ctx.lineWidth = 1.4 * dpr;
        ctx.beginPath();
        ctx.arc(cx, py, 2.6 * dpr, 0, Math.PI * 2);
        ctx.stroke();
      }
    }
  }

  appState.visRafId = requestAnimationFrame(drawCavaVisualizer);
}

export function initVisualizer() {
  visStyleBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      appState.visCfg.style = btn.dataset.visStyle || "bars";
      saveVisCfg();
      syncVisControlsUI();
    });
  });

  visColorBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      appState.visCfg.colorMode = btn.dataset.visColor || "theme";
      saveVisCfg();
      syncVisControlsUI();
    });
  });

  if (visSensSlider) {
    visSensSlider.addEventListener("input", () => {
      appState.visCfg.sensitivity = Math.max(0.5, Math.min(2.5, parseInt(visSensSlider.value, 10) / 100));
      if (visSensVal) visSensVal.textContent = `${appState.visCfg.sensitivity.toFixed(1)}x`;
      saveVisCfg();
    });
  }

  if (visSmoothSlider) {
    visSmoothSlider.addEventListener("input", () => {
      appState.visCfg.smoothing = Math.max(10, Math.min(90, parseInt(visSmoothSlider.value, 10)));
      if (visSmoothVal) visSmoothVal.textContent = `${appState.visCfg.smoothing}%`;
      saveVisCfg();
    });
  }

  if (visPeaksCheck) {
    visPeaksCheck.addEventListener("change", () => {
      appState.visCfg.peaks = visPeaksCheck.checked;
      saveVisCfg();
    });
  }

  syncVisControlsUI();
}
