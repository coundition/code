use crate::compat;
use crate::fixes;
use crate::launch_options::LaunchOptions;
use crate::lines;
use crate::paths::{write_file, Paths};
use crate::personal;
use crate::settings::Settings;
use crate::stores::Store;
use crate::system;
use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio::io::BufReader;
use tokio::process::Command;

pub struct Launch {
    pub id: String,
    pub store: Store,
    pub umu_store: &'static str,
    pub program: PathBuf,
    pub args: Vec<String>,
    pub folder: PathBuf,
    pub environment: HashMap<String, String>,
    pub setup: Option<Setup>,
}

pub struct Setup {
    pub steps: Vec<Step>,
    pub record: PathBuf,
    pub state: String,
}

#[derive(Debug, PartialEq)]
pub struct Step {
    pub program: PathBuf,
    pub args: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Session {
    Starting,
    Syncing,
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
            if state == Session::Syncing {
                session.id = None;
            }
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
const STEP_LIMIT: Duration = Duration::from_secs(300);

pub async fn play(paths: &Paths, sessions: &Sessions, launch: Launch, tell: impl Fn(Session)) -> Result<Duration, String> {
    let prefix = paths.prefix(launch.store.id(), &launch.id);
    let log_path = paths.log(launch.store.id(), &launch.id);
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

    let (options, own) = personal::for_game(paths, &launch.id);
    let extra = LaunchOptions::read(&own.launch_options);
    let fix = fixes::umu_id(paths, launch.umu_store, &launch.id).await;
    if let Some(setup) = &launch.setup {
        tell(Session::Preparing);
        for step in &setup.steps {
            let command = proton(paths, &options, &launch, &fix, &[], &step.program, &step.args);
            set_up(sessions, &launch.id, command, &log).await?;
            if sessions.is_stopping(&launch.id) {
                return Ok(Duration::ZERO);
            }
        }
        write_file(&setup.record, setup.state.as_bytes())?;
    }
    let mut child = proton(paths, &options, &launch, &fix, &extra.wrapper, &launch.program, &[launch.args.as_slice(), &extra.args].concat())
        .envs(options.overlay.then_some(("MANGOHUD", "1")))
        .envs(own.opengl.then_some(("PROTON_USE_WINED3D", "1")))
        .envs(extra.environment)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Couldn't start {}: {e}", extra.wrapper.first().map_or("Proton", String::as_str)))?;
    if let Some(id) = child.id() {
        sessions.started(&launch.id, Pid::from_raw(id as i32));
        if options.game_mode {
            let _ = Command::from(system::command("gamemoded")).arg(format!("-r{id}")).stdout(Stdio::null()).stderr(Stdio::null()).status().await;
        }
    }

    let program = launch.program.file_name().unwrap_or_default().to_string_lossy();
    let mut started = None;
    tell(Session::Preparing);
    if let Some(stderr) = child.stderr.take() {
        let mut reader = BufReader::new(stderr);
        while let Some(line) = lines::next(&mut reader).await {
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

fn proton(paths: &Paths, options: &Settings, launch: &Launch, fix: &str, wrapper: &[String], program: &Path, args: &[String]) -> Command {
    let line = [wrapper, &["python3".to_string()]].concat();
    let mut command = Command::from(system::command(&line[0]));
    command.args(&line[1..]);
    if let Some(proton) = options.proton.as_ref().filter(|name| compat::has_proton(name)) {
        command.env("PROTONPATH", proton);
    }
    command
        .args(fixes::other_store_id(paths, launch.store, &launch.id).map(|app_id| [paths.umu_other_store().into_os_string(), app_id.into()]).into_iter().flatten())
        .arg(paths.umu())
        .arg(program)
        .args(args)
        .current_dir(&launch.folder)
        .envs(&launch.environment)
        .env("WINEPREFIX", paths.prefix(launch.store.id(), &launch.id))
        .env("GAMEID", fix)
        .env("STORE", launch.umu_store)
        .env("PYTHONUNBUFFERED", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .process_group(0);
    command
}

async fn set_up(sessions: &Sessions, id: &str, mut command: Command, log: &File) -> Result<(), String> {
    let output = log.try_clone().map_err(|e| e.to_string())?;
    let mut child = command.stderr(output).spawn().map_err(|e| format!("Couldn't start Proton: {e}"))?;
    let Some(process) = child.id().map(|process| Pid::from_raw(process as i32)) else {
        return Ok(());
    };
    sessions.started(id, process);
    if tokio::time::timeout(STEP_LIMIT, child.wait()).await.is_err() {
        let _ = killpg(process, Signal::SIGTERM);
        let _ = child.wait().await;
    }
    Ok(())
}

fn is_launch(line: &str, program: &str) -> bool {
    line.starts_with("Proton: ") && line.contains(program)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(script: &str) -> (tempfile::TempDir, Paths, Launch) {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().to_path_buf();
        std::fs::write(root.join("umu-run"), script).unwrap();
        let launch = Launch {
            id: "a".into(),
            store: Store::Epic,
            umu_store: "test",
            program: root.join("Game.exe"),
            args: Vec::new(),
            folder: root.clone(),
            environment: HashMap::new(),
            setup: None,
        };
        (folder, Paths { data: root.clone(), tools: root }, launch)
    }

    #[tokio::test]
    async fn keeps_reading_after_text_that_is_not_utf8() {
        let (_keep, paths, launch) = fake(
            "import sys, time\n\
             sys.stderr.buffer.write(b'caf\\xe9\\n')\n\
             sys.stderr.flush()\n\
             time.sleep(0.3)\n\
             print('Proton: /x/Game.exe', file=sys.stderr, flush=True)\n",
        );
        let seen = Mutex::new(Vec::new());
        play(&paths, &Sessions::default(), launch, |session| seen.lock().unwrap().push(session)).await.unwrap();
        assert_eq!(seen.into_inner().unwrap().last(), Some(&Session::Running));
    }

    #[tokio::test]
    async fn starts_with_the_options_of_the_game() {
        let (_keep, paths, mut launch) = fake(
            "import os, sys\n\
             open('seen', 'w').write('|'.join(sys.argv[2:] + [os.environ.get(name, '') for name in ['A', 'B', 'PROTON_USE_WINED3D']]))\n\
             print('Proton: /x/Game.exe', file=sys.stderr, flush=True)\n",
        );
        launch.args = vec!["-own".into()];
        let choices = personal::Choices { opengl: true, launch_options: "A=1 env B=2 %command% -novid".into(), ..Default::default() };
        personal::save(&paths, personal::Personal { games: [("a".to_string(), choices)].into(), ..Default::default() }).unwrap();
        play(&paths, &Sessions::default(), launch, |_| {}).await.unwrap();
        assert_eq!(std::fs::read_to_string(paths.data.join("seen")).unwrap(), "-own|-novid|1|2|1");
    }

    #[tokio::test]
    async fn hides_steam_from_rockstar_games_and_keeps_their_fixes() {
        let (_keep, paths, launch) = fake("");
        std::fs::write(paths.umu_other_store(), include_str!("../engine/umu_other_store.py")).unwrap();
        std::fs::remove_file(paths.umu()).unwrap();
        write_file(&paths.umu().join("umu/umu_run.py"), b"import os\ndef run_command(command):\n    open('seen', 'w').write('|'.join([command, os.environ['SteamAppId'], os.environ['GAMEID']]))\n").unwrap();
        write_file(&paths.umu().join("__main__.py"), b"import os, sys\nfrom umu import umu_run\nos.environ['SteamAppId'] = '7'\numu_run.run_command(sys.argv[1])\n").unwrap();
        let program = launch.program.display().to_string();
        for (developer, app_id) in [("Rockstar Games", "egs_a"), ("Gearbox", "7")] {
            let games = format!(r#"[{{"id":"a","store":"epic","title":"A","developer":"{developer}"}}]"#);
            write_file(&paths.cache("epic-library.json"), games.as_bytes()).unwrap();
            let mut command = proton(&paths, &Settings::default(), &launch, "umu-7", &[], &launch.program, &[]);
            assert!(command.status().await.unwrap().success());
            assert_eq!(std::fs::read_to_string(paths.data.join("seen")).unwrap(), format!("{program}|{app_id}|umu-7"));
        }
    }

    #[test]
    fn knows_when_the_game_itself_starts() {
        assert!(is_launch("Proton: /games/x/Game.exe", "Game.exe"));
        assert!(!is_launch("Proton: Upgrading prefix from None to 11.0", "Game.exe"));
        assert!(!is_launch("Executing wine Game.exe", "Game.exe"));
    }
}
