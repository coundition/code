use crate::paths::Paths;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, PartialEq, Serialize)]
pub struct Usage {
    pub prefixes: u64,
    pub logs: u64,
    pub library: u64,
}

pub fn usage(paths: &Paths) -> Usage {
    Usage {
        prefixes: size(&paths.data.join("prefixes")) + size(&paths.redist()),
        logs: size(&paths.logs()),
        library: size(&paths.epic()) + size(&paths.gog()) + size(&paths.data.join("cache")),
    }
}

pub fn size(path: &Path) -> u64 {
    let Ok(info) = path.symlink_metadata() else {
        return 0;
    };
    if !info.is_dir() {
        return info.len();
    }
    std::fs::read_dir(path).map(|entries| entries.flatten().map(|entry| size(&entry.path())).sum()).unwrap_or(0)
}

pub fn delete_logs(paths: &Paths) -> Result<(), String> {
    let Ok(entries) = std::fs::read_dir(paths.logs()) else {
        return Ok(());
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.extension().is_some_and(|kind| kind == "log") {
            std::fs::remove_file(&path).map_err(|e| format!("Couldn't delete {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_without_following_links_and_deletes_only_logs() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().join("data"), tools: folder.path().into() };
        std::fs::create_dir_all(paths.logs()).unwrap();
        std::fs::create_dir_all(paths.prefix("epic", "a")).unwrap();
        std::fs::write(folder.path().join("big"), vec![0; 5000]).unwrap();
        std::fs::write(paths.log("epic", "a"), "12345").unwrap();
        std::fs::write(paths.logs().join("note.txt"), "123").unwrap();
        std::fs::write(paths.prefix("epic", "a").join("save"), "1234567").unwrap();
        std::os::unix::fs::symlink(folder.path().join("big"), paths.prefix("epic", "a").join("link")).unwrap();
        let before = usage(&paths);
        assert_eq!(before.logs, 8);
        assert!(before.prefixes >= 7 && before.prefixes < 1000);
        delete_logs(&paths).unwrap();
        assert_eq!(usage(&paths).logs, 3);
        assert_eq!(usage(&paths).prefixes, before.prefixes);
    }
}
