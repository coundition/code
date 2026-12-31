use super::copy;
use crate::stores::Store;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const KEPT: usize = 5;
const LARGEST: u64 = 500 << 20;
const STAMP: &str = "%Y-%m-%d %H.%M.%S";
const PROFILE: &str = "profile";
const GAME: &str = "game";
const NOT_SAVES: [&str; 19] = [
    "temp", "tmp", "cache", "caches", "code cache", "gpucache", "shadercache", "d3dscache", "dxcache", "webcache", "inetcache",
    "crashes", "crashdumps", "crashreportclient", "logs", "microsoft", "nvidia", "easyanticheat", "temporary internet files",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Automatic,
    Manual,
    Cloud,
}

impl Kind {
    fn ending(self) -> &'static str {
        match self {
            Kind::Automatic => "",
            Kind::Manual => " manual",
            Kind::Cloud => " cloud",
        }
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Backup {
    pub name: String,
    pub size: u64,
}

pub struct Owner<'a> {
    pub root: PathBuf,
    pub store: Store,
    pub id: &'a str,
    pub title: String,
    pub profile: PathBuf,
    pub install: PathBuf,
}

type Files = BTreeMap<PathBuf, (PathBuf, u64, SystemTime)>;

pub fn root() -> Result<PathBuf, String> {
    let place = dirs::document_dir().or_else(dirs::home_dir).ok_or("Couldn't find your home folder.")?;
    Ok(place.join("Coundition saves"))
}

fn is_noise(name: &str) -> bool {
    let name = name.to_lowercase();
    NOT_SAVES.contains(&name.as_str()) || name.starts_with("webcache")
}

fn collect(files: &mut Files, folder: &Path, inner: &Path, all: bool) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let (Ok(kind), name) = (entry.file_type(), entry.file_name()) else { continue };
        if kind.is_dir() && (all || !is_noise(&name.to_string_lossy())) {
            collect(files, &entry.path(), &inner.join(&name), all);
        } else if kind.is_file() {
            add(files, entry.path(), inner.join(&name));
        }
    }
}

fn add(files: &mut Files, path: PathBuf, inner: PathBuf) {
    if let Some((size, changed)) = std::fs::metadata(&path).ok().and_then(|data| Some((data.len(), data.modified().ok()?))) {
        files.insert(inner, (path, size, changed));
    }
}

fn total(files: &Files) -> u64 {
    files.values().map(|(_, size, _)| size).sum()
}

fn is_same(one: &Files, other: &Files) -> bool {
    one.len() == other.len() && one.iter().zip(other).all(|((a, (_, size, time)), (b, (_, other_size, other_time)))| a == b && size == other_size && time == other_time)
}

impl Owner<'_> {
    pub fn folder(&self) -> PathBuf {
        let short: String = self.id.chars().take(8).collect();
        let ending = format!(" ({} {short})", self.store.id());
        let known = std::fs::read_dir(&self.root).into_iter().flatten().flatten().map(|entry| entry.path());
        let title: String = self.title.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
        let new = self.root.join(format!("{}{ending}", title.trim().trim_start_matches('.')));
        known.into_iter().find(|path| path.file_name().is_some_and(|name| name.to_string_lossy().ends_with(&ending))).unwrap_or(new)
    }

    fn current(&self, saves: &[PathBuf]) -> Files {
        let mut files = Files::new();
        collect(&mut files, &self.profile, Path::new(PROFILE), false);
        for path in saves {
            if let Some(inner) = self.inner(path) {
                add(&mut files, path.clone(), inner);
            }
        }
        files
    }

    fn inner(&self, path: &Path) -> Option<PathBuf> {
        let below = |base: &Path, name: &str| path.strip_prefix(base).ok().map(|rest| Path::new(name).join(rest));
        below(&self.profile, PROFILE).or_else(|| below(&self.install, GAME).filter(|_| !self.install.as_os_str().is_empty()))
    }

    fn outer(&self, inner: &Path) -> Option<PathBuf> {
        if let Ok(rest) = inner.strip_prefix(PROFILE) {
            return Some(self.profile.join(rest));
        }
        inner.strip_prefix(GAME).ok().filter(|_| self.install.is_dir()).map(|rest| self.install.join(rest))
    }

    fn names(&self) -> Vec<String> {
        let entries = std::fs::read_dir(self.folder()).into_iter().flatten().flatten();
        let mut names: Vec<String> = entries.filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| !name.starts_with('.')).collect();
        names.sort();
        names.reverse();
        names
    }

    fn files_of(&self, name: &str) -> Files {
        let mut files = Files::new();
        collect(&mut files, &self.folder().join(name), Path::new(""), true);
        files
    }

    pub fn list(&self) -> Vec<Backup> {
        self.names().into_iter().map(|name| Backup { size: total(&self.files_of(&name)), name }).collect()
    }

    pub fn make(&self, saves: &[PathBuf], kind: Kind) -> Result<bool, String> {
        let made = self.write(&self.current(saves), kind)?;
        self.tidy();
        Ok(made)
    }

    pub fn after_playing(&self, saves: &[PathBuf]) -> Result<bool, String> {
        let files = self.current(saves);
        if total(&files) > LARGEST {
            return Err("Its saves take more than 500 MB, so they aren't backed up by themselves. Use Back up now in Game settings.".into());
        }
        if self.names().first().is_some_and(|name| is_same(&files, &self.files_of(name))) {
            return Ok(false);
        }
        self.make(saves, Kind::Automatic)
    }

    fn tidy(&self) {
        let old = self.names().into_iter().filter(|name| !name.contains(Kind::Manual.ending())).skip(KEPT);
        old.for_each(|name| drop(std::fs::remove_dir_all(self.folder().join(name))));
    }

    pub fn keep_cloud(&self, staged: &Path, roots: &BTreeMap<String, PathBuf>) -> Result<bool, String> {
        let mut files = Files::new();
        for (name, target) in roots {
            if let Some(inner) = self.inner(target) {
                collect(&mut files, &staged.join(name), &inner, true);
            }
        }
        let made = self.write(&files, Kind::Cloud)?;
        self.tidy();
        Ok(made)
    }

    fn write(&self, files: &Files, kind: Kind) -> Result<bool, String> {
        if files.is_empty() {
            return Ok(false);
        }
        let folder = self.folder();
        let stamp = glib::DateTime::now_local().and_then(|now| now.format(STAMP)).map_err(|e| e.to_string())?;
        let mut name = format!("{stamp}{}", kind.ending());
        while folder.join(&name).exists() {
            name.push_str(" again");
        }
        let part = folder.join(".unfinished");
        let _ = std::fs::remove_dir_all(&part);
        for (inner, (path, ..)) in files {
            copy(path, &part.join(inner))?;
        }
        std::fs::rename(&part, folder.join(name)).map_err(|e| format!("Couldn't finish the backup: {e}"))?;
        Ok(true)
    }

    pub fn restore(&self, name: &str, saves: &[PathBuf]) -> Result<(), String> {
        if !self.names().iter().any(|known| known == name) {
            return Err("This backup is gone.".into());
        }
        let wanted = self.files_of(name);
        if wanted.keys().any(|inner| self.outer(inner).is_none()) {
            return Err("Install the game first. Some of these saves belong in its folder.".into());
        }
        let current = self.current(saves);
        self.write(&current, Kind::Automatic)?;
        let folders: Vec<_> = wanted.keys().filter_map(|inner| inner.parent()).collect();
        for (inner, (path, ..)) in &current {
            if !wanted.contains_key(inner) && inner.parent().is_some_and(|parent| folders.contains(&parent)) {
                std::fs::remove_file(path).map_err(|e| format!("Couldn't replace {}: {e}", path.display()))?;
            }
        }
        for (inner, (path, ..)) in &wanted {
            copy(path, &self.outer(inner).unwrap_or_default())?;
        }
        self.tidy();
        Ok(())
    }
}
