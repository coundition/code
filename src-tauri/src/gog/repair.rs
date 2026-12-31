use super::install::{self, manifest, RESUME_FILE};
use super::auth;
use super::library::Record;
use crate::downloads::{Downloads, Status};
use crate::paths::{write_file, Paths};
use crate::settings;
use std::path::Path;

pub async fn run(paths: &Paths, downloads: &Downloads, id: &str, old: &Record, tell: &impl Fn(Status)) -> Result<(), String> {
    if !manifest(paths, id).is_file() {
        return Err("The list of this game's files is missing. Uninstall the game and install it again.".into());
    }
    auth::credentials(paths).await?;
    if downloads.ended() {
        return Ok(());
    }
    let (folder, parts) = (Path::new(&old.folder), settings::load(paths).parts_at_once.to_string());
    let _ = std::fs::remove_file(folder.join(RESUME_FILE));
    let mut record = String::new();
    let args = ["repair", id, "--platform", "windows", "--build", &old.build, "--path", &old.folder, "--max-workers", &parts];
    let result = install::run(paths, downloads, &args, folder, &mut record, tell).await;
    let _ = write_file(&paths.log("gog", &format!("{id}-download")), record.as_bytes());
    result
}
