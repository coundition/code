use crate::paths::Paths;
use crate::system;
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

pub fn command(paths: &Paths, args: &[&str]) -> Command {
    python(paths, &paths.legendary(), args)
}

pub fn python(paths: &Paths, program: &Path, args: &[&str]) -> Command {
    let mut command = Command::from(system::command("python3"));
    command
        .arg(program)
        .args(args)
        .env("LEGENDARY_CONFIG_PATH", paths.epic())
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
        format!("Couldn't start the Epic helper: {error}")
    }
}

pub async fn run(paths: &Paths, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = command(paths, args).output().await.map_err(start_error)?;
    let log = String::from_utf8_lossy(&output.stderr);
    if output.status.success() {
        return Ok(output.stdout);
    }
    Err(explain(&log).unwrap_or_else(|| "Epic didn't answer. Check your connection and try again.".into()))
}

pub async fn json<T: serde::de::DeserializeOwned>(paths: &Paths, args: &[&str]) -> Result<T, String> {
    let output = run(paths, args).await?;
    serde_json::from_slice(&output).map_err(|e| format!("Epic sent an answer that couldn't be read: {e}"))
}

pub fn explain(log: &str) -> Option<String> {
    if let Some((_, text)) = log.lines().find_map(|line| line.split_once("! Failure: ")) {
        return Some(text.trim().into());
    }
    if ["ConnectionError", "ConnectTimeout", "ReadTimeout", "NameResolutionError"]
        .iter()
        .any(|text| log.contains(text))
    {
        return Some("Couldn't reach Epic. Check your connection and try again.".into());
    }
    if ["No saved credentials", "InvalidCredentialsError", "Login failed", "Log in failed"]
        .iter()
        .any(|text| log.contains(text))
    {
        return Some("Your Epic sign-in has expired. Connect your account again.".into());
    }
    log.lines().rev().find_map(problem_in)
}

pub fn problem_in(line: &str) -> Option<String> {
    ["CRITICAL: ", "ERROR: "]
        .iter()
        .find_map(|mark| line.split_once(mark))
        .map(|(_, text)| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_known_failures() {
        assert!(explain("ValueError: No saved credentials").unwrap().contains("Connect your account"));
        assert_eq!(
            explain("[cli] INFO: Logging in...\n[cli] ERROR: Could not find \"x\"\n[cli] INFO: bye").unwrap(),
            "Could not find \"x\""
        );
        assert!(explain("[cli] INFO: fine").is_none());
        let full = "Installation requirements check returned the following results:\n ! Failure: Not enough available disk space! 1.00 GiB < 2.00 GiB\n\n[cli] CRITICAL: Installation cannot proceed, exiting.";
        assert_eq!(explain(full).unwrap(), "Not enough available disk space! 1.00 GiB < 2.00 GiB");
        let offline = "[Core] ERROR: HTTP request for login failed: ConnectionError(MaxRetryError('x'))\n[cli] ERROR: Login failed, cannot continue!";
        assert!(explain(offline).unwrap().starts_with("Couldn't reach Epic"));
    }
}
