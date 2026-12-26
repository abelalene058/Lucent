//! Self-update is disabled in this audited fork build so the app never downloads
//! or executes external installers from upstream releases.

use tauri::AppHandle;

/// Always reports that the current build is up to date.
pub async fn check(_app: &AppHandle) -> Result<Option<String>, String> {
    Ok(None)
}
