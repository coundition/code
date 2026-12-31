use crate::paths::Paths;
use crate::progress::Progress;
use crate::stores::Store;
use crate::{epic, gog, leftovers};
use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub struct Job {
    pub store: Store,
    pub id: String,
    pub folder: PathBuf,
    pub work: Work,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Work {
    Install,
    Repair,
    Dlc { add: Vec<String>, remove: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Status {
    Queued,
    Preparing,
    Checking { percent: f64 },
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
    delete: bool,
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
        inner.active = Some(Active { id: job.id.clone(), process: None, cancelled: false, delete: false });
        inner.queue.push_front(job);
        Ok(true)
    }

    pub fn next(&self) -> Option<Job> {
        let mut inner = self.0.lock().unwrap();
        let job = inner.queue.pop_front();
        let last = inner.active.take();
        inner.active = job.as_ref().map(|j| {
            let same = last.filter(|a| a.id == j.id);
            Active {
                id: j.id.clone(),
                process: None,
                cancelled: same.as_ref().is_some_and(|a| a.cancelled),
                delete: same.is_some_and(|a| a.delete),
            }
        });
        job
    }

    pub fn cancel(&self, id: &str, delete: bool) -> Cancel {
        let mut inner = self.0.lock().unwrap();
        if let Some(active) = inner.active.as_mut().filter(|a| a.id == id) {
            active.cancelled = true;
            active.delete = delete;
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

    pub fn started(&self, process: Pid) {
        let mut inner = self.0.lock().unwrap();
        if let Some(active) = inner.active.as_mut() {
            active.process = Some(process);
            if active.cancelled {
                let _ = killpg(process, Signal::SIGINT);
            }
        }
    }

    pub fn ended(&self) -> bool {
        let mut inner = self.0.lock().unwrap();
        inner.active.as_mut().is_some_and(|active| {
            active.process = None;
            active.cancelled
        })
    }

    fn deletes(&self) -> bool {
        self.0.lock().unwrap().active.as_ref().is_some_and(|active| active.delete)
    }
}

pub async fn run(paths: &Paths, downloads: &Downloads, job: &Job, tell: impl Fn(Status)) {
    tell(Status::Preparing);
    let result = match job.store {
        Store::Epic => epic::install::download(paths, downloads, job, &tell).await,
        Store::Gog => gog::install::download(paths, downloads, job, &tell).await,
    };
    let cancelled = downloads.ended();
    let result = match (cancelled, result) {
        (true, _) if downloads.deletes() => leftovers::delete(paths, job.store, &job.id).await,
        (true, _) => Ok(()),
        (false, Ok(())) => leftovers::forget(paths, &job.id),
        (false, failed) => failed,
    };
    tell(match (cancelled, result) {
        (true, Ok(())) => Status::Cancelled,
        (_, Ok(())) => Status::Done,
        (_, Err(error)) => Status::Failed { error },
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    fn fake(script: &str) -> (tempfile::TempDir, Paths, Job) {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().to_path_buf();
        std::fs::create_dir_all(root.join("epic/metadata")).unwrap();
        std::fs::write(root.join("epic/metadata/Game.json"), "{}").unwrap();
        std::fs::write(root.join("legendary"), script).unwrap();
        std::fs::write(root.join("epic_install.py"), script).unwrap();
        let paths = Paths { data: root.clone(), tools: root.clone() };
        (folder, paths, Job { store: Store::Epic, id: "Game".into(), folder: root.join("games"), work: Work::Install })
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
    async fn a_part_that_worked_on_the_second_try_is_not_a_failure() {
        let (_keep, paths, job) = fake(
            "import sys, os, json\n\
             print('[DLWorker 1] ERROR: Job for a1 failed with: ReadTimeout(), fetching next one...', file=sys.stderr)\n\
             print('[DLManager] ERROR: Download for a1 failed, retrying...', file=sys.stderr)\n\
             print('Installation requirements check returned the following results:', file=sys.stderr, flush=True)\n\
             sys.stderr.buffer.write(b'[cli] INFO: caf\\xe9\\n')\n\
             print('[cli] INFO: Finished installation process in 1.00 seconds.', file=sys.stderr)\n\
             json.dump({'Game': {}}, open(os.environ['LEGENDARY_CONFIG_PATH'] + '/installed.json', 'w'))\n",
        );
        let seen = collect(&paths, &Downloads::default(), &job).await;
        assert_eq!(seen.last(), Some(&Status::Done));
        assert!(std::fs::read_to_string(paths.log("epic", "Game-download")).unwrap().contains("Finished installation"));
    }

    #[tokio::test]
    async fn cancel_stops_the_process_and_queue_moves_on() {
        let (_keep, paths, job) = fake(
            "import os, sys, time\n\
             if 'install' in sys.argv: os.makedirs(sys.argv[sys.argv.index('--base-path') + 1] + '/Game/data')\n\
             time.sleep(60 if 'install' in sys.argv else 0)\n",
        );
        let downloads = Arc::new(Downloads::default());
        downloads.add(job.clone()).unwrap();
        let first = downloads.next().unwrap();
        let other = Job { id: "Other".into(), ..job.clone() };
        assert!(!downloads.add(other.clone()).unwrap());
        assert!(downloads.add(other).is_err());
        let data = job.folder.join("Game/data");
        let stopper = downloads.clone();
        tokio::spawn(async move {
            while !data.exists() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            assert!(matches!(stopper.cancel("Game", true), Cancel::Stopping));
        });
        let seen = tokio::time::timeout(Duration::from_secs(10), collect(&paths, &downloads, &first)).await.unwrap();
        assert_eq!(seen.last(), Some(&Status::Cancelled));
        assert!(job.folder.exists() && !job.folder.join("Game").exists());
        assert_eq!(downloads.next().unwrap().id, "Other");
        assert!(downloads.next().is_none());
    }
}
