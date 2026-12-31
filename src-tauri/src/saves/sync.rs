use super::backups::{Kind, Owner};
use super::cloud::{Look, Place};
use super::copy;
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Synced {
    local: String,
    cloud: String,
    files: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Conflict {
    pub local_time: u64,
    pub cloud_time: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Keep {
    Computer,
    Cloud,
}

#[derive(Debug, PartialEq)]
enum Step {
    Nothing,
    Upload,
    Download,
    Ask,
}

fn next(look: &Look, before: Option<&Synced>) -> Step {
    match (look.local.is_empty(), look.cloud.is_empty()) {
        (true, true) => return Step::Nothing,
        (true, false) => return Step::Download,
        (false, true) => return Step::Upload,
        _ if look.same => return Step::Nothing,
        _ => {}
    }
    match before.map(|before| (before.local != look.local, before.cloud != look.cloud)) {
        Some((false, false)) => Step::Nothing,
        Some((true, false)) => Step::Upload,
        Some((false, true)) => Step::Download,
        Some((true, true)) | None => Step::Ask,
    }
}

pub struct Saves<'a> {
    pub place: Place<'a>,
    pub owner: Owner<'a>,
}

impl<'a> Saves<'a> {
    pub fn of(paths: &'a Paths, root: PathBuf, store: Store, id: &'a str, title: String, install: PathBuf) -> Self {
        let owner = Owner { root, store, id, title, profile: paths.profile(store.id(), id), install: install.clone() };
        Saves { place: Place { paths, store, id, install }, owner }
    }

    fn record(&self) -> PathBuf {
        self.place.paths.synced(self.place.store.id(), self.place.id)
    }

    fn before(&self) -> Option<Synced> {
        serde_json::from_slice(&std::fs::read(self.record()).ok()?).ok()
    }

    pub fn known(&self) -> Vec<PathBuf> {
        self.before().map(|before| before.files).unwrap_or_default()
    }

    fn remember(&self, look: &Look) -> Result<(), String> {
        let synced = Synced { local: look.local.clone(), cloud: look.cloud.clone(), files: look.here().collect() };
        write_file(&self.record(), &serde_json::to_vec(&synced).map_err(|e| e.to_string())?)
    }

    pub async fn sync(&self) -> Result<Option<Conflict>, String> {
        let look = self.place.look().await?;
        if !look.supported {
            return Ok(None);
        }
        match next(&look, self.before().as_ref()) {
            Step::Nothing => self.remember(&look)?,
            Step::Upload => self.upload().await?,
            Step::Download => self.download(&look).await?,
            Step::Ask => return Ok(Some(Conflict { local_time: look.local_time, cloud_time: look.cloud_time })),
        }
        Ok(None)
    }

    pub async fn settle(&self, keep: Keep) -> Result<(), String> {
        let look = self.place.look().await?;
        if keep == Keep::Cloud && !look.cloud.is_empty() {
            return self.download(&look).await;
        }
        if !look.cloud.is_empty() {
            let staged = self.staged()?;
            self.place.fetch(staged.path()).await?;
            self.owner.keep_cloud(staged.path(), &look.roots)?;
        }
        self.upload().await
    }

    fn staged(&self) -> Result<tempfile::TempDir, String> {
        tempfile::tempdir_in(&self.place.paths.data).map_err(|e| format!("Couldn't make room for the saves: {e}"))
    }

    async fn upload(&self) -> Result<(), String> {
        let look = self.place.upload().await?;
        if !look.same {
            return Err("The upload didn't finish.".into());
        }
        self.remember(&look)
    }

    async fn download(&self, look: &Look) -> Result<(), String> {
        let staged = self.staged()?;
        self.place.fetch(staged.path()).await?;
        let mut files = Vec::new();
        for (name, target) in &look.roots {
            list(&staged.path().join(name), target, &mut files);
        }
        if files.is_empty() {
            return Err("The cloud sent no files.".into());
        }
        let here: Vec<PathBuf> = look.here().collect();
        if !here.is_empty() {
            self.owner.make(&here, Kind::Automatic)?;
        }
        for (from, to) in &files {
            copy(from, to)?;
        }
        for old in here.iter().filter(|old| !files.iter().any(|(_, to)| to == *old)) {
            std::fs::remove_file(old).map_err(|e| format!("Couldn't replace {}: {e}", old.display()))?;
        }
        self.remember(&self.place.look().await?)
    }
}

fn list(folder: &Path, target: &Path, files: &mut Vec<(PathBuf, PathBuf)>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let to = target.join(entry.file_name());
        if entry.path().is_dir() {
            list(&entry.path(), &to, files);
        } else {
            files.push((entry.path(), to));
        }
    }
}
