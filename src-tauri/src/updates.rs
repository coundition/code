use crate::addresses;
use serde::Serialize;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::utils::{config::BundleType, platform::bundle_type};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::process::Command;

const DISMISSED: i32 = 126;

#[derive(Default)]
pub struct Updates {
    found: Mutex<Option<Update>>,
    package: Mutex<Option<Vec<u8>>>,
    restart: AtomicBool,
}

#[derive(Serialize)]
pub struct Offer {
    version: String,
    notes: String,
}

#[derive(Clone, Serialize)]
struct Progress {
    received: u64,
    total: Option<u64>,
}

struct Installer {
    program: &'static str,
    option: &'static str,
    ending: &'static str,
}

fn installer(kind: Option<BundleType>) -> Option<Installer> {
    match kind? {
        BundleType::Rpm => Some(Installer { program: "rpm", option: "-U", ending: ".rpm" }),
        BundleType::Deb => Some(Installer { program: "dpkg", option: "-i", ending: ".deb" }),
        _ => None,
    }
}

pub fn supported() -> bool {
    tauri::is_dev() || installer(bundle_type()).is_some()
}

pub async fn check(app: &AppHandle) -> Result<Option<Offer>, String> {
    let mut updater = app.updater_builder();
    if tauri::is_dev() {
        let address = addresses::site("latest.json").parse().map_err(|_| "The update address isn't valid.")?;
        updater = updater.endpoints(vec![address]).map_err(|e| e.to_string())?;
    }
    let updater = updater.build().map_err(|e| e.to_string())?;
    let found = updater.check().await.map_err(|e| e.to_string())?;
    let offer = found.as_ref().map(|update| Offer { version: update.version.clone(), notes: update.body.clone().unwrap_or_default() });
    *app.state::<Updates>().found.lock().unwrap() = found;
    Ok(offer)
}

pub async fn download(app: &AppHandle) -> Result<(), String> {
    if tauri::is_dev() {
        return Ok(());
    }
    let updates = app.state::<Updates>();
    let update = updates.found.lock().unwrap().clone().ok_or("There is no update to download.")?;
    let mut received = 0;
    let mut told = 0;
    let package = update
        .download(
            |size, total| {
                received += size as u64;
                let step = total.map_or(received >> 20, |total| received * 100 / total.max(1));
                if step != told {
                    told = step;
                    let _ = app.emit("app://update", Progress { received, total });
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    *updates.package.lock().unwrap() = Some(package);
    Ok(())
}

pub async fn install(app: &AppHandle) -> Result<bool, String> {
    let installer = installer(bundle_type()).ok_or("This copy can't update itself.")?;
    let updates = app.state::<Updates>();
    let package = updates.package.lock().unwrap().clone().ok_or("The update isn't downloaded yet.")?;
    let mut file = tempfile::Builder::new().prefix("coundition-").suffix(installer.ending).tempfile().map_err(|e| e.to_string())?;
    file.write_all(&package).map_err(|e| e.to_string())?;
    let result = Command::new("pkexec")
        .args([installer.program, installer.option])
        .arg(file.path())
        .output()
        .await
        .map_err(|e| format!("Couldn't ask for your password: {e}"))?;
    outcome(result.status.success(), result.status.code(), &String::from_utf8_lossy(&result.stderr))
}

fn outcome(done: bool, code: Option<i32>, output: &str) -> Result<bool, String> {
    if done || code == Some(DISMISSED) {
        return Ok(done);
    }
    let reason = output.lines().map(str::trim).rfind(|line| !line.is_empty());
    Err(reason.unwrap_or("Your system refused the package.").into())
}

pub fn restart(app: &AppHandle) {
    app.state::<Updates>().restart.store(true, Ordering::Relaxed);
    app.exit(0);
}

pub fn start_again(app: &AppHandle) {
    if !app.state::<Updates>().restart.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(program) = tauri::process::current_binary(&app.env()) {
        let _ = std::process::Command::new(program).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_packages_can_update_themselves() {
        assert_eq!(installer(Some(BundleType::Rpm)).map(|found| found.program), Some("rpm"));
        assert_eq!(installer(Some(BundleType::Deb)).map(|found| found.program), Some("dpkg"));
        assert!(installer(None).is_none());
        assert!(installer(Some(BundleType::AppImage)).is_none());
    }

    #[test]
    fn closing_the_password_window_is_not_an_error() {
        assert_eq!(outcome(true, Some(0), ""), Ok(true));
        assert_eq!(outcome(false, Some(126), "Request dismissed"), Ok(false));
        assert_eq!(outcome(false, Some(1), "error: a\n  python3 is needed\n\n"), Err("python3 is needed".into()));
        assert!(outcome(false, None, "").is_err());
    }
}
