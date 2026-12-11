use serde::Serialize;
use std::process::{Command, Stdio};
use tauri::{AppHandle, State};

use crate::dsp::chain::PersistedConfig;
use crate::state::{snapshot_save_emit, AppState};

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/huayodogo19-web/trex-audio-spatial/releases/latest";
const ALLOWED_RELEASE_PREFIX: &str =
    "https://github.com/huayodogo19-web/trex-audio-spatial/releases";

#[derive(Clone, Debug, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub update_available: bool,
    pub skipped: bool,
}

pub(crate) fn normalize_version(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

pub(crate) fn parse_semver_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = normalize_version(raw);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split(".");
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub(crate) fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver_tuple(current), parse_semver_tuple(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

pub(crate) fn evaluate_release(
    current: &str,
    latest_tag: &str,
    release_url: &str,
    skipped_version: &str,
) -> UpdateCheckResult {
    let cur = normalize_version(current);
    let lat = normalize_version(latest_tag);
    let newer = is_newer_version(&cur, &lat);
    let skipped = !lat.is_empty() && normalize_version(skipped_version) == lat;
    UpdateCheckResult {
        current_version: cur,
        latest_version: lat,
        release_url: release_url.to_string(),
        update_available: newer && !skipped,
        skipped: newer && skipped,
    }
}

fn fetch_latest_release() -> Result<(String, String), String> {
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--max-time",
            "6",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: trex-audio-spatial",
            LATEST_RELEASE_API,
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("No se pudo ejecutar curl: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "No se pudo consultar GitHub Releases (codigo {})",
            output.status.code().unwrap_or(-1)
        ));
    }

    let body: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Respuesta JSON invalida de GitHub: {}", e))?;

    let tag = body
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "GitHub no devolvio tag_name".to_string())?
        .to_string();

    let url = body
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|u| u.starts_with(ALLOWED_RELEASE_PREFIX))
        .unwrap_or(ALLOWED_RELEASE_PREFIX)
        .to_string();

    Ok((tag, url))
}

#[tauri::command]
pub fn set_update_check_enabled(
    app: AppHandle,
    state: State<AppState>,
    enabled: bool,
) -> PersistedConfig {
    *state.update_check_enabled.lock().unwrap() = enabled;
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub fn skip_update_version(
    app: AppHandle,
    state: State<AppState>,
    version: String,
) -> PersistedConfig {
    *state.skipped_update_version.lock().unwrap() = normalize_version(&version);
    snapshot_save_emit(&app, &state)
}

#[tauri::command]
pub async fn check_for_updates(
    state: State<'_, AppState>,
    manual: bool,
) -> Result<UpdateCheckResult, String> {
    let enabled = *state.update_check_enabled.lock().unwrap();
    if !manual && !enabled {
        let cur = normalize_version(env!("CARGO_PKG_VERSION"));
        return Ok(UpdateCheckResult {
            current_version: cur.clone(),
            latest_version: cur,
            release_url: ALLOWED_RELEASE_PREFIX.to_string(),
            update_available: false,
            skipped: false,
        });
    }

    let skipped_ver = state.skipped_update_version.lock().unwrap().clone();
    let (tag, url) = tauri::async_runtime::spawn_blocking(fetch_latest_release)
        .await
        .map_err(|e| format!("Error interno al comprobar actualizaciones: {}", e))??;

    Ok(evaluate_release(
        env!("CARGO_PKG_VERSION"),
        &tag,
        &url,
        &skipped_ver,
    ))
}

#[tauri::command]
pub fn open_update_url(url: String) -> Result<(), String> {
    if !url.starts_with(ALLOWED_RELEASE_PREFIX) {
        return Err("URL de lanzamiento no permitida".to_string());
    }
    Command::new("xdg-open")
        .arg(&url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("No se pudo abrir el navegador: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_detecta_version_mas_nueva_con_prefijo_v() {
        assert!(is_newer_version("1.0.1", "v1.1.0"));
        assert!(is_newer_version("1.0.1", "1.0.2"));
        assert!(!is_newer_version("1.1.0", "v1.0.9"));
        assert!(!is_newer_version("1.1.0", "v1.1.0"));
    }

    #[test]
    fn semver_ignora_sufijos_prerelease_sin_fallar() {
        assert_eq!(parse_semver_tuple("v1.2.3-rc.1"), Some((1, 2, 3)));
        assert!(is_newer_version("1.2.2", "v1.2.3-beta.1"));
    }

    #[test]
    fn version_omitida_oculta_aviso() {
        let res = evaluate_release("1.0.1", "v1.1.0", ALLOWED_RELEASE_PREFIX, "1.1.0");
        assert!(!res.update_available);
        assert!(res.skipped);
    }

    #[test]
    fn version_nueva_no_omitida_activa_indicador() {
        let res = evaluate_release("1.0.1", "v1.1.0", ALLOWED_RELEASE_PREFIX, "1.0.2");
        assert!(res.update_available);
        assert!(!res.skipped);
        assert_eq!(res.latest_version, "1.1.0");
    }
}
