pub mod dsp;
pub mod pw_node;

mod autostart;
mod commands;
mod ipc;
mod media;
mod outputs;
mod state;
mod updates;
mod visualizer;

pub use state::socket_path;

use std::collections::HashSet;
use std::io::{Write};
use std::os::unix::net::{UnixStream};
use std::sync::atomic::{AtomicBool};
use std::sync::{Arc, Mutex};
use tauri::{Manager, WindowEvent};
use crate::dsp::chain::{SharedDspState};
use crate::outputs::start_call_bypass_monitor;
use crate::pw_node::{sanitize_quantum_frames, AudioEngineHandle};
use crate::autostart::sync_autostart_file;
use crate::ipc::{start_ipc_server};
use crate::state::{AppState, load_config};
use crate::visualizer::stop_visualizer_inner;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Instancia unica: si ya corre en segundo plano, muestra la ventana existente y sale
    let sock = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&sock) {
        let _ = stream.write_all(b"show\n");
        let _ = stream.flush();
        return;
    }

    let initial = load_config();
    if initial.autostart {
        sync_autostart_file(true);
    }
    let initial_quantum = sanitize_quantum_frames(initial.quantum_frames);
    let shared = Arc::new(SharedDspState::new(initial.active));
    let engine = AudioEngineHandle::start_with_quantum(shared.clone(), initial_quantum);

    tauri::Builder::default()
        .manage(AppState {
            shared,
            saved_profiles: Mutex::new(initial.saved_profiles),
            theme: Mutex::new(initial.theme),
            language: Mutex::new(initial.language),
            autostart: Mutex::new(initial.autostart),
            update_check_enabled: Mutex::new(initial.update_check_enabled),
            skipped_update_version: Mutex::new(initial.skipped_update_version),
            quantum_frames: Mutex::new(initial_quantum),
            call_auto_bypass: Mutex::new(initial.call_auto_bypass),
            bypassed_call_inputs: Mutex::new(HashSet::new()),
            vis_running: Arc::new(AtomicBool::new(false)),
            vis_child: Arc::new(Mutex::new(None)),
            selected_player: Mutex::new(String::new()),
            art_cache: Mutex::new((String::new(), String::new())),
            _engine: Mutex::new(engine),
        })
        .setup(|app| {
            start_ipc_server(app.handle().clone());
            start_call_bypass_monitor(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Some(state) = window.try_state::<AppState>() {
                    stop_visualizer_inner(&state.vis_running, &state.vis_child);
                }
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::set_profile,
            commands::set_master,
            commands::set_master_volume,
            commands::set_balance_db,
            commands::set_night_mode,
            commands::set_spatial,
            commands::set_headphone,
            commands::set_intensity,
            commands::set_loudness,
            commands::set_dialogue,
            commands::set_leveler,
            commands::set_eq_enabled,
            commands::set_auto_preamp,
            commands::set_eq_mode,
            commands::set_eq_band,
            commands::reset_eq,
            commands::set_parametric_bands,
            commands::reset_parametric_eq,
            commands::set_room_size,
            commands::set_speaker_gain,
            commands::set_speaker_angle,
            commands::reset_speakers,
            commands::set_sofa_path,
            commands::set_test_config,
            commands::stop_test,
            commands::save_profile,
            commands::load_profile,
            commands::delete_profile,
            commands::set_theme,
            commands::reset_theme,
            commands::set_language,
            autostart::set_autostart,
            updates::set_update_check_enabled,
            updates::skip_update_version,
            updates::check_for_updates,
            updates::open_update_url,
            media::get_media_state,
            media::media_control,
            media::media_seek,
            media::set_system_volume,
            media::toggle_system_mute,
            visualizer::set_visualizer_active,
            media::set_media_player,
            outputs::list_audio_outputs,
            outputs::set_audio_output,
            commands::get_audio_meter,
            commands::get_app_version,
            commands::open_main_window,
            commands::hide_mini_window,
            commands::quit_app,
            commands::open_project_link,
            commands::set_quantum_frames,
            commands::set_call_auto_bypass,
        ])
        .run(tauri::generate_context!())
        .expect("Error al ejecutar T-REX AUDIO SPATIAL");
}
