use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener};
use std::thread;
use tauri::{AppHandle, Manager};
use crate::dsp::chain::{DspSettings, Profile};
use crate::state::{AppState, socket_path, snapshot_save_emit, profile_label, spatial_label};
use crate::visualizer::{stop_visualizer_inner};

pub(crate) fn handle_ipc_command(app: &AppHandle, raw: &str) -> String {
    let cmd = raw.trim();
    let state = app.state::<AppState>();

    if cmd == "status" {
        let s = state.shared.get();
        let on = s.master_enabled;
        let text = if on {
            format!("󰕾 T-REX {}", spatial_label(s.spatial))
        } else {
            "󰖁 T-REX OFF".to_string()
        };
        let tooltip = format!(
            "T-REX AUDIO SPATIAL v{}\nEstado: {}\nModo: {} · Preset: {}\nClic izq: Mini panel · Clic der: Encender/Apagar",
            env!("CARGO_PKG_VERSION"),
            if on { "ENCENDIDO" } else { "APAGADO" },
            spatial_label(s.spatial),
            profile_label(s.profile)
        );
        let payload = serde_json::json!({
            "text": text,
            "tooltip": tooltip,
            "class": if on { "on" } else { "off" }
        });
        return format!("{}\n", payload);
    }

    if cmd == "toggle" {
        state.shared.update(|s| s.master_enabled = !s.master_enabled);
        let _ = snapshot_save_emit(app, &state);
        return "ok\n".to_string();
    }

    if cmd == "show" {
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.unminimize();
            let _ = win.show();
            let _ = win.set_focus();
        }
        return "ok\n".to_string();
    }

    if cmd == "mini" {
        if let Some(win) = app.get_webview_window("mini") {
            let visible = win.is_visible().unwrap_or(false);
            if visible {
                let _ = win.hide();
            } else {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }
        return "ok\n".to_string();
    }

    if let Some(name) = cmd.strip_prefix("preset:") {
        let target = name.trim();
        let built_in = match target.to_lowercase().as_str() {
            "game" | "juego" => Some(Profile::Game),
            "movie" | "pelicula" | "película" => Some(Profile::Movie),
            "music" | "musica" | "música" => Some(Profile::Music),
            "voice" | "voz" => Some(Profile::Voice),
            _ => None,
        };
        if let Some(prof) = built_in {
            state.shared.update(|s| {
                let master = s.master_enabled;
                let hp = s.headphone_type;
                let vol = s.master_volume_db;
                let sofa = s.sofa_path.clone();
                let test = s.test_config;
                *s = DspSettings::for_profile(prof);
                s.master_enabled = master;
                s.headphone_type = hp;
                s.master_volume_db = vol;
                s.sofa_path = sofa;
                s.test_config = test;
            });
            let _ = snapshot_save_emit(app, &state);
            return "ok\n".to_string();
        }
        let saved = {
            let list = state.saved_profiles.lock().unwrap();
            list.iter()
                .find(|p| p.name.eq_ignore_ascii_case(target))
                .map(|p| p.settings.clone())
        };
        if let Some(found) = saved {
            state.shared.update(|s| {
                let master = s.master_enabled;
                let test = s.test_config;
                *s = found;
                s.master_enabled = master;
                s.test_config = test;
            });
            let _ = snapshot_save_emit(app, &state);
            return "ok\n".to_string();
        }
        return "not_found\n".to_string();
    }

    if cmd == "quit" {
        if let Some(st) = app.try_state::<AppState>() {
            stop_visualizer_inner(&st.vis_running, &st.vis_child);
        }
        let _ = fs::remove_file(socket_path());
        for (_, win) in app.webview_windows() {
            let _ = win.hide();
        }
        let app_clone = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(60));
            app_clone.exit(0);
        });
        return "bye\n".to_string();
    }

    "unknown\n".to_string()
}

pub(crate) fn start_ipc_server(app: AppHandle) {
    let path = socket_path();
    let _ = fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        eprintln!("[T-REX] No se pudo crear socket IPC en {:?}", path);
        return;
    };

    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(&stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() {
                let resp = handle_ipc_command(&app, &line);
                let mut writer = &stream;
                let _ = writer.write_all(resp.as_bytes());
                let _ = writer.flush();
            }
        }
    });
}
