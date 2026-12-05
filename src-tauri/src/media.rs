use std::fs;
use std::process::{Command};
use std::sync::{Mutex};
use serde::Serialize;
use tauri::{State};
use crate::state::{AppState};

#[derive(Serialize, Clone)]
pub struct MediaState {
    status: String,
    title: String,
    artist: String,
    album: String,
    art_url: String,
    player: String,
    players: Vec<String>,
    selected_player: String,
    volume: u32,
    muted: bool,
    has_player: bool,
    position: f64,
    duration: f64,
}

pub(crate) fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push_str("=");
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push_str("=");
        }
    }
    out
}

pub(crate) fn detect_image_mime(bytes: &[u8]) -> &str {
    if bytes.len() >= 4 && bytes[0] == 137 && bytes[1] == 80 && bytes[2] == 78 && bytes[3] == 71 {
        "image/png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.len() >= 3 && &bytes[0..3] == b"GIF" {
        "image/gif"
    } else {
        "image/jpeg"
    }
}

pub(crate) fn percent_decode_path(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 37 && i + 2 < bytes.len() {
            if let Ok(s) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(s, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub(crate) fn resolve_art_url(raw: &str, cache: &Mutex<(String, String)>) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("data:") {
        return trimmed.to_string();
    }
    if let Ok(guard) = cache.lock() {
        if guard.0 == trimmed && !guard.1.is_empty() {
            return guard.1.clone();
        }
    }

    let mut resolved = String::new();
    if let Some(rest) = trimmed.strip_prefix("file://") {
        let decoded = percent_decode_path(rest);
        if let Ok(meta) = fs::metadata(&decoded) {
            if meta.len() > 0 && meta.len() <= 3 * 1024 * 1024 {
                if let Ok(bytes) = fs::read(&decoded) {
                    let mime = detect_image_mime(&bytes);
                    resolved = format!("data:{};base64,{}", mime, base64_encode(&bytes));
                }
            }
        }
    } else if (trimmed.starts_with("http://") || trimmed.starts_with("https://"))
        && trimmed.len() <= 2048
        && !trimmed.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        if let Ok(out) = Command::new("curl")
            .args([
                "-fsSL",
                "--proto",
                "=http,https",
                "--max-redirs",
                "3",
                "--max-time",
                "3",
                "--max-filesize",
                "3145728",
                "--",
                trimmed,
            ])
            .output()
        {
            if out.status.success() && !out.stdout.is_empty() {
                let mime = detect_image_mime(&out.stdout);
                resolved = format!("data:{};base64,{}", mime, base64_encode(&out.stdout));
            }
        }
        if resolved.is_empty() {
            resolved = trimmed.to_string();
        }
    }

    if !resolved.is_empty() {
        if let Ok(mut guard) = cache.lock() {
            *guard = (trimmed.to_string(), resolved.clone());
        }
    }
    resolved
}

pub(crate) fn read_system_volume() -> (u32, bool) {
    if let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            let muted = txt.contains("MUTED");
            for tok in txt.split_whitespace() {
                if let Ok(v) = tok.parse::<f32>() {
                    let pct = (v * 100.0).round().clamp(0.0, 150.0) as u32;
                    return (pct, muted);
                }
            }
        }
    }
    (100, false)
}

pub(crate) fn list_mpris_players() -> Vec<String> {
    if let Ok(out) = Command::new("playerctl").arg("-l").output() {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
        }
    }
    Vec::new()
}

pub(crate) fn query_media_state(selected: &str, art_cache: &Mutex<(String, String)>) -> MediaState {
    let (volume, muted) = read_system_volume();
    let players = list_mpris_players();
    let target_player = if !selected.is_empty() && players.iter().any(|p| p == selected) {
        Some(selected)
    } else {
        None
    };

    let mut state = MediaState {
        status: "Stopped".to_string(),
        title: String::new(),
        artist: String::new(),
        album: String::new(),
        art_url: String::new(),
        player: String::new(),
        players,
        selected_player: target_player.unwrap_or("").to_string(),
        volume,
        muted,
        has_player: false,
        position: 0.0,
        duration: 0.0,
    };

    let mut meta_cmd = Command::new("playerctl");
    if let Some(p) = target_player {
        meta_cmd.args(["-p", p]);
    }
    meta_cmd.args([
        "metadata",
        "--format",
        "{{status}}|||{{title}}|||{{artist}}|||{{album}}|||{{mpris:artUrl}}|||{{playerName}}|||{{mpris:length}}",
    ]);

    if let Ok(out) = meta_cmd.output() {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            let line = txt.lines().next().unwrap_or("");
            if !line.is_empty() {
                let parts: Vec<&str> = line.split("|||").collect();
                state.has_player = true;
                if let Some(v) = parts.first() {
                    state.status = (*v).to_string();
                }
                if let Some(v) = parts.get(1) {
                    state.title = (*v).to_string();
                }
                if let Some(v) = parts.get(2) {
                    state.artist = (*v).to_string();
                }
                if let Some(v) = parts.get(3) {
                    state.album = (*v).to_string();
                }
                if let Some(v) = parts.get(4) {
                    state.art_url = resolve_art_url(v, art_cache);
                }
                if let Some(v) = parts.get(5) {
                    state.player = (*v).to_string();
                }
                if let Some(v) = parts.get(6) {
                    if let Ok(us) = v.trim().parse::<f64>() {
                        if us > 0.0 {
                            state.duration = us / 1_000_000.0;
                        }
                    }
                }
            }
        }
    }

    if state.has_player {
        let mut pos_cmd = Command::new("playerctl");
        if let Some(p) = target_player {
            pos_cmd.args(["-p", p]);
        }
        if let Ok(pos_out) = pos_cmd.arg("position").output() {
            if pos_out.status.success() {
                if let Ok(pos) = String::from_utf8_lossy(&pos_out.stdout).trim().parse::<f64>() {
                    state.position = if state.duration > 0.0 {
                        pos.clamp(0.0, state.duration)
                    } else {
                        pos.max(0.0)
                    };
                }
            }
        }
    }
    state
}

#[tauri::command]
pub fn get_media_state(state: State<AppState>) -> MediaState {
    let sel = state.selected_player.lock().unwrap().clone();
    query_media_state(&sel, &state.art_cache)
}

#[tauri::command]
pub fn set_media_player(state: State<AppState>, player: String) -> MediaState {
    let cleaned = player.trim().to_string();
    *state.selected_player.lock().unwrap() = cleaned.clone();
    query_media_state(&cleaned, &state.art_cache)
}

#[tauri::command]
pub fn media_control(state: State<AppState>, action: String) -> MediaState {
    let sel = state.selected_player.lock().unwrap().clone();
    let arg = match action.as_str() {
        "play-pause" => Some("play-pause"),
        "next" => Some("next"),
        "previous" => Some("previous"),
        _ => None,
    };
    if let Some(cmd) = arg {
        let mut c = Command::new("playerctl");
        if is_safe_player_name(&sel) {
            c.args(["-p", &sel]);
        }
        let _ = c.arg(cmd).status();
        std::thread::sleep(std::time::Duration::from_millis(90));
    }
    query_media_state(&sel, &state.art_cache)
}

#[tauri::command]
pub fn media_seek(state: State<AppState>, seconds: f64) -> MediaState {
    let sel = state.selected_player.lock().unwrap().clone();
    let target = seconds.max(0.0);
    let mut c = Command::new("playerctl");
    if is_safe_player_name(&sel) {
        c.args(["-p", &sel]);
    }
    let _ = c.args(["position", &format!("{:.2}", target)]).status();
    std::thread::sleep(std::time::Duration::from_millis(70));
    query_media_state(&sel, &state.art_cache)
}

#[tauri::command]
pub fn set_system_volume(state: State<AppState>, percent: u32) -> MediaState {
    let clamped = percent.clamp(0, 150);
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "0"])
        .status();
    let _ = Command::new("wpctl")
        .args([
            "set-volume",
            "-l",
            "1.5",
            "@DEFAULT_AUDIO_SINK@",
            &format!("{}%", clamped),
        ])
        .status();
    let sel = state.selected_player.lock().unwrap().clone();
    query_media_state(&sel, &state.art_cache)
}

#[tauri::command]
pub fn toggle_system_mute(state: State<AppState>) -> MediaState {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .status();
    let sel = state.selected_player.lock().unwrap().clone();
    query_media_state(&sel, &state.art_cache)
}

fn is_safe_player_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with("-")
        && s.chars().all(|c| c.is_ascii_alphanumeric() || "._-:".contains(c))
}
