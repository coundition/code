use super::library::{self, newest, text, Record};
use super::{auth, cli, setup};
use crate::downloads::{Downloads, Job, Status};
use crate::leftovers;
use crate::library::InstallSize;
use crate::lines;
use crate::paths::{write_file, Paths};
use crate::progress::{self, Progress};
use crate::settings;
use nix::unistd::Pid;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use tokio::io::BufReader;

#[derive(Debug, PartialEq)]
struct Info {
    folder: String,
    version: String,
    build: String,
    size: InstallSize,
}

const NO_SPACE: i32 = 2;
const RESUME_FILE: &str = ".gogdl-resume";

pub fn info_file(id: &str) -> String {
    format!("goggame-{id}.info")
}

pub fn manifest(paths: &Paths, id: &str) -> PathBuf {
    paths.gog().join("heroic_gogdl/manifests").join(id)
}

pub async fn install_size(paths: &Paths, id: &str) -> Result<InstallSize, String> {
    Ok(info(paths, id).await?.size)
}

async fn info(paths: &Paths, id: &str) -> Result<Info, String> {
    auth::credentials(paths).await?;
    let answer: Value = cli::json(paths, &["info", id, "--platform", "windows"]).await?;
    read_info(&answer).ok_or_else(|| "GOG didn't say how to download this game.".into())
}

fn read_info(answer: &Value) -> Option<Info> {
    let dlcs = answer["dlcs"].as_array().into_iter().flatten().map(|dlc| &dlc["size"]);
    let parts: Vec<&Value> = dlcs.chain([&answer["size"]]).flat_map(|size| [&size["*"], &size["en-US"]]).collect();
    let sum = |key: &str| parts.iter().filter_map(|part| part[key].as_u64()).sum();
    let folder = text(&answer["folder_name"])?;
    let inside = Path::new(&folder).components().all(|part| matches!(part, Component::Normal(_)));
    let build = newest(&answer["builds"])?;
    let id = text(&build["build_id"])?;
    inside.then_some(Info {
        folder,
        version: text(&build["version_name"]).unwrap_or_else(|| id.clone()),
        build: id,
        size: InstallSize { download: sum("download_size"), disk: sum("disk_size") },
    })
}

pub async fn download(paths: &Paths, downloads: &Downloads, job: &Job, tell: &impl Fn(Status)) -> Result<(), String> {
    let id = job.id.as_str();
    std::fs::create_dir_all(&job.folder).map_err(|e| format!("Couldn't create {}: {e}", job.folder.display()))?;
    let info = info(paths, id).await?;
    if downloads.ended() {
        return Ok(());
    }
    let before = library::installed(paths).remove(id).map(|record| PathBuf::from(record.folder)).filter(|folder| folder.is_dir());
    let (verb, target, folder) = match before {
        Some(folder) => ("update", folder.clone(), folder),
        None => ("download", job.folder.clone(), job.folder.join(&info.folder)),
    };
    if !folder.join(info_file(id)).is_file() {
        let _ = std::fs::remove_file(manifest(paths, id));
    }
    if verb == "download" {
        leftovers::remember(paths, id, &folder, folder.join(RESUME_FILE).is_file())?;
    }
    let parts = settings::load(paths).parts_at_once.to_string();
    let mut record = String::new();
    let target = target.to_string_lossy();
    let game = [verb, id, "--platform", "windows", "--build", &info.build, "--path", &target, "--with-dlcs", "--max-workers", &parts];
    let mut result = run(paths, downloads, &game, &folder, &mut record, tell).await;
    if result.is_ok() && !downloads.ended() {
        let libraries = setup::libraries(paths, id);
        if !libraries.is_empty() {
            let (ids, target) = (libraries.join(","), paths.redist());
            let path = target.to_string_lossy();
            result = run(paths, downloads, &["redist", "--ids", &ids, "--path", &path, "--max-workers", &parts], &target, &mut record, tell).await;
        }
    }
    let _ = write_file(&paths.log("gog", &format!("{id}-download")), record.as_bytes());
    result?;
    if downloads.ended() {
        return Ok(());
    }
    if !folder.join(info_file(id)).is_file() {
        return Err("The download finished, but the file that says how to start the game is missing.".into());
    }
    let mut records = library::installed(paths);
    library::set_latest(paths, id, &info.build)?;
    let entry = Record { folder: folder.to_string_lossy().into(), size: info.size.disk, version: info.version, build: info.build };
    records.insert(id.into(), entry);
    library::save_installed(paths, &records)
}

fn files_done(folder: &Path) -> u64 {
    std::fs::read(folder.join(RESUME_FILE)).map_or(0, |list| list.iter().filter(|byte| **byte == b'\n').count() as u64)
}

async fn run(paths: &Paths, downloads: &Downloads, args: &[&str], folder: &Path, record: &mut String, tell: &impl Fn(Status)) -> Result<(), String> {
    let program = if args[0] == "download" { paths.gog_install() } else { paths.gogdl() };
    let mut child = cli::python(paths, &program, args)
        .stdout(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(cli::start_error)?;
    if let Some(id) = child.id() {
        downloads.started(Pid::from_raw(id as i32));
    }
    let start = record.len();
    let mut progress = Progress::default();
    if let Some(stderr) = child.stderr.take() {
        let mut reader = BufReader::new(stderr);
        while let Some(line) = lines::next(&mut reader).await {
            record.push_str(line.split('?').next().unwrap_or_default());
            record.push('\n');
            if let Some(percent) = progress::checked(&line) {
                tell(Status::Checking { percent });
            }
            if progress.read(&line) {
                progress.parts_done = files_done(folder).min(progress.parts);
                tell(Status::Downloading(progress.clone()));
            }
        }
    }
    let status = child.wait().await.map_err(|e| e.to_string())?;
    if status.success() {
        return Ok(());
    }
    if status.code() == Some(NO_SPACE) {
        return Err("There isn't enough space in this folder. Free some up and resume the download.".into());
    }
    Err(cli::explain(&record[start..]).unwrap_or_else(|| "The download stopped before it finished. Resume it to continue.".into()))
}

pub async fn uninstall(paths: &Paths, id: &str) -> Result<(), String> {
    let record = library::installed(paths).remove(id).ok_or("This game isn't installed.")?;
    let folder = Path::new(&record.folder);
    if folder.exists() {
        if !folder.join(info_file(id)).is_file() {
            return Err(format!("{} doesn't look like this game's folder any more, so nothing was deleted.", folder.display()));
        }
        tokio::fs::remove_dir_all(folder).await.map_err(|e| format!("Couldn't delete {}: {e}", folder.display()))?;
    }
    let _ = std::fs::remove_file(manifest(paths, id));
    let mut records = library::installed(paths);
    records.remove(id);
    library::save_installed(paths, &records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloads;
    use crate::stores::Store;
    use serde_json::json;
    use std::sync::Mutex;

    const HELPER: &str = r#"
import json, os, sys
root = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[3:]
with open(root + '/calls', 'a') as calls:
    calls.write(' '.join(args) + '\n')
if args[0] == 'auth':
    print(json.dumps({'access_token': 't', 'user_id': '1'}))
elif args[0] == 'info':
    build = open(root + '/build').read()
    print(json.dumps({'folder_name': 'My Game', 'dlcs': [{'size': {'*': {'download_size': 1, 'disk_size': 2}}}],
        'size': {'*': {'download_size': 10, 'disk_size': 20}, 'en-US': {'download_size': 100, 'disk_size': 200}, 'de-DE': {'download_size': 1000, 'disk_size': 2000}},
        'builds': {'items': [{'build_id': build, 'branch': None, 'version_name': '1.' + build}]}}))
elif args[0] in ('download', 'update'):
    path = args[args.index('--path') + 1]
    path = path + '/My Game' if args[0] == 'download' else path
    os.makedirs(path, exist_ok=True)
    open(path + '/goggame-7.info', 'w').write('{}')
    manifests = os.environ['GOGDL_CONFIG_PATH'] + '/heroic_gogdl/manifests'
    os.makedirs(manifests, exist_ok=True)
    json.dump({'version': 2, 'dependencies': ['MSVC2019'], 'products': []}, open(manifests + '/7', 'w'))
    open(path + '/.gogdl-resume', 'w').write('a::one\nb::two\n')
    print('[V2] INFO: Deleted: 0 New: 3 Changed: 1', file=sys.stderr)
    print('[PROGRESS] INFO: = Progress: 50.00 5/10, Running for: 00:00:01, ETA: 00:00:01', file=sys.stderr)
    print('[PROGRESS] INFO:  + Disk\t- 1.00 MiB/s (write) / 0.00 MiB/s (read)', file=sys.stderr)
"#;

    fn fake(helper: &str) -> (tempfile::TempDir, Paths, Job) {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().to_path_buf();
        for name in ["gogdl", "gog_install.py"] {
            std::fs::write(root.join(name), helper).unwrap();
        }
        std::fs::write(root.join("build"), "1").unwrap();
        let paths = Paths { data: root.join("data"), tools: root.clone() };
        (folder, paths, Job { store: Store::Gog, id: "7".into(), folder: root.join("games") })
    }

    async fn collect(paths: &Paths, job: &Job) -> Vec<Status> {
        let seen = Mutex::new(Vec::new());
        downloads::run(paths, &Downloads::default(), job, |status| seen.lock().unwrap().push(status)).await;
        seen.into_inner().unwrap()
    }

    #[tokio::test]
    async fn installs_updates_and_uninstalls() {
        let (_keep, paths, job) = fake(HELPER);
        let calls = || std::fs::read_to_string(paths.tools.join("calls")).unwrap();
        let seen = collect(&paths, &job).await;
        assert!(matches!(&seen[1], Status::Downloading(p) if p.percent == 50.0 && p.total == 10.0));
        assert_eq!(seen.last(), Some(&Status::Done));
        let folder = job.folder.join("My Game");
        let expected = Record { folder: folder.to_string_lossy().into(), size: 222, version: "1.1".into(), build: "1".into() };
        assert_eq!(library::installed(&paths)["7"], expected);
        assert!(calls().contains("redist --ids MSVC2019 --path"));

        std::fs::write(paths.tools.join("build"), "2").unwrap();
        assert_eq!(collect(&paths, &job).await.last(), Some(&Status::Done));
        assert!(calls().contains(&format!("update 7 --platform windows --build 2 --path {}", folder.display())));
        assert_eq!(library::installed(&paths)["7"].build, "2");

        uninstall(&paths, "7").await.unwrap();
        assert!(!folder.exists() && job.folder.exists() && !manifest(&paths, "7").exists());
        assert!(library::installed(&paths).is_empty());
    }

    #[tokio::test]
    async fn uninstall_keeps_a_game_that_was_installed_meanwhile() {
        let (_keep, paths, job) = fake(HELPER);
        let folder = job.folder.join("Big");
        for number in 0..3000 {
            write_file(&folder.join(format!("{number}/file")), b"").unwrap();
        }
        write_file(&folder.join(info_file("7")), b"{}").unwrap();
        let record = |folder: &Path| Record { folder: folder.to_string_lossy().into(), size: 1, version: "1".into(), build: "1".into() };
        let mut records = library::Records::from([("7".to_string(), record(&folder))]);
        library::save_installed(&paths, &records).unwrap();
        let (removed, _) = tokio::join!(uninstall(&paths, "7"), async {
            records.insert("8".into(), record(&job.folder));
            library::save_installed(&paths, &records).unwrap();
        });
        removed.unwrap();
        assert_eq!(library::installed(&paths).into_keys().collect::<Vec<_>>(), ["8"]);
    }

    #[tokio::test]
    async fn uninstall_never_deletes_a_folder_that_is_not_the_game() {
        let (_keep, paths, job) = fake(HELPER);
        std::fs::create_dir_all(&job.folder).unwrap();
        let record = Record { folder: job.folder.to_string_lossy().into(), size: 1, version: "1".into(), build: "1".into() };
        library::save_installed(&paths, &library::Records::from([("7".to_string(), record)])).unwrap();
        assert!(uninstall(&paths, "7").await.is_err());
        assert!(job.folder.exists() && library::installed(&paths).contains_key("7"));
    }

    #[tokio::test]
    async fn an_expired_sign_in_stops_before_the_download() {
        let (_keep, paths, job) = fake("print('null')\n");
        let seen = collect(&paths, &job).await;
        assert!(matches!(seen.last(), Some(Status::Failed { error }) if error.contains("expired")));
    }

    #[test]
    fn refuses_folders_outside_the_chosen_one() {
        let answer = |folder: &str| json!({ "folder_name": folder, "size": {}, "builds": { "items": [{ "build_id": "1", "branch": null }] } });
        assert!(read_info(&answer("Game")).is_some());
        for bad in ["", "..", "../x", "/etc"] {
            assert!(read_info(&answer(bad)).is_none(), "{bad}");
        }
    }

    #[tokio::test]
    async fn counts_the_files_that_are_done() {
        let (_folder, paths, job) = fake(HELPER);
        let seen = collect(&paths, &job).await;
        let counts = seen.iter().find_map(|status| match status {
            Status::Downloading(progress) => Some((progress.parts_done, progress.parts)),
            _ => None,
        });
        assert_eq!(counts, Some((2, 4)));
    }
}
