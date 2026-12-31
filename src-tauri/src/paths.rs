use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Paths {
    pub data: PathBuf,
    pub tools: PathBuf,
}

impl Paths {
    pub fn legendary(&self) -> PathBuf {
        self.tools.join("legendary")
    }

    pub fn gogdl(&self) -> PathBuf {
        self.tools.join("gogdl")
    }

    pub fn gog_install(&self) -> PathBuf {
        self.tools.join("gog_install.py")
    }

    pub fn epic_install(&self) -> PathBuf {
        self.tools.join("epic_install.py")
    }

    pub fn epic_saves(&self) -> PathBuf {
        self.tools.join("epic_saves.py")
    }

    pub fn gog_saves(&self) -> PathBuf {
        self.tools.join("gog_saves.py")
    }

    pub fn epic_servers(&self) -> PathBuf {
        self.tools.join("epic_servers.py")
    }

    pub fn umu(&self) -> PathBuf {
        self.tools.join("umu-run")
    }

    pub fn umu_other_store(&self) -> PathBuf {
        self.tools.join("umu_other_store.py")
    }

    pub fn epic_launcher(&self) -> PathBuf {
        self.tools.join("EpicGamesLauncher.exe")
    }

    pub fn epic(&self) -> PathBuf {
        self.data.join("epic")
    }

    pub fn gog(&self) -> PathBuf {
        self.data.join("gog")
    }

    pub fn web(&self, store: &str) -> PathBuf {
        self.data.join("web").join(store)
    }

    pub fn redist(&self) -> PathBuf {
        self.data.join("redist")
    }

    pub fn prefix(&self, store: &str, id: &str) -> PathBuf {
        self.data.join("prefixes").join(store).join(id)
    }

    pub fn profile(&self, store: &str, id: &str) -> PathBuf {
        self.prefix(store, id).join("drive_c/users/steamuser")
    }

    pub fn synced(&self, store: &str, id: &str) -> PathBuf {
        self.data.join("saves").join(format!("{store}-{id}.json"))
    }

    pub fn logs(&self) -> PathBuf {
        self.data.join("logs")
    }

    pub fn log(&self, store: &str, id: &str) -> PathBuf {
        self.logs().join(format!("{store}-{id}.log"))
    }

    pub fn icon(&self, store: &str, id: &str) -> PathBuf {
        self.data.join("icons").join(format!("{store}-{id}.png"))
    }

    pub fn cache(&self, name: &str) -> PathBuf {
        self.data.join("cache").join(name)
    }

    pub fn history(&self) -> PathBuf {
        self.data.join("history.json")
    }

    pub fn personal(&self) -> PathBuf {
        self.data.join("games.json")
    }

    pub fn unfinished(&self) -> PathBuf {
        self.data.join("unfinished.json")
    }

    pub fn settings(&self) -> PathBuf {
        self.data.join("settings.json")
    }
}

pub fn check_id(id: &str) -> Result<(), String> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    if id.is_empty() || id.starts_with(['-', '.']) || !id.chars().all(allowed) {
        return Err(format!("\"{id}\" is not a valid game id."));
    }
    Ok(())
}

pub fn write_file(path: &Path, data: &[u8]) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("Couldn't write {}: {e}", path.display());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(fail)?;
    }
    let part = path.with_extension("part");
    std::fs::write(&part, data).map_err(fail)?;
    std::fs::rename(&part, path).map_err(fail)
}

#[cfg(test)]
mod tests {
    use super::check_id;

    #[test]
    fn ids_cannot_be_options_or_paths() {
        assert!(check_id("9d2d0eb64d5c44529cece33fe2a46482").is_ok());
        assert!(check_id("Catnip").is_ok());
        for bad in ["", "--help", "../x", "a/b", ".hidden", "a b"] {
            assert!(check_id(bad).is_err(), "{bad}");
        }
    }
}
