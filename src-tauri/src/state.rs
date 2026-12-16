use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::process::{Child};
use std::sync::atomic::{AtomicBool};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use crate::dsp::biquad::{EqFilterType, ParametricBand};
use crate::dsp::chain::{default_quantum_frames, DspSettings, PersistedConfig, Profile, SavedProfile, SharedDspState, SpatialSetting, ThemeSettings};
use crate::pw_node::AudioEngineHandle;

pub struct AppState {
    pub shared: Arc<SharedDspState>,
    pub saved_profiles: Mutex<Vec<SavedProfile>>,
    pub theme: Mutex<ThemeSettings>,
    pub language: Mutex<String>,
    pub autostart: Mutex<bool>,
    pub update_check_enabled: Mutex<bool>,
    pub skipped_update_version: Mutex<String>,
    pub quantum_frames: Mutex<u32>,
    pub call_auto_bypass: Mutex<bool>,
    pub bypassed_call_inputs: Mutex<HashSet<String>>,
    pub vis_running: Arc<AtomicBool>,
    pub vis_child: Arc<Mutex<Option<Child>>>,
    pub selected_player: Mutex<String>,
    pub art_cache: Mutex<(String, String)>,
    pub _engine: Mutex<AudioEngineHandle>,
}

pub(crate) fn config_path() -> Option<PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config/trex-audio-spatial/config.json"))
}

fn legacy_config_path() -> Option<PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config/spatial-audio/config.json"))
}

pub fn socket_path() -> PathBuf {
    if let Ok(runtime) = std::env::var("XDG_RUNTIME_DIR")
        && !runtime.is_empty() {
            return PathBuf::from(runtime).join("trex-audio-spatial.sock");
        }
    PathBuf::from("/tmp/trex-audio-spatial.sock")
}

pub(crate) fn load_config() -> PersistedConfig {
    let Some(path) = config_path() else {
        return PersistedConfig::default();
    };
    let txt = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => {
            let Some(legacy) = legacy_config_path() else {
                return PersistedConfig::default();
            };
            match fs::read_to_string(legacy) {
                Ok(t) => t,
                Err(_) => return PersistedConfig::default(),
            }
        }
    };
    if let Ok(cfg) = serde_json::from_str::<PersistedConfig>(&txt) {
        return cfg;
    }
    if let Ok(old_active) = serde_json::from_str::<DspSettings>(&txt) {
        return PersistedConfig {
            active: old_active,
            saved_profiles: Vec::new(),
            theme: ThemeSettings::default(),
            language: "en".to_string(),
            autostart: false,
            update_check_enabled: false,
            skipped_update_version: String::new(),
            quantum_frames: default_quantum_frames(),
            call_auto_bypass: true,
        };
    }
    PersistedConfig::default()
}

pub(crate) fn save_config(cfg: &PersistedConfig) {
    if let Some(path) = config_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(cfg) {
            let _ = fs::write(path, json);
        }
    }
}

pub(crate) fn build_snapshot(state: &AppState) -> PersistedConfig {
    PersistedConfig {
        active: state.shared.get(),
        saved_profiles: state.saved_profiles.lock().unwrap().clone(),
        theme: state.theme.lock().unwrap().clone(),
        language: state.language.lock().unwrap().clone(),
        autostart: *state.autostart.lock().unwrap(),
        update_check_enabled: *state.update_check_enabled.lock().unwrap(),
        skipped_update_version: state.skipped_update_version.lock().unwrap().clone(),
        quantum_frames: *state.quantum_frames.lock().unwrap(),
        call_auto_bypass: *state.call_auto_bypass.lock().unwrap(),
    }
}

pub(crate) fn snapshot_save_emit(app: &AppHandle, state: &AppState) -> PersistedConfig {
    let cfg = build_snapshot(state);
    save_config(&cfg);
    let _ = app.emit("config-updated", &cfg);
    cfg
}

pub(crate) fn default_peq() -> Vec<ParametricBand> {
    vec![
        ParametricBand { freq: 60.0, gain_db: 0.0, q: 0.75, filter_type: EqFilterType::LowShelf, enabled: true },
        ParametricBand { freq: 250.0, gain_db: 0.0, q: 1.2, filter_type: EqFilterType::Peaking, enabled: true },
        ParametricBand { freq: 1000.0, gain_db: 0.0, q: 1.4, filter_type: EqFilterType::Peaking, enabled: true },
        ParametricBand { freq: 3500.0, gain_db: 0.0, q: 1.4, filter_type: EqFilterType::Peaking, enabled: true },
        ParametricBand { freq: 10000.0, gain_db: 0.0, q: 0.75, filter_type: EqFilterType::HighShelf, enabled: true },
    ]
}

pub(crate) fn profile_label(p: Profile) -> String {
    match p {
        Profile::Game => "Juego",
        Profile::Movie => "Película",
        Profile::Music => "Música",
        Profile::Voice => "Voz",
        Profile::Custom => "Personal",
    }
    .to_string()
}

pub(crate) fn spatial_label(s: SpatialSetting) -> String {
    match s {
        SpatialSetting::Surround71 => "7.1",
        SpatialSetting::Surround51 => "5.1",
        SpatialSetting::Stereo21 => "2.1",
        SpatialSetting::Speakers => "Bocinas",
        SpatialSetting::Monitor => "Monitor",
        SpatialSetting::Bypass => "Directo",
    }
    .to_string()
}
