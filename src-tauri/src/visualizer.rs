use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Emitter, State};
use crate::state::{AppState};

pub(crate) fn cava_config_path() -> PathBuf {
    if let Ok(runtime) = std::env::var("XDG_RUNTIME_DIR") {
        if !runtime.is_empty() {
            return PathBuf::from(runtime).join("trex-cava.conf");
        }
    }
    PathBuf::from("/tmp/trex-cava.conf")
}

pub(crate) fn stop_visualizer_inner(running: &Arc<AtomicBool>, child_slot: &Arc<Mutex<Option<Child>>>) {
    running.store(false, Ordering::SeqCst);
    if let Ok(mut guard) = child_slot.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[tauri::command]
pub fn set_visualizer_active(app: AppHandle, state: State<AppState>, active: bool) {
    if !active {
        stop_visualizer_inner(&state.vis_running, &state.vis_child);
        return;
    }
    if state.vis_running.swap(true, Ordering::SeqCst) {
        return;
    }

    let cfg_path = cava_config_path();
    let cava_cfg = "[general]\nframerate = 45\nbars = 36\nautosens = 1\n\n[output]\nmethod = raw\nraw_target = /dev/stdout\ndata_format = ascii\nascii_max_range = 100\nbar_delimiter = 59\nframe_delimiter = 10\n\n[smoothing]\nmonstercat = 1\nwaves = 0\ngravity = 130\n";
    let _ = fs::write(&cfg_path, cava_cfg);

    let running = state.vis_running.clone();
    let child_slot = state.vis_child.clone();

    thread::spawn(move || {
        let spawn_res = Command::new("cava")
            .arg("-p")
            .arg(&cfg_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();

        let Ok(mut child) = spawn_res else {
            running.store(false, Ordering::SeqCst);
            return;
        };

        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            running.store(false, Ordering::SeqCst);
            return;
        };

        if let Ok(mut guard) = child_slot.lock() {
            *guard = Some(child);
        }

        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            if !running.load(Ordering::SeqCst) {
                break;
            }
            let Ok(txt) = line else {
                break;
            };
            let bars: Vec<u8> = txt
                .split(";")
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.trim().parse::<u8>().ok())
                .collect();
            if !bars.is_empty() {
                let _ = app.emit("cava-frame", &bars);
            }
        }

        stop_visualizer_inner(&running, &child_slot);
    });
}
