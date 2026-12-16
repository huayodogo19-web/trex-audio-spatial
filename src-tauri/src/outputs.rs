use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::state::AppState;

#[derive(Serialize, Clone)]
pub struct AudioOutputDevice {
    name: String,
    description: String,
}

#[derive(Serialize, Clone)]
pub struct AudioOutputsState {
    outputs: Vec<AudioOutputDevice>,
    active: String,
}

pub(crate) fn find_spatial_out_inputs() -> Vec<(String, String)> {
    let mut result = Vec::new();
    let Ok(out) = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(["list", "sink-inputs"])
        .output()
    else {
        return result;
    };
    if !out.status.success() {
        return result;
    }
    let txt = String::from_utf8_lossy(&out.stdout);
    let mut cur_id = String::new();
    let mut cur_sink = String::new();
    let mut is_spatial = false;

    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("Sink Input #") {
            if is_spatial && !cur_id.is_empty() {
                result.push((cur_id.clone(), cur_sink.clone()));
            }
            cur_id = rest.trim().to_string();
            cur_sink.clear();
            is_spatial = false;
        } else {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("Sink:") {
                cur_sink = rest.trim().to_string();
            } else if trimmed.contains("node.name") && trimmed.contains("spatial_audio_out") {
                is_spatial = true;
            }
        }
    }
    if is_spatial && !cur_id.is_empty() {
        result.push((cur_id, cur_sink));
    }
    result
}

pub(crate) fn query_audio_outputs() -> AudioOutputsState {
    let mut raw_sinks: Vec<(String, String, String)> = Vec::new();
    if let Ok(out) = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(["list", "sinks"])
        .output()
        && out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            let mut cur_id = String::new();
            let mut cur_name = String::new();
            let mut cur_desc = String::new();
            for line in txt.lines() {
                if let Some(rest) = line.strip_prefix("Sink #") {
                    if !cur_name.is_empty() && !cur_name.contains("spatial_audio") {
                        raw_sinks.push((
                            cur_id.clone(),
                            cur_name.clone(),
                            if cur_desc.is_empty() { cur_name.clone() } else { cur_desc.clone() },
                        ));
                    }
                    cur_id = rest.trim().to_string();
                    cur_name.clear();
                    cur_desc.clear();
                } else {
                    let trimmed = line.trim();
                    if let Some(rest) = trimmed.strip_prefix("Name:") {
                        cur_name = rest.trim().to_string();
                    } else if let Some(rest) = trimmed.strip_prefix("Description:") {
                        cur_desc = rest.trim().to_string();
                    }
                }
            }
            if !cur_name.is_empty() && !cur_name.contains("spatial_audio") {
                raw_sinks.push((
                    cur_id,
                    cur_name.clone(),
                    if cur_desc.is_empty() { cur_name } else { cur_desc },
                ));
            }
        }

    let mut active = String::new();
    let spatial_inputs = find_spatial_out_inputs();
    if let Some((_, sink_id)) = spatial_inputs.first()
        && let Some((_, name, _)) = raw_sinks.iter().find(|(id, _, _)| id == sink_id) {
            active = name.clone();
        }
    if active.is_empty()
        && let Ok(def_out) = Command::new("pactl").args(["get-default-sink"]).output()
            && def_out.status.success() {
                let def = String::from_utf8_lossy(&def_out.stdout).trim().to_string();
                if raw_sinks.iter().any(|(_, n, _)| n == &def) {
                    active = def;
                }
            }
    if active.is_empty()
        && let Some((_, name, _)) = raw_sinks.first() {
            active = name.clone();
        }

    let outputs = raw_sinks
        .into_iter()
        .map(|(_, name, description)| AudioOutputDevice { name, description })
        .collect();
    AudioOutputsState { outputs, active }
}

#[tauri::command]
pub fn list_audio_outputs() -> AudioOutputsState {
    query_audio_outputs()
}

#[tauri::command]
pub fn set_audio_output(sink_name: String) -> AudioOutputsState {
    let target = sink_name.trim();
    let valid_target = !target.is_empty()
        && target.len() <= 160
        && !target.starts_with("-")
        && !target.contains("spatial_audio")
        && target
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-:@/".contains(c));
    if valid_target {
        let spatial_inputs = find_spatial_out_inputs();
        if !spatial_inputs.is_empty() {
            for (input_id, _) in spatial_inputs {
                if input_id.chars().all(|c| c.is_ascii_digit()) {
                    let _ = Command::new("pactl")
                        .args(["move-sink-input", &input_id, target])
                        .status();
                }
            }
        } else {
            let _ = Command::new("pactl")
                .args(["set-default-sink", target])
                .status();
        }
    }
    query_audio_outputs()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallSinkInput {
    id: String,
    sink_id: String,
    app_name: String,
    binary: String,
    media_name: String,
    media_role: String,
    node_name: String,
}

fn strip_quotes(val: &str) -> String {
    let s = val.strip_prefix('"').unwrap_or(val);
    let s = s.strip_suffix('"').unwrap_or(s);
    s.to_string()
}

fn extract_pw_prop(line: &str, key: &str) -> Option<String> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix(key)?;
    let rest = rest.trim_start().strip_prefix('=')?;
    Some(strip_quotes(rest.trim()))
}

fn is_internal_trex_stream(inp: &CallSinkInput) -> bool {
    let nn = inp.node_name.to_ascii_lowercase();
    let bin = inp.binary.to_ascii_lowercase();
    let app = inp.app_name.to_ascii_lowercase();
    nn.contains("spatial_audio_out")
        || nn.contains("spatial_audio_71")
        || bin.contains("trex-audio-spatial")
        || app.contains("t-rex")
}

fn parse_sink_inputs_for_calls(txt: &str) -> Vec<CallSinkInput> {
    let mut out = Vec::new();
    let mut cur: Option<CallSinkInput> = None;

    let flush = |slot: &mut Option<CallSinkInput>, dst: &mut Vec<CallSinkInput>| {
        if let Some(inp) = slot.take()
            && !inp.id.is_empty()
            && !is_internal_trex_stream(&inp)
        {
            dst.push(inp);
        }
    };

    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("Sink Input #") {
            flush(&mut cur, &mut out);
            cur = Some(CallSinkInput {
                id: rest.trim().to_string(),
                sink_id: String::new(),
                app_name: String::new(),
                binary: String::new(),
                media_name: String::new(),
                media_role: String::new(),
                node_name: String::new(),
            });
            continue;
        }
        let Some(inp) = cur.as_mut() else {
            continue;
        };
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Sink:") {
            inp.sink_id = rest.trim().to_string();
        } else if let Some(v) = extract_pw_prop(trimmed, "application.name") {
            inp.app_name = v;
        } else if let Some(v) = extract_pw_prop(trimmed, "application.process.binary") {
            inp.binary = v;
        } else if let Some(v) = extract_pw_prop(trimmed, "media.name") {
            inp.media_name = v;
        } else if let Some(v) = extract_pw_prop(trimmed, "media.role") {
            inp.media_role = v;
        } else if let Some(v) = extract_pw_prop(trimmed, "node.name") {
            inp.node_name = v;
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn is_call_stream(inp: &CallSinkInput) -> bool {
    let role = inp.media_role.trim().to_ascii_lowercase();
    if role == "phone" || role == "communication" {
        return true;
    }
    let haystacks = [
        inp.binary.to_ascii_lowercase(),
        inp.app_name.to_ascii_lowercase(),
        inp.media_name.to_ascii_lowercase(),
        inp.node_name.to_ascii_lowercase(),
    ];
    const CALL_PATTERNS: [&str; 10] = [
        "discord",
        "vesktop",
        "zoom",
        "teams",
        "webrtc",
        "mumble",
        "teamspeak",
        "skype",
        "google meet",
        "jitsi",
    ];
    haystacks
        .iter()
        .any(|h| !h.is_empty() && CALL_PATTERNS.iter().any(|p| h.contains(p)))
}

fn query_sink_id_map() -> (HashMap<String, String>, bool) {
    let mut id_to_name = HashMap::new();
    let mut has_spatial = false;

    if let Ok(out) = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(["list", "short", "sinks"])
        .output()
        && out.status.success()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let id = parts[0].to_string();
                let name = parts[1].to_string();
                if name == "spatial_audio_71" {
                    has_spatial = true;
                }
                id_to_name.insert(id, name);
            }
        }
    }
    (id_to_name, has_spatial)
}

pub(crate) fn sync_call_bypass(state: &AppState) {
    let enabled = *state.call_auto_bypass.lock().unwrap();
    let physical_sink = query_audio_outputs().active;
    let valid_physical = !physical_sink.is_empty()
        && physical_sink.len() <= 160
        && !physical_sink.starts_with('-')
        && !physical_sink.contains("spatial_audio")
        && physical_sink
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-:@/+".contains(c));

    let Ok(out) = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(["list", "sink-inputs"])
        .output()
    else {
        return;
    };
    if !out.status.success() {
        return;
    }

    let inputs = parse_sink_inputs_for_calls(&String::from_utf8_lossy(&out.stdout));
    let (id_to_name, has_spatial) = query_sink_id_map();
    let live_ids: HashSet<String> = inputs.iter().map(|i| i.id.clone()).collect();

    let mut tracked = state.bypassed_call_inputs.lock().unwrap();
    tracked.retain(|id| live_ids.contains(id));

    for inp in &inputs {
        if !inp.id.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let current_sink = id_to_name
            .get(&inp.sink_id)
            .map(String::as_str)
            .unwrap_or("");

        if enabled && is_call_stream(inp) {
            if valid_physical && current_sink != physical_sink {
                let _ = Command::new("pactl")
                    .args(["move-sink-input", &inp.id, &physical_sink])
                    .status();
            }
            tracked.insert(inp.id.clone());
        } else if tracked.remove(&inp.id) && has_spatial && current_sink != "spatial_audio_71" {
            let _ = Command::new("pactl")
                .args(["move-sink-input", &inp.id, "spatial_audio_71"])
                .status();
        }
    }
}

pub(crate) fn start_call_bypass_monitor(app: AppHandle) {
    thread::Builder::new()
        .name("trex-pw-call-bypass".into())
        .spawn(move || {
            thread::sleep(Duration::from_millis(1200));
            if let Some(state) = app.try_state::<AppState>() {
                sync_call_bypass(&state);
            }

            let mut last_event_at = Instant::now() - Duration::from_secs(1);

            loop {
                let child = Command::new("pactl")
                    .env("LC_ALL", "C")
                    .arg("subscribe")
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn();

                let Ok(mut child) = child else {
                    thread::sleep(Duration::from_secs(4));
                    continue;
                };

                if let Some(stdout) = child.stdout.take() {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        if !line.contains(" on sink-input ") && !line.contains(" on sink ") {
                            continue;
                        }
                        if last_event_at.elapsed() < Duration::from_millis(250) {
                            continue;
                        }
                        last_event_at = Instant::now();
                        thread::sleep(Duration::from_millis(100));

                        if let Some(state) = app.try_state::<AppState>() {
                            sync_call_bypass(&state);
                        }
                    }
                }

                let _ = child.wait();
                thread::sleep(Duration::from_secs(3));
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_llamadas_y_filtra_salida_interna() {
        let sample = r#"Sink Input #41
    Sink: 10
    Properties:
        application.name = "Discord"
        application.process.binary = "Discord"
        media.name = "Voice"

Sink Input #42
    Sink: 12
    Properties:
        application.name = "T-REX Audio Spatial"
        node.name = "spatial_audio_out"

Sink Input #43
    Sink: 10
    Properties:
        application.name = "Brave"
        media.name = "Google Meet - WebRTC"

Sink Input #44
    Sink: 10
    Properties:
        application.name = "Spotify"
        media.role = "music"
"#;
        let parsed = parse_sink_inputs_for_calls(sample);
        assert_eq!(parsed.len(), 3);
        assert!(is_call_stream(&parsed[0]));
        assert!(is_call_stream(&parsed[1]));
        assert!(!is_call_stream(&parsed[2]));
    }
}
