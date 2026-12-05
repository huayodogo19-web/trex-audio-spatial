use std::process::{Command};
use serde::Serialize;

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
    {
        if out.status.success() {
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
    }

    let mut active = String::new();
    let spatial_inputs = find_spatial_out_inputs();
    if let Some((_, sink_id)) = spatial_inputs.first() {
        if let Some((_, name, _)) = raw_sinks.iter().find(|(id, _, _)| id == sink_id) {
            active = name.clone();
        }
    }
    if active.is_empty() {
        if let Ok(def_out) = Command::new("pactl").args(["get-default-sink"]).output() {
            if def_out.status.success() {
                let def = String::from_utf8_lossy(&def_out.stdout).trim().to_string();
                if raw_sinks.iter().any(|(_, n, _)| n == &def) {
                    active = def;
                }
            }
        }
    }
    if active.is_empty() {
        if let Some((_, name, _)) = raw_sinks.first() {
            active = name.clone();
        }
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
