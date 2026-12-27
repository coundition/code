use crate::launch;
use crate::library::{self, Game};
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use crate::{epic, gog, icons};
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub struct Shortcuts {
    folders: Vec<PathBuf>,
    program: PathBuf,
}

impl Shortcuts {
    pub fn find() -> Option<Self> {
        let menu = dirs::data_dir()?.join("applications");
        let desktop = dirs::desktop_dir().filter(|folder| folder.is_dir() && Some(folder) != dirs::home_dir().as_ref());
        Some(Shortcuts { folders: [Some(menu), desktop].into_iter().flatten().collect(), program: std::env::current_exe().ok()? })
    }

    pub fn sync(&self, paths: &Paths) -> Result<(), String> {
        library::cached(paths).iter().filter(|game| game.installed.is_some()).try_for_each(|game| self.add(paths, game))
    }

    fn add(&self, paths: &Paths, game: &Game) -> Result<(), String> {
        let icon = paths.icon(game.store.id(), &game.id);
        let new = !icon.exists();
        if new {
            let Some(program) = program(paths, game) else {
                return Ok(());
            };
            let folder = game.installed.as_ref().map(|installed| PathBuf::from(&installed.folder)).unwrap_or_default();
            write_file(&icon, &icons::png(&folder, &game.id, &program))?;
        }
        let text = entry(&self.program, game, &icon);
        for file in self.files(game.store, &game.id) {
            let old = std::fs::read_to_string(&file).ok();
            if (new || old.is_some()) && old.as_ref() != Some(&text) {
                write_file(&file, text.as_bytes())?;
                trust(&file)?;
            }
        }
        Ok(())
    }

    pub fn remove(&self, paths: &Paths, store: Store, id: &str) {
        for file in self.files(store, id).chain([paths.icon(store.id(), id)]) {
            let _ = std::fs::remove_file(file);
        }
    }

    fn files<'a>(&'a self, store: Store, id: &str) -> impl Iterator<Item = PathBuf> + 'a {
        let name = format!("coundition-{}-{id}.desktop", store.id());
        self.folders.iter().map(move |folder| folder.join(&name))
    }
}

pub fn update(paths: &Paths) {
    if let Some(Err(error)) = Shortcuts::find().map(|shortcuts| shortcuts.sync(paths)) {
        eprintln!("Couldn't add the game shortcuts: {error}");
    }
}

fn program(paths: &Paths, game: &Game) -> Option<PathBuf> {
    match game.store {
        Store::Epic => epic::library::program(paths, &game.id),
        Store::Gog => gog::play::prepare(paths, &game.id).ok().map(|launch| launch.program),
    }
}

fn trust(file: &Path) -> Result<(), String> {
    std::fs::set_permissions(file, Permissions::from_mode(0o755)).map_err(|e| format!("Couldn't change {}: {e}", file.display()))?;
    let _ = Command::new("gio")
        .args(["set", "-t", "string"])
        .arg(file)
        .args(["metadata::trusted", "true"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    Ok(())
}

fn entry(program: &Path, game: &Game, icon: &Path) -> String {
    let mut quoted = String::new();
    for c in program.to_string_lossy().chars() {
        match c {
            '"' | '`' | '$' | '\\' => quoted.extend(['\\', c]),
            '%' => quoted.push_str("%%"),
            _ => quoted.push(c),
        }
    }
    let title = game.title.split_whitespace().collect::<Vec<_>>().join(" ");
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nIcon={}\nCategories=Game;\n",
        escape(&title),
        escape(&format!("\"{quoted}\" {} {}", launch::OPTION, game.id)),
        escape(&icon.to_string_lossy()),
    )
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fake() -> (tempfile::TempDir, Paths, Shortcuts) {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let paths = Paths { data: root.join("data"), tools: root.into() };
        let game: Game = serde_json::from_value(json!({ "id": "Catnip", "store": "epic", "title": "Cat\n\\ Nip" })).unwrap();
        library::save(&paths, Store::Epic, &[game]).unwrap();
        let installed = json!({ "Catnip": { "install_path": root, "executable": "Game.exe" } });
        write_file(&paths.epic().join("installed.json"), installed.to_string().as_bytes()).unwrap();
        let shortcuts = Shortcuts { folders: vec![root.join("menu"), root.join("desktop")], program: "/opt/a $b/100%/app".into() };
        (folder, paths, shortcuts)
    }

    #[test]
    fn adds_both_shortcuts_and_removes_them() {
        let (_keep, paths, shortcuts) = fake();
        shortcuts.sync(&paths).unwrap();
        let files: Vec<_> = shortcuts.files(Store::Epic, "Catnip").collect();
        for file in &files {
            let text = std::fs::read_to_string(file).unwrap();
            assert!(text.contains("Name=Cat \\\\ Nip\n"));
            assert!(text.contains("Exec=\"/opt/a \\\\$b/100%%/app\" --play Catnip\n"));
            assert_eq!(std::fs::metadata(file).unwrap().permissions().mode() & 0o777, 0o755);
        }
        shortcuts.remove(&paths, Store::Epic, "Catnip");
        assert!(files.iter().all(|file| !file.exists()) && !paths.icon("epic", "Catnip").exists());
    }

    #[test]
    fn a_deleted_shortcut_stays_deleted_and_the_other_one_follows_the_app() {
        let (_keep, paths, mut shortcuts) = fake();
        shortcuts.sync(&paths).unwrap();
        let files: Vec<_> = shortcuts.files(Store::Epic, "Catnip").collect();
        std::fs::remove_file(&files[1]).unwrap();
        shortcuts.program = "/usr/bin/coundition".into();
        shortcuts.sync(&paths).unwrap();
        assert!(std::fs::read_to_string(&files[0]).unwrap().contains("Exec=\"/usr/bin/coundition\" --play"));
        assert!(!files[1].exists());
    }
}
