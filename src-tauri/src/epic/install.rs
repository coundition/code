use super::{cli, dlc, library};
use crate::downloads::{Downloads, Job, Status, Work};
use crate::leftovers;
use crate::lines;
use crate::paths::{write_file, Paths};
use crate::progress::{self, Progress};
use crate::settings;
use nix::unistd::Pid;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::BufReader;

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

pub fn resume_file(paths: &Paths, id: &str) -> PathBuf {
    paths.epic().join("tmp").join(format!("{id}.resume"))
}

fn started_before(paths: &Paths, id: &str, folder: &Path) -> bool {
    let list = std::fs::read_to_string(resume_file(paths, id)).unwrap_or_default();
    list.lines().filter_map(|line| line.split_once(':')).any(|(_, file)| folder.join(file).is_file())
}

pub async fn download(paths: &Paths, downloads: &Downloads, job: &Job, tell: &impl Fn(Status)) -> Result<(), String> {
    std::fs::create_dir_all(&job.folder)
        .map_err(|e| format!("Couldn't create {}: {e}", job.folder.display()))?;
    let mut record = String::new();
    let result = work(paths, downloads, job, &mut record, tell).await;
    let _ = write_file(&paths.log("epic", &format!("{}-download", job.id)), record.as_bytes());
    result
}

async fn work(paths: &Paths, downloads: &Downloads, job: &Job, record: &mut String, tell: &impl Fn(Status)) -> Result<(), String> {
    let mut extra = Vec::new();
    let rest = match &job.work {
        Work::Install => {
            let server = fastest_server(paths, downloads, &job.id).await;
            if downloads.ended() {
                return Ok(());
            }
            if let Some(name) = library::folder_name(paths, &job.id).filter(|_| !library::is_installed(paths, &job.id)) {
                let folder = job.folder.join(name);
                leftovers::remember(paths, &job.id, &folder, started_before(paths, &job.id, &folder))?;
            }
            extra.extend(server.into_iter().flat_map(|server| ["--preferred-cdn".to_string(), server]));
            fetch(paths, downloads, job, &job.id, &extra, record, tell).await?;
            dlc::outdated(paths, &job.id)
        }
        Work::Repair => {
            extra.push("--repair".into());
            [vec![job.id.clone()], dlc::installed_for(paths, &job.id)].concat()
        }
        Work::Dlc { add, remove } => {
            for id in remove.iter().filter(|id| library::is_installed(paths, id)) {
                uninstall(paths, id).await?;
            }
            add.clone()
        }
    };
    for id in rest {
        if downloads.ended() {
            return Ok(());
        }
        fetch(paths, downloads, job, &id, &extra, record, tell).await?;
    }
    Ok(())
}

async fn fetch(paths: &Paths, downloads: &Downloads, job: &Job, id: &str, extra: &[String], record: &mut String, tell: &impl Fn(Status)) -> Result<(), String> {
    let (folder, parts) = (job.folder.to_string_lossy(), settings::load(paths).parts_at_once.to_string());
    let mut args = vec![
        "-y", "install", id, "--base-path", &folder, "--platform", "Windows", "--skip-sdl", "--skip-dlcs",
        "--max-workers", &parts,
    ];
    args.extend(extra.iter().map(String::as_str));
    let mut child = cli::python(paths, &paths.epic_install(), &args)
        .stdout(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(cli::start_error)?;
    if let Some(id) = child.id() {
        downloads.started(Pid::from_raw(id as i32));
    }

    let mut log = String::new();
    let mut problem = None;
    let mut progress = Progress::default();
    if let Some(stderr) = child.stderr.take() {
        let mut reader = BufReader::new(stderr);
        while let Some(line) = lines::next(&mut reader).await {
            record.push_str(line.split('?').next().unwrap_or_default());
            record.push('\n');
            if let Some(percent) = progress::checked(&line) {
                tell(Status::Checking { percent });
                continue;
            }
            if progress.read(&line) {
                tell(Status::Downloading(progress.clone()));
                continue;
            }
            if line.starts_with("[Servers]") || is_retry(&line) || is_broken_file(&line) {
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
    let status = child.wait().await.map_err(|e| e.to_string())?;
    if status.success() && problem.is_none() && library::is_installed(paths, id) {
        return Ok(());
    }
    Err(cli::explain(&log)
        .or(problem)
        .unwrap_or_else(|| "The download stopped before it finished. Resume it to continue.".into()))
}

fn is_broken_file(line: &str) -> bool {
    ["File does not match hash: ", "File is missing: ", "Other failure (see log), ", "Verification failed, "].iter().any(|text| line.contains(text))
}

fn is_retry(line: &str) -> bool {
    line.ends_with("retrying...") || line.ends_with("fetching next one...")
}

pub async fn uninstall(paths: &Paths, id: &str) -> Result<(), String> {
    cli::run(paths, &["-y", "uninstall", id]).await?;
    if library::is_installed(paths, id) {
        return Err("Couldn't remove the game. Wait for the current download to finish and try again.".into());
    }
    Ok(())
}
