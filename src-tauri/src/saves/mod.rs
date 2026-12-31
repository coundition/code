pub mod backups;
pub mod cloud;
pub mod sync;
#[cfg(test)]
mod tests;

use std::fs::{File, FileTimes};
use std::path::Path;

pub fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("Couldn't copy {} to {}: {e}", from.display(), to.display());
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder).map_err(fail)?;
    }
    std::fs::copy(from, to).map_err(fail)?;
    let changed = std::fs::metadata(from).and_then(|data| data.modified()).map_err(fail)?;
    File::options().write(true).open(to).and_then(|file| file.set_times(FileTimes::new().set_modified(changed))).map_err(fail)
}
