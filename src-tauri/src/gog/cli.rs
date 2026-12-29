use crate::paths::Paths;
use crate::system;
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

pub const UNREACHABLE: &str = "Couldn't reach GOG. Check your connection and try again.";

pub fn command(paths: &Paths, args: &[&str]) -> Command {
    python(paths, &paths.gogdl(), args)
}

pub fn python(paths: &Paths, program: &Path, args: &[&str]) -> Command {
    let mut command = Command::from(system::command("python3"));
    command
        .arg(program)
        .arg("--auth-config-path")
        .arg(paths.gog().join("auth.json"))
        .args(args)
        .env("GOGDL_CONFIG_PATH", paths.gog())
        .env("PYTHONUNBUFFERED", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

pub fn start_error(error: std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::NotFound {
        "Python 3 is missing. Install the python3 package and try again.".into()
    } else {
        format!("Couldn't start the GOG helper: {error}")
    }
}

pub async fn json<T: serde::de::DeserializeOwned>(paths: &Paths, args: &[&str]) -> Result<T, String> {
    let output = command(paths, args).output().await.map_err(start_error)?;
    let log = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() || log.contains("[AUTH] ERROR") {
        return Err(explain(&log).unwrap_or_else(|| "GOG didn't answer. Check your connection and try again.".into()));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| format!("GOG sent an answer that couldn't be read: {e}"))
}

pub fn explain(log: &str) -> Option<String> {
    let has = |marks: &[&str]| marks.iter().any(|mark| log.contains(mark));
    if has(&["Game doesn't support content system api", "No builds found"]) {
        return Some("GOG only offers this game as a separate installer, so Coundition can't download it.".into());
    }
    if has(&["ConnectionError", "ConnectTimeout", "ReadTimeout", "NameResolutionError", "Failed to refresh credentials", "Failed to reach GOG"]) {
        return Some(UNREACHABLE.into());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_known_failures() {
        assert!(explain("[GENERIC DOWNLOAD_MANAGER] ERROR: Game doesn't support content system api, unable to proceed").unwrap().contains("installer"));
        assert_eq!(explain("[AUTH] ERROR: Failed to refresh credentials").as_deref(), Some(UNREACHABLE));
        assert!(explain("[V2] INFO: fine").is_none());
    }
}
