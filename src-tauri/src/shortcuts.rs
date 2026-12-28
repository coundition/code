use crate::launch;
use crate::library::{self, Game};
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use crate::{epic, fixes, gog, icons, system};
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub struct Shortcuts {
    folders: Vec<PathBuf>,
    program: PathBuf,
}

impl Shortcuts {
    pub fn find() -> Option<Self> {
        let menu = dirs::data_dir()?.join("applications");
        let desktop = dirs::desktop_dir().filter(|folder| folder.is_dir() && Some(folder) != dirs::home_dir().as_ref());
        Some(Shortcuts { folders: [Some(menu), desktop].into_iter().flatten().collect(), program: system::program()? })
    }

    pub fn exists(&self, store: Store, id: &str) -> bool {
        self.files(store, id).any(|file| file.exists())
    }

    pub fn add(&self, paths: &Paths, game: &Game) -> Result<(), String> {
        add_icon(paths, game)?;
        let text = self.entry(paths, game);
        self.files(game.store, &game.id).try_for_each(|file| write(&file, &text))?;
        let _ = std::fs::remove_file(self.hidden(game.store, &game.id));
        Ok(())
    }

    fn name_window(&self, paths: &Paths, game: &Game) -> Result<(), String> {
        if !paths.icon(game.store.id(), &game.id).exists() {
            add_icon(paths, game)?;
        }
        let text = self.entry(paths, game);
        match self.files(game.store, &game.id).next().filter(|menu| menu.exists()) {
            Some(menu) if std::fs::read_to_string(&menu).is_ok_and(|old| old == text) => Ok(()),
            Some(menu) => write(&menu, &text),
            None => write_file(&self.hidden(game.store, &game.id), format!("{text}NoDisplay=true\n").as_bytes()),
        }
    }

    pub fn correct(&self, paths: &Paths) -> Result<(), String> {
        for game in library::cached(paths) {
            let text = self.entry(paths, &game);
            for file in self.files(game.store, &game.id) {
                if std::fs::read_to_string(&file).is_ok_and(|old| old != text) {
                    write(&file, &text)?;
                }
            }
        }
        Ok(())
    }

    pub fn remove(&self, paths: &Paths, store: Store, id: &str) {
        for file in self.files(store, id).chain([self.hidden(store, id), paths.icon(store.id(), id)]) {
            let _ = std::fs::remove_file(file);
        }
    }

    fn files<'a>(&'a self, store: Store, id: &str) -> impl Iterator<Item = PathBuf> + 'a {
        let name = format!("coundition-{}-{id}.desktop", store.id());
        self.folders.iter().map(move |folder| folder.join(&name))
    }

    fn hidden(&self, store: Store, id: &str) -> PathBuf {
        self.folders[0].join(format!("coundition-window-{}-{id}.desktop", store.id()))
    }

    fn entry(&self, paths: &Paths, game: &Game) -> String {
        entry(&self.program, game, &paths.icon(game.store.id(), &game.id), &fixes::window_class(paths, game.store.umu(), &game.id))
    }
}

pub fn name_window(paths: &Paths, id: &str) {
    let game = library::cached(paths).into_iter().find(|game| game.id == id);
    if let Some(Err(error)) = Shortcuts::find().zip(game).map(|(shortcuts, game)| shortcuts.name_window(paths, &game)) {
        eprintln!("Couldn't name the window of the game: {error}");
    }
}

fn add_icon(paths: &Paths, game: &Game) -> Result<(), String> {
    let program = program(paths, game).ok_or("Couldn't find the program that starts this game.")?;
    let folder = game.installed.as_ref().map(|installed| PathBuf::from(&installed.folder)).unwrap_or_default();
    write_file(&paths.icon(game.store.id(), &game.id), &icons::png(&folder, &game.id, &program))
}

pub fn correct(paths: &Paths) {
    if let Some(Err(error)) = Shortcuts::find().map(|shortcuts| shortcuts.correct(paths)) {
        eprintln!("Couldn't correct the game shortcuts: {error}");
    }
}

fn program(paths: &Paths, game: &Game) -> Option<PathBuf> {
    match game.store {
        Store::Epic => epic::library::program(paths, &game.id),
        Store::Gog => gog::play::prepare(paths, &game.id).ok().map(|launch| launch.program),
    }
}

fn write(file: &Path, text: &str) -> Result<(), String> {
    write_file(file, text.as_bytes())?;
    std::fs::set_permissions(file, Permissions::from_mode(0o755)).map_err(|e| format!("Couldn't change {}: {e}", file.display()))?;
    let _ = system::command("gio")
        .args(["set", "-t", "string"])
        .arg(file)
        .args(["metadata::trusted", "true"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    Ok(())
}

fn entry(program: &Path, game: &Game, icon: &Path, class: &str) -> String {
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
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nIcon={}\nStartupWMClass={class}\nCategories=Game;\n",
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

    fn add(paths: &Paths, shortcuts: &Shortcuts) -> Vec<PathBuf> {
        shortcuts.add(paths, &library::cached(paths)[0]).unwrap();
        shortcuts.files(Store::Epic, "Catnip").collect()
    }

    #[test]
    fn adds_both_shortcuts_and_removes_them() {
        let (_keep, paths, shortcuts) = fake();
        shortcuts.correct(&paths).unwrap();
        assert!(!shortcuts.exists(Store::Epic, "Catnip"));
        let files = add(&paths, &shortcuts);
        for file in &files {
            let text = std::fs::read_to_string(file).unwrap();
            assert!(text.contains("Name=Cat \\\\ Nip\n"));
            assert!(text.contains("Exec=\"/opt/a \\\\$b/100%%/app\" --play Catnip\n"));
            assert_eq!(std::fs::metadata(file).unwrap().permissions().mode() & 0o777, 0o755);
        }
        assert!(shortcuts.exists(Store::Epic, "Catnip"));
        shortcuts.remove(&paths, Store::Epic, "Catnip");
        assert!(files.iter().all(|file| !file.exists()) && !paths.icon("epic", "Catnip").exists());
    }

    #[test]
    fn a_game_without_a_shortcut_still_names_its_window() {
        let (_keep, paths, shortcuts) = fake();
        let game = &library::cached(&paths)[0];
        let hidden = shortcuts.hidden(Store::Epic, "Catnip");
        shortcuts.name_window(&paths, game).unwrap();
        let text = std::fs::read_to_string(&hidden).unwrap();
        assert!(text.contains("StartupWMClass=steam_app_egs_Catnip\n") && text.ends_with("NoDisplay=true\n"));
        assert!(!shortcuts.exists(Store::Epic, "Catnip") && paths.icon("epic", "Catnip").exists());
        let menu = &add(&paths, &shortcuts)[0];
        assert!(!hidden.exists());
        write_file(menu, b"old").unwrap();
        shortcuts.name_window(&paths, game).unwrap();
        assert!(std::fs::read_to_string(menu).unwrap().contains("StartupWMClass=") && !hidden.exists());
    }

    #[test]
    fn a_deleted_shortcut_stays_deleted_and_the_other_one_follows_the_app() {
        let (_keep, paths, mut shortcuts) = fake();
        let files = add(&paths, &shortcuts);
        std::fs::remove_file(&files[1]).unwrap();
        shortcuts.program = "/usr/bin/coundition".into();
        shortcuts.correct(&paths).unwrap();
        assert!(std::fs::read_to_string(&files[0]).unwrap().contains("Exec=\"/usr/bin/coundition\" --play"));
        assert!(!files[1].exists());
    }
}
