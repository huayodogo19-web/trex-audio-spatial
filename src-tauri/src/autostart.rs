use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, State};
use crate::dsp::chain::{PersistedConfig};
use crate::state::{AppState, snapshot_save_emit};

pub(crate) fn autostart_file_path() -> Option<PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config/autostart/trex-audio-spatial.desktop"))
}

pub(crate) fn resolve_exec_path() -> String {
    if let Ok(home) = std::env::var("HOME") {
        let local_bin = PathBuf::from(&home).join(".local/bin/trex-audio-spatial");
        if local_bin.exists() {
            return local_bin.to_string_lossy().to_string();
        }
    }
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "trex-audio-spatial".to_string())
}

pub(crate) fn resolve_icon_path() -> String {
    if let Ok(home) = std::env::var("HOME") {
        let local_icon = PathBuf::from(&home)
            .join(".local/share/icons/hicolor/512x512/apps/trex-audio-spatial.png");
        if local_icon.exists() {
            return local_icon.to_string_lossy().to_string();
        }
    }
    "trex-audio-spatial".to_string()
}

pub(crate) fn sync_autostart_file(enabled: bool) {
    let Some(path) = autostart_file_path() else {
        return;
    };
    if enabled {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let exec_path = resolve_exec_path();
        let icon_path = resolve_icon_path();
        let content = format!(
            "[Desktop Entry]\nType=Application\nName=T-REX AUDIO SPATIAL\nComment=Motor de Audio Espacial 7.1 y EQ Pro (1.3.1)\nExec={}\nIcon={}\nTerminal=false\nCategories=AudioVideo;Audio;Mixer;\nX-GNOME-Autostart-enabled=true\n",
            exec_path, icon_path
        );
        let _ = fs::write(path, content);
    } else {
        let _ = fs::remove_file(path);
    }
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    *state.autostart.lock().unwrap() = enabled;
    sync_autostart_file(enabled);
    snapshot_save_emit(&app, &state)
}
