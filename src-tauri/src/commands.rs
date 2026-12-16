use std::fs;
use std::thread;
use std::time::Duration;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use crate::dsp::biquad::{ParametricBand, MAX_PARAMETRIC_BANDS};
use crate::dsp::chain::{DspSettings, EqMode, HeadphoneType, PersistedConfig, Profile, SavedProfile, SpatialSetting, ThemeSettings};
use crate::dsp::spatial::DEFAULT_ANGLES_71;
use crate::dsp::test_gen::{TestConfig, TestTarget};
use crate::pw_node::{sanitize_quantum_frames, AudioEngineHandle};
use crate::state::{AppState, socket_path, build_snapshot, snapshot_save_emit, default_peq};
use crate::visualizer::{stop_visualizer_inner};

#[tauri::command]
pub fn get_config(state: State<AppState>) -> PersistedConfig {
    build_snapshot(&state)
}

#[tauri::command]
pub fn set_profile(app: AppHandle, state: State<AppState>, profile: Profile) -> PersistedConfig {
    state.shared.update(|s| {
        let master = s.master_enabled;
        let hp = s.headphone_type;
        let vol = s.master_volume_db;
        let sofa = s.sofa_path.clone();
        let test = s.test_config;
        *s = DspSettings::for_profile(profile);
        s.master_enabled = master;
        s.headphone_type = hp;
        s.master_volume_db = vol;
        s.sofa_path = sofa;
        s.test_config = test;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_master(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    state.shared.update(|s| s.master_enabled = enabled);
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_master_volume(app: AppHandle, state: State<AppState>, value: f32) -> PersistedConfig {
    state.shared.update(|s| s.master_volume_db = value.clamp(-36.0, 6.0));
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_spatial(app: AppHandle, state: State<AppState>, mode: SpatialSetting) -> PersistedConfig {
    state.shared.update(|s| {
        s.spatial = mode;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_headphone(app: AppHandle, state: State<AppState>, kind: HeadphoneType) -> PersistedConfig {
    state.shared.update(|s| s.headphone_type = kind);
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_intensity(app: AppHandle, state: State<AppState>, value: f32) -> PersistedConfig {
    state.shared.update(|s| {
        s.spatial_intensity = value.clamp(0.0, 1.0);
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_loudness(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    state.shared.update(|s| {
        s.loudness_boost = enabled;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_dialogue(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    state.shared.update(|s| {
        s.dialogue_enhancer = enabled;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_leveler(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    state.shared.update(|s| {
        s.volume_leveler = enabled;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_eq_enabled(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    state.shared.update(|s| s.eq_enabled = enabled);
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_auto_preamp(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    state.shared.update(|s| s.auto_preamp = enabled);
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_eq_mode(app: AppHandle, state: State<AppState>, mode: EqMode) -> PersistedConfig {
    state.shared.update(|s| {
        s.eq_mode = mode;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_eq_band(app: AppHandle, state: State<AppState>, index: usize, gain: f32) -> PersistedConfig {
    state.shared.update(|s| {
        if index < 10 {
            s.eq_bands[index] = gain.clamp(-12.0, 12.0);
            s.profile = Profile::Custom;
        }
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn reset_eq(app: AppHandle, state: State<AppState>) -> PersistedConfig {
    state.shared.update(|s| {
        s.eq_bands = [0.0; 10];
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_parametric_bands(
    app: AppHandle,
    state: State<AppState>,
    mut bands: Vec<ParametricBand>,
) -> PersistedConfig {
    bands.truncate(MAX_PARAMETRIC_BANDS);
    for b in &mut bands {
        b.freq = b.freq.clamp(20.0, 20000.0);
        b.gain_db = b.gain_db.clamp(-18.0, 18.0);
        b.q = b.q.clamp(0.15, 16.0);
    }
    state.shared.update(|s| {
        s.parametric_bands = bands;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn reset_parametric_eq(app: AppHandle, state: State<AppState>) -> PersistedConfig {
    state.shared.update(|s| {
        s.parametric_bands = default_peq();
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_room_size(app: AppHandle, state: State<AppState>, value: f32) -> PersistedConfig {
    state.shared.update(|s| {
        s.room_size = value.clamp(0.0, 1.0);
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_speaker_gain(app: AppHandle, state: State<AppState>, index: usize, gain: f32) -> PersistedConfig {
    state.shared.update(|s| {
        if index < 8 {
            s.speaker_gains_db[index] = gain.clamp(-12.0, 12.0);
            s.profile = Profile::Custom;
        }
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_speaker_angle(app: AppHandle, state: State<AppState>, index: usize, angle: f32) -> PersistedConfig {
    state.shared.update(|s| {
        if index < 7 {
            s.speaker_angles[index] = angle.clamp(-180.0, 180.0);
            s.profile = Profile::Custom;
        }
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn reset_speakers(app: AppHandle, state: State<AppState>) -> PersistedConfig {
    state.shared.update(|s| {
        s.speaker_gains_db = [0.0; 8];
        s.speaker_angles = DEFAULT_ANGLES_71;
        s.room_size = 0.35;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_sofa_path(app: AppHandle, state: State<AppState>, path: String) -> PersistedConfig {
    let trimmed = path.trim();
    let valid = if trimmed.is_empty() {
        true
    } else if trimmed.len() <= 512 && trimmed.bytes().all(|b| b != 0) {
        let p = std::path::Path::new(trimmed);
        let no_parent = !p
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir));
        let is_sofa = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("sofa"))
            .unwrap_or(false);
        no_parent && is_sofa && p.is_file()
    } else {
        false
    };
    if valid {
        state.shared.update(|s| {
            s.sofa_path = trimmed.to_string();
        });
    }
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_test_config(state: State<AppState>, test: TestConfig) -> TestConfig {
    state.shared.update(|s| s.test_config = test);
    test
}

#[tauri::command]
pub fn stop_test(state: State<AppState>) -> TestConfig {
    let mut cfg = state.shared.get().test_config;
    cfg.target = TestTarget::Off;
    state.shared.update(|s| s.test_config = cfg);
    cfg
}

#[tauri::command]
pub fn save_profile(app: AppHandle, state: State<AppState>, name: String) -> PersistedConfig {
    let trimmed = name.trim().to_string();
    if !trimmed.is_empty() {
        let mut current = state.shared.get();
        current.test_config = TestConfig::default();
        let mut list = state.saved_profiles.lock().unwrap();
        if let Some(existing) = list
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(&trimmed))
        {
            existing.name = trimmed;
            existing.settings = current;
        } else {
            list.push(SavedProfile {
                name: trimmed,
                settings: current,
            });
        }
    }
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn load_profile(app: AppHandle, state: State<AppState>, name: String) -> PersistedConfig {
    let found = {
        let list = state.saved_profiles.lock().unwrap();
        list.iter()
            .find(|p| p.name.eq_ignore_ascii_case(&name))
            .map(|p| p.settings.clone())
    };
    if let Some(target) = found {
        state.shared.update(|s| {
            let master = s.master_enabled;
            let test = s.test_config;
            *s = target;
            s.master_enabled = master;
            s.test_config = test;
        });
    }
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn delete_profile(app: AppHandle, state: State<AppState>, name: String) -> PersistedConfig {
    {
        let mut list = state.saved_profiles.lock().unwrap();
        list.retain(|p| !p.name.eq_ignore_ascii_case(&name));
    }
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_theme(app: AppHandle, state: State<AppState>, mut theme: ThemeSettings) -> PersistedConfig {
    theme.window_opacity = theme.window_opacity.clamp(0.25, 1.0);
    theme.panel_opacity = theme.panel_opacity.clamp(0.20, 1.0);
    theme.glow_strength = theme.glow_strength.clamp(0.0, 1.0);
    theme.border_radius = theme.border_radius.clamp(0, 24);
    *state.theme.lock().unwrap() = theme;
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn reset_theme(app: AppHandle, state: State<AppState>) -> PersistedConfig {
    *state.theme.lock().unwrap() = ThemeSettings::default();
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_language(app: AppHandle, state: State<AppState>, language: String) -> PersistedConfig {
    let lang = if language.trim().eq_ignore_ascii_case("en") {
        "en".to_string()
    } else {
        "es".to_string()
    };
    *state.language.lock().unwrap() = lang;
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn open_main_window(app: AppHandle) {
    if let Some(mini) = app.get_webview_window("mini") {
        let _ = mini.hide();
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

#[tauri::command]
pub fn hide_mini_window(app: AppHandle) {
    if let Some(mini) = app.get_webview_window("mini") {
        let _ = mini.hide();
    }
}

#[derive(Serialize, Clone)]
pub struct AudioMeter {
    peak_linear: f32,
    peak_db: f32,
    clipped: bool,
    sofa_loaded: bool,
}

#[tauri::command]
pub fn get_audio_meter(state: State<AppState>) -> AudioMeter {
    let (peak, clipped) = state.shared.take_meter();
    let peak_db = if peak > 0.000001 {
        20.0 * peak.log10()
    } else {
        -96.0
    };
    AudioMeter {
        peak_linear: peak,
        peak_db,
        clipped,
        sofa_loaded: state.shared.is_sofa_loaded(),
    }
}

#[tauri::command]
pub fn get_app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
pub fn quit_app(app: AppHandle, state: State<AppState>) {
    stop_visualizer_inner(&state.vis_running, &state.vis_child);
    let _ = fs::remove_file(socket_path());
    for (_, win) in app.webview_windows() {
        let _ = win.hide();
    }
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(60));
        app_clone.exit(0);
    });
}

#[tauri::command]
pub fn open_project_link(target: String) -> Result<(), String> {
    let url = match target.as_str() {
        "kofi" => "https://ko-fi.com/huaydog19",
        "repo" => "https://github.com/huayodogo19-web/trex-audio-spatial",
        _ => return Err("Enlace no permitido".to_string()),
    };
    std::process::Command::new("xdg-open")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("No se pudo abrir el navegador: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn set_balance_db(app: AppHandle, state: State<AppState>, value: f32) -> PersistedConfig {
    state.shared.update(|s| s.balance_db = value.clamp(-6.0, 6.0));
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_night_mode(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    state.shared.update(|s| {
        s.night_mode = enabled;
        s.profile = Profile::Custom;
    });
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_quantum_frames(
    app: AppHandle,
    state: State<AppState>,
    frames: u32,
) -> PersistedConfig {
    let q = sanitize_quantum_frames(frames);
    let prev = {
        let mut slot = state.quantum_frames.lock().unwrap();
        let old = *slot;
        *slot = q;
        old
    };
    if prev != q {
        let mut eng = state._engine.lock().unwrap();
        eng.stop();
        thread::sleep(Duration::from_millis(120));
        *eng = AudioEngineHandle::start_with_quantum(state.shared.clone(), q);
    }
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn set_call_auto_bypass(
    app: AppHandle,
    state: State<AppState>,
    enabled: bool,
) -> PersistedConfig {
    *state.call_auto_bypass.lock().unwrap() = enabled;
    crate::outputs::sync_call_bypass(&state);
    snapshot_save_emit(&app, &state)
}
