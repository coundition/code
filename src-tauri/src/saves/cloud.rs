use crate::paths::Paths;
use crate::stores::Store;
use crate::{epic, gog};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(300);
const LOOK_LIMIT: Duration = Duration::from_secs(45);

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Look {
    pub supported: bool,
    pub roots: BTreeMap<String, PathBuf>,
    pub files: Vec<SaveFile>,
    pub local: String,
    pub local_time: u64,
    pub cloud: String,
    pub cloud_time: u64,
    pub same: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SaveFile {
    root: String,
    path: PathBuf,
}

impl Look {
    pub fn here(&self) -> impl Iterator<Item = PathBuf> + '_ {
        self.files.iter().filter_map(|file| Some(self.roots.get(&file.root)?.join(&file.path)))
    }
}

pub struct Place<'a> {
    pub paths: &'a Paths,
    pub store: Store,
    pub id: &'a str,
    pub install: PathBuf,
}

impl Place<'_> {
    pub fn profile(&self) -> PathBuf {
        self.paths.profile(self.store.id(), self.id)
    }

    pub async fn look(&self) -> Result<Look, String> {
        self.ask("look", None, LOOK_LIMIT).await
    }

    pub async fn upload(&self) -> Result<Look, String> {
        self.ask("upload", None, LIMIT).await
    }

    pub async fn fetch(&self, target: &Path) -> Result<Look, String> {
        self.ask("fetch", Some(target), LIMIT).await
    }

    async fn ask(&self, action: &str, target: Option<&Path>, limit: Duration) -> Result<Look, String> {
        let (profile, install) = (self.profile(), self.install.to_string_lossy());
        let (profile, target) = (profile.to_string_lossy(), target.map(|target| target.to_string_lossy()));
        let mut args = vec![action, self.id, &profile, &install];
        args.extend(target.as_deref());
        let mut command = match self.store {
            Store::Epic => epic::cli::python(self.paths, &self.paths.epic_saves(), &args),
            Store::Gog => gog::cli::python(self.paths, &self.paths.gog_saves(), &args),
        };
        let late = || "The cloud took too long to answer.".to_string();
        let output = tokio::time::timeout(limit, command.kill_on_drop(true).output()).await.map_err(|_| late())?.map_err(|e| e.to_string())?;
        if output.status.success() {
            return serde_json::from_slice(&output.stdout).map_err(|e| format!("The answer couldn't be read: {e}"));
        }
        let log = String::from_utf8_lossy(&output.stderr);
        let reason = match self.store {
            Store::Epic => epic::cli::explain(&log),
            Store::Gog => gog::cli::explain(&log),
        };
        Err(reason.unwrap_or_else(|| "The store didn't answer.".into()))
    }
}
