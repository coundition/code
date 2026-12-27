use super::progress::Progress;
use super::{cli, library};
use crate::paths::{write_file, Paths};
use crate::settings;
use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use serde::Serialize;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};

#[derive(Clone, Debug)]
pub struct Job {
    pub id: String,
    pub folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Status {
    Queued,
    Preparing,
    Downloading(Progress),
    Done,
    Cancelled,
    Failed { error: String },
}

#[derive(Default)]
pub struct Downloads(Mutex<Inner>);

#[derive(Default)]
struct Inner {
    queue: VecDeque<Job>,
    active: Option<Active>,
}

struct Active {
    id: String,
    process: Option<Pid>,
    cancelled: bool,
}

pub enum Cancel {
    Removed,
    Stopping,
    Unknown,
}

impl Downloads {
    pub fn add(&self, job: Job) -> Result<bool, String> {
        let mut inner = self.0.lock().unwrap();
        let busy = inner.active.as_ref().is_some_and(|a| a.id == job.id) || inner.queue.iter().any(|j| j.id == job.id);
        if busy {
            return Err("This game is already in the download list.".into());
        }
        if inner.active.is_some() {
            inner.queue.push_back(job);
            return Ok(false);
        }
        inner.active = Some(Active { id: job.id.clone(), process: None, cancelled: false });
        inner.queue.push_front(job);
        Ok(true)
    }

    pub fn next(&self) -> Option<Job> {
        let mut inner = self.0.lock().unwrap();
        let job = inner.queue.pop_front();
        let last = inner.active.take();
        inner.active = job.as_ref().map(|j| Active {
            id: j.id.clone(),
            process: None,
            cancelled: last.is_some_and(|a| a.id == j.id && a.cancelled),
        });
        job
    }

    pub fn cancel(&self, id: &str) -> Cancel {
        let mut inner = self.0.lock().unwrap();
        if let Some(active) = inner.active.as_mut().filter(|a| a.id == id) {
            active.cancelled = true;
            if let Some(process) = active.process {
                let _ = killpg(process, Signal::SIGINT);
            }
            return Cancel::Stopping;
        }
        let before = inner.queue.len();
        inner.queue.retain(|job| job.id != id);
        if inner.queue.len() < before { Cancel::Removed } else { Cancel::Unknown }
    }

    pub fn active(&self) -> Vec<(String, Status)> {
        let inner = self.0.lock().unwrap();
        let current = inner.active.as_ref().map(|active| active.id.clone());
        let waiting = inner.queue.iter().filter(|job| Some(&job.id) != current.as_ref()).map(|job| (job.id.clone(), Status::Queued));
        current.iter().map(|id| (id.clone(), Status::Preparing)).chain(waiting).collect()
    }

    pub fn stop_all(&self) {
        let mut inner = self.0.lock().unwrap();
        inner.queue.clear();
        if let Some(process) = inner.active.as_ref().and_then(|a| a.process) {
            let _ = killpg(process, Signal::SIGINT);
        }
    }

    fn started(&self, process: Pid) {
        let mut inner = self.0.lock().unwrap();
        if let Some(active) = inner.active.as_mut() {
            active.process = Some(process);
            if active.cancelled {
                let _ = killpg(process, Signal::SIGINT);
            }
        }
    }

    fn ended(&self) -> bool {
        let mut inner = self.0.lock().unwrap();
        inner.active.as_mut().is_some_and(|active| {
            active.process = None;
            active.cancelled
        })
    }
}

pub async fn run(paths: &Paths, downloads: &Downloads, job: &Job, tell: impl Fn(Status)) {
    tell(Status::Preparing);
    let result = download(paths, downloads, job, &tell).await;
    tell(match (downloads.ended(), result) {
        (true, _) => Status::Cancelled,
        (_, Ok(())) => Status::Done,
        (_, Err(error)) => Status::Failed { error },
    });
}

const SERVER_TEST_LIMIT: Duration = Duration::from_secs(20);

async fn fastest_server(paths: &Paths, downloads: &Downloads, id: &str) -> Option<String> {
    let child = cli::python(paths, &paths.epic_servers(), &[&paths.legendary().to_string_lossy(), id])
        .current_dir(&paths.data)
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    if let Some(id) = child.id() {
        downloads.started(Pid::from_raw(id as i32));
    }
    let output = tokio::time::timeout(SERVER_TEST_LIMIT, child.wait_with_output()).await.ok()?.ok()?;
    let host = String::from_utf8(output.stdout).ok()?.trim().to_string();
    let valid = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    valid.then_some(host)
}

async fn download(paths: &Paths, downloads: &Downloads, job: &Job, tell: &impl Fn(Status)) -> Result<(), String> {
    std::fs::create_dir_all(&job.folder)
        .map_err(|e| format!("Couldn't create {}: {e}", job.folder.display()))?;
    let folder = job.folder.to_string_lossy();
    let options = settings::load(paths);
    let server = if options.fastest_server { fastest_server(paths, downloads, &job.id).await } else { None };
    if downloads.ended() {
        return Ok(());
    }
    let parts = options.parts_at_once.to_string();
    let mut args = vec![
        "-y", "install", &job.id, "--base-path", &folder, "--platform", "Windows", "--skip-sdl", "--skip-dlcs",
        "--max-workers", &parts,
    ];
    if let Some(server) = &server {
        args.extend(["--preferred-cdn", server]);
    }
    let mut child = cli::python(paths, &paths.epic_install(), &args)
        .stdout(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(cli::start_error)?;
    if let Some(id) = child.id() {
        downloads.started(Pid::from_raw(id as i32));
    }

    let mut log = String::new();
    let mut record = String::new();
    let mut problem = None;
    let mut progress = Progress::default();
    if let Some(stderr) = child.stderr.take() {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            record.push_str(line.split('?').next().unwrap_or_default());
            record.push('\n');
            if progress.read(&line) {
                tell(Status::Downloading(progress.clone()));
                continue;
            }
            if line.starts_with("[Servers]") {
                continue;
            }
            if let Some(text) = cli::problem_in(&line) {
                problem = Some(text);
            }
            if line.contains("Installation failed after") {
                problem.get_or_insert_with(|| "The download stopped before it finished.".into());
            }
            log.push_str(&line);
            log.push('\n');
        }
    }
    let _ = write_file(&paths.log("epic", &format!("{}-download", job.id)), record.as_bytes());
    let status = child.wait().await.map_err(|e| e.to_string())?;
    if status.success() && problem.is_none() && library::is_installed(paths, &job.id) {
        return Ok(());
    }
    Err(cli::explain(&log)
        .or(problem)
        .unwrap_or_else(|| "The download stopped before it finished. Install it again to continue.".into()))
}

pub async fn uninstall(paths: &Paths, id: &str) -> Result<(), String> {
    cli::run(paths, &["-y", "uninstall", id]).await?;
    if library::is_installed(paths, id) {
        return Err("Couldn't remove the game. Wait for the current download to finish and try again.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn fake(script: &str) -> (tempfile::TempDir, Paths, Job) {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().to_path_buf();
        std::fs::create_dir_all(root.join("epic")).unwrap();
        std::fs::write(root.join("legendary"), script).unwrap();
        std::fs::write(root.join("epic_install.py"), script).unwrap();
        let paths = Paths { data: root.clone(), tools: root.clone() };
        (folder, paths, Job { id: "Game".into(), folder: root.join("games") })
    }

    async fn collect(paths: &Paths, downloads: &Downloads, job: &Job) -> Vec<Status> {
        let seen = Mutex::new(Vec::new());
        run(paths, downloads, job, |status| seen.lock().unwrap().push(status)).await;
        seen.into_inner().unwrap()
    }

    #[tokio::test]
    async fn reports_progress_and_finishes() {
        let (_keep, paths, job) = fake(
            "import sys, os, json\n\
             assert sys.argv[1:4] == ['-y', 'install', 'Game']\n\
             print('[Servers] WARNING: Selected CDN: b.example (switched after ReadTimeout)', file=sys.stderr)\n\
             print('[DLManager] INFO: = Progress: 50.00% (1/2), Running for 00:00:01, ETA: 00:00:09', file=sys.stderr)\n\
             print('[DLManager] INFO:  + Disk\t- 1.00 MiB/s (write) / 0.00 MiB/s (read)', file=sys.stderr)\n\
             json.dump({'Game': {}}, open(os.environ['LEGENDARY_CONFIG_PATH'] + '/installed.json', 'w'))\n",
        );
        let downloads = Downloads::default();
        assert!(downloads.add(job.clone()).unwrap());
        let job = downloads.next().unwrap();
        let seen = collect(&paths, &downloads, &job).await;
        assert_eq!(seen[0], Status::Preparing);
        assert!(matches!(&seen[1], Status::Downloading(p) if p.percent == 50.0 && p.eta_seconds == 9 && p.server.as_deref() == Some("b.example")));
        assert!(std::fs::read_to_string(paths.log("epic", "Game-download")).unwrap().contains("switched after"));
        assert_eq!(seen[2], Status::Done);
    }

    #[tokio::test]
    async fn a_clean_exit_without_the_game_is_a_failure() {
        let (_keep, paths, job) =
            fake("import sys\nprint('[cli] CRITICAL: Not enough disk space', file=sys.stderr)\n");
        let seen = collect(&paths, &Downloads::default(), &job).await;
        assert_eq!(seen.last(), Some(&Status::Failed { error: "Not enough disk space".into() }));
    }

    #[tokio::test]
    async fn cancel_stops_the_process_and_queue_moves_on() {
        let (_keep, paths, job) = fake("import time\ntime.sleep(60)\n");
        let downloads = Arc::new(Downloads::default());
        downloads.add(job.clone()).unwrap();
        let first = downloads.next().unwrap();
        let other = Job { id: "Other".into(), ..job.clone() };
        assert!(!downloads.add(other.clone()).unwrap());
        assert!(downloads.add(other).is_err());
        let stopper = downloads.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(400)).await;
            assert!(matches!(stopper.cancel("Game"), Cancel::Stopping));
        });
        let seen = tokio::time::timeout(Duration::from_secs(10), collect(&paths, &downloads, &first)).await.unwrap();
        assert_eq!(seen.last(), Some(&Status::Cancelled));
        assert_eq!(downloads.next().unwrap().id, "Other");
        assert!(downloads.next().is_none());
    }
}
