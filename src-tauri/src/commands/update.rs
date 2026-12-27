use super::Answer;
use crate::runner::Sessions;
use crate::updates::{self, Kind, Offer};
use tauri::{AppHandle, State};

#[tauri::command]
pub fn update_kind() -> Option<Kind> {
    updates::kind()
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Answer<Option<Offer>> {
    updates::check(&app).await
}

#[tauri::command]
pub async fn update_download(app: AppHandle) -> Answer<()> {
    updates::download(&app).await
}

#[tauri::command]
pub async fn update_install(app: AppHandle, sessions: State<'_, Sessions>) -> Answer<bool> {
    if !sessions.active().is_empty() {
        return Err("Close your game first.".into());
    }
    let installed = updates::install(&app).await?;
    if installed {
        updates::restart(&app);
    }
    Ok(installed)
}
