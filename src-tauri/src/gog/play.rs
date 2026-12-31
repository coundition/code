use super::install::info_file;
use super::{dlc, library, setup};
use crate::paths::Paths;
use crate::runner::{Launch, Setup};
use crate::stores::Store;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Deserialize)]
struct Info {
    #[serde(rename = "playTasks", default)]
    tasks: Vec<Task>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Task {
    is_primary: bool,
    path: Option<String>,
    arguments: Option<String>,
    working_dir: Option<String>,
}

pub fn prepare(paths: &Paths, id: &str) -> Result<Launch, String> {
    let record = library::installed(paths).remove(id).ok_or("This game isn't installed.")?;
    let folder = Path::new(&record.folder);
    let data = std::fs::read(folder.join(info_file(id))).map_err(|_| "The game files are missing. Uninstall the game and install it again.")?;
    let info: Info = serde_json::from_slice(&data).map_err(|e| format!("Couldn't read how to start this game: {e}"))?;
    let (path, task) = info
        .tasks
        .into_iter()
        .filter_map(|task| Some((task.path.clone()?, task)))
        .max_by_key(|(_, task)| task.is_primary)
        .ok_or("GOG doesn't say which program starts this game.")?;
    let state = [vec![record.build.clone(), record.folder.clone()], dlc::installed(paths, id).unwrap_or_default()].concat().join(" ");
    let done = paths.prefix("gog", id).join(".coundition-setup");
    let ready = std::fs::read_to_string(&done).is_ok_and(|found| found == state);
    Ok(Launch {
        id: id.into(),
        store: Store::Gog,
        umu_store: Store::Gog.umu(),
        program: setup::resolve(folder, &path),
        args: setup::split(task.arguments.as_deref().unwrap_or_default()),
        folder: setup::resolve(folder, task.working_dir.as_deref().unwrap_or_default()),
        environment: HashMap::from([("PRESSURE_VESSEL_FILESYSTEMS_RW".into(), record.folder.clone())]),
        setup: (!ready).then(|| Setup { steps: setup::steps(paths, id, &record), record: done, state }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::write_file;

    #[test]
    fn finds_the_main_program_whatever_its_case() {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths { data: root.path().join("data"), tools: root.path().into() };
        let folder = root.path().join("Game");
        write_file(&folder.join("Bin/Game.exe"), b"").unwrap();
        let info = br#"{"playTasks":[{"type":"URLTask","link":"https://x"},{"type":"FileTask","path":"manual.pdf"},
            {"isPrimary":true,"type":"FileTask","path":"bin\\GAME.exe","workingDir":"bin","arguments":"-a \"b c\""}]}"#;
        write_file(&folder.join("goggame-7.info"), info).unwrap();
        let record = library::Record { folder: folder.to_string_lossy().into(), size: 1, version: "1".into(), build: "5".into() };
        library::save_installed(&paths, &library::Records::from([("7".to_string(), record)])).unwrap();
        let launch = prepare(&paths, "7").unwrap();
        assert_eq!((launch.program, launch.folder), (folder.join("Bin/Game.exe"), folder.join("Bin")));
        assert_eq!(launch.args, ["-a", "b c"]);
        assert!(launch.setup.is_some());
        write_file(&paths.prefix("gog", "7").join(".coundition-setup"), format!("5 {}", folder.display()).as_bytes()).unwrap();
        assert!(prepare(&paths, "7").unwrap().setup.is_none());
    }
}
