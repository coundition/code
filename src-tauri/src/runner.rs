use crate::compat;
use crate::fixes;
use crate::paths::Paths;
use crate::settings;
use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

pub struct Launch {
    pub id: String,
    pub store: &'static str,
    pub umu_store: &'static str,
    pub program: PathBuf,
    pub args: Vec<String>,
    pub folder: PathBuf,
    pub environment: HashMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Session {
    Starting,
    Preparing,
    Running,
    Stopped { error: Option<String> },
}

struct Process {
    state: Session,
    id: Option<Pid>,
    stopping: bool,
}

#[derive(Default)]
pub struct Sessions(Mutex<HashMap<String, Process>>);

impl Sessions {
    pub fn begin(&self, id: &str) -> Result<(), String> {
        let mut sessions = self.0.lock().unwrap();
        if sessions.contains_key(id) {
            return Err("This game is already running.".into());
        }
        sessions.insert(id.into(), Process { state: Session::Starting, id: None, stopping: false });
        Ok(())
    }

    pub fn end(&self, id: &str) {
        self.0.lock().unwrap().remove(id);
    }

    pub fn active(&self) -> Vec<(String, Session)> {
        self.0.lock().unwrap().iter().map(|(id, process)| (id.clone(), process.state.clone())).collect()
    }

    pub fn set(&self, id: &str, state: Session) {
        if let Some(session) = self.0.lock().unwrap().get_mut(id) {
            session.state = state;
        }
    }

    pub fn is_active(&self, id: &str) -> bool {
        self.0.lock().unwrap().contains_key(id)
    }

    fn started(&self, id: &str, process: Pid) {
        if let Some(session) = self.0.lock().unwrap().get_mut(id) {
            session.id = Some(process);
        }
    }

    fn is_stopping(&self, id: &str) -> bool {
        self.0.lock().unwrap().get(id).is_some_and(|session| session.stopping)
    }

    pub fn stop(&self, id: &str) -> Result<(), String> {
        let mut sessions = self.0.lock().unwrap();
        let (session, process) = sessions
            .get_mut(id)
            .and_then(|session| session.id.map(|process| (session, process)))
            .ok_or("The game hasn't started yet. Try again in a moment.")?;
        killpg(process, Signal::SIGTERM).map_err(|e| format!("Couldn't stop the game: {e}"))?;
        session.stopping = true;
        Ok(())
    }
}

const QUICK_EXIT: Duration = Duration::from_secs(15);

pub async fn play(paths: &Paths, sessions: &Sessions, launch: Launch, tell: impl Fn(Session)) -> Result<Duration, String> {
    let prefix = paths.prefix(launch.store, &launch.id);
    let log_path = paths.log(launch.store, &launch.id);
    for folder in [prefix.as_path(), log_path.parent().unwrap_or(&paths.data)] {
        std::fs::create_dir_all(folder).map_err(|e| format!("Couldn't create {}: {e}", folder.display()))?;
    }
    let mut log = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(&log_path)
        .map_err(|e| format!("Couldn't write {}: {e}", log_path.display()))?;

    let options = settings::load(paths);
    let mut command = Command::new("python3");
    if let Some(proton) = options.proton.filter(|name| compat::has_proton(name)) {
        command.env("PROTONPATH", proton);
    }
    if options.overlay {
        command.env("MANGOHUD", "1");
    }
    let mut child = command
        .arg(paths.umu())
        .arg(&launch.program)
        .args(&launch.args)
        .current_dir(&launch.folder)
        .envs(&launch.environment)
        .env("WINEPREFIX", &prefix)
        .env("GAMEID", fixes::umu_id(paths, launch.umu_store, &launch.id).await)
        .env("STORE", launch.umu_store)
        .env("PYTHONUNBUFFERED", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("Couldn't start Proton: {e}"))?;
    if let Some(id) = child.id() {
        sessions.started(&launch.id, Pid::from_raw(id as i32));
        if options.game_mode {
            let _ = Command::new("gamemoded").arg(format!("-r{id}")).stdout(Stdio::null()).stderr(Stdio::null()).status().await;
        }
    }

    let program = launch.program.file_name().unwrap_or_default().to_string_lossy();
    let mut started = None;
    tell(Session::Preparing);
    if let Some(stderr) = child.stderr.take() {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let _ = writeln!(log, "{line}");
            if started.is_none() && is_launch(&line, &program) {
                started = Some(Instant::now());
                tell(Session::Running);
            }
        }
    }
    let status = child.wait().await.map_err(|e| e.to_string())?;
    let time = started.map(|start| start.elapsed()).unwrap_or_default();
    if !sessions.is_stopping(&launch.id) && status.code().is_some_and(|code| code != 0) && time < QUICK_EXIT {
        return Err(format!("The game closed right after starting. Details are in {}", log_path.display()));
    }
    Ok(time)
}

fn is_launch(line: &str, program: &str) -> bool {
    line.starts_with("Proton: ") && line.contains(program)
}

#[cfg(test)]
mod tests {
    use super::is_launch;

    #[test]
    fn knows_when_the_game_itself_starts() {
        assert!(is_launch("Proton: /games/x/Game.exe", "Game.exe"));
        assert!(!is_launch("Proton: Upgrading prefix from None to 11.0", "Game.exe"));
        assert!(!is_launch("Executing wine Game.exe", "Game.exe"));
    }
}
