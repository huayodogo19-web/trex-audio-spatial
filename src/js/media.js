import { audioOutputSelect, autostartPillEl, clipLabelEl, clipMeterEl, focusArtFallback, focusArtImg, focusArtistEl, focusExitBtn, focusHudEl, focusNextBtn, focusPlayBtn, focusPrevBtn, focusTitleEl, mediaArtFallback, mediaArtImg, mediaArtWrap, mediaArtistEl, mediaMuteBtn, mediaNextBtn, mediaPlayBtn, mediaPlayerPill, mediaPlayerSelect, mediaPrevBtn, mediaSeekSlider, mediaStatusPill, mediaTimeCur, mediaTimeTot, mediaTitleEl, mediaVolSlider, mediaVolVal, refreshAudioOutBtn, toggleAutostartEl, visFocusBtn } from "./dom.js";
import { tr } from "../i18n.js";
import { CAVA_BARS, appState, invoke, showToast } from "./state.js";
import { loadCoverColorFromUrl, syncDynamicUiTint } from "./themes.js";
import { drawCavaVisualizer } from "./visualizer.js";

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

export function formatMediaTime(sec) {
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

export function renderV131UI() {
  const lang = (appState.config && appState.config.language) || "en";
  const enabled = Boolean(appState.config && appState.config.autostart);
  if (toggleAutostartEl) toggleAutostartEl.checked = enabled;
  if (autostartPillEl) {
    autostartPillEl.textContent = tr(enabled ? "ACTIVADO" : "DESACTIVADO", lang);
  }
  if (lastMediaState) {
    renderMediaState(lastMediaState);
  }
}

export function renderMediaState(m) {
  if (!m) return;
  lastMediaState = m;
  const lang = (appState.config && appState.config.language) || "en";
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
      appState.coverColor = null;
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

export async function refreshMediaState() {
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

export function onMediaTabToggle(active) {
  appState.mediaActiveTab = active;
  if (active) {
    refreshMediaState();
    refreshAudioOutputs();
    invoke("set_visualizer_active", { active: true }).catch(() => {});
    if (!mediaPollTimer) {
      mediaPollTimer = setInterval(refreshMediaState, 1500);
    }
    if (!mediaTickTimer) {
      mediaTickTimer = setInterval(() => {
        if (!appState.mediaActiveTab || !mediaIsPlaying || mediaSeekDragging || mediaDurSec <= 0) return;
        const elapsed = (Date.now() - mediaLastSyncMs) / 1000;
        const cur = Math.min(mediaDurSec, mediaPosSec + elapsed);
        if (mediaSeekSlider) mediaSeekSlider.value = String(Math.floor(cur));
        if (mediaTimeCur) mediaTimeCur.textContent = formatMediaTime(cur);
      }, 250);
    }
    if (!appState.visRafId) {
      appState.visRafId = requestAnimationFrame(drawCavaVisualizer);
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
    if (appState.visRafId) {
      cancelAnimationFrame(appState.visRafId);
      appState.visRafId = null;
    }
    appState.cavaTarget.fill(0);
  }
}

// 2) Selector de reproductor MPRIS + espejo de HUD en Modo Enfoque
export function syncV140MediaMirror(m) {
  loadCoverColorFromUrl(m.art_url || "");
  const lang = (appState.config && appState.config.language) || "en";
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

// 3) Selector de salida fisica de audio (PipeWire/pactl)
export async function refreshAudioOutputs() {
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

// 4) Modo Enfoque / Ambiente
export function setFocusMode(enabled) {
  document.body.classList.toggle("focus-mode", enabled);
  if (focusHudEl) focusHudEl.classList.toggle("hidden", !enabled);
  if (enabled && !appState.mediaActiveTab) {
  const mediaBtn = document.querySelector('#tabs-nav .tab-btn[data-tab="media"]');
    if (mediaBtn) mediaBtn.click();
  }
}

// 6) Indicador de Clipping en vivo
let clipHoldUntil = 0;

export function initMedia() {
  if (toggleAutostartEl) {
    toggleAutostartEl.addEventListener("change", async () => {
      appState.config = await invoke("set_autostart", { enabled: toggleAutostartEl.checked });
      renderV131UI();
    });
  }

  document.addEventListener("visibilitychange", () => {
    if (document.hidden && appState.mediaActiveTab) {
      invoke("set_visualizer_active", { active: false }).catch(() => {});
    } else if (!document.hidden && appState.mediaActiveTab) {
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
      if (!appState.mediaActiveTab || !Array.isArray(ev.payload)) return;
      const arr = ev.payload;
      for (let i = 0; i < CAVA_BARS; i++) {
        appState.cavaTarget[i] = arr[i] ?? 0;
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

  if (mediaPlayerSelect) {
    mediaPlayerSelect.addEventListener("change", async () => {
      try {
        const m = await invoke("set_media_player", { player: mediaPlayerSelect.value });
        renderMediaState(m);
      } catch (_) {}
    });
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
      const sofaBanner = document.getElementById("sofa-warning-banner");
      if (sofaBanner) {
        sofaBanner.hidden = Boolean(m.sofa_loaded);
      }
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
}
