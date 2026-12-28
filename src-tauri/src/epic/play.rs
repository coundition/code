use super::cli;
use crate::fixes;
use crate::paths::{write_file, Paths};
use crate::runner::Launch;
use crate::stores::Store;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Deserialize)]
struct Parameters {
    game_directory: PathBuf,
    game_executable: String,
    working_directory: PathBuf,
    game_parameters: Vec<String>,
    user_parameters: Vec<String>,
    egl_parameters: Vec<String>,
    environment: HashMap<String, String>,
}

pub async fn prepare(paths: &Paths, id: &str) -> Result<Launch, String> {
    let online = ["launch", id, "--json", "--no-wine", "--skip-version-check"];
    let parameters: Parameters = match cli::json(paths, &online).await {
        Ok(parameters) => parameters,
        Err(error) if error.starts_with("Couldn't reach Epic") => {
            cli::json(paths, &["launch", id, "--json", "--no-wine", "--offline"]).await?
        }
        Err(error) => return Err(error),
    };
    let launch = Launch {
        id: id.into(),
        store: Store::Epic,
        umu_store: Store::Epic.umu(),
        program: parameters.game_directory.join(parameters.game_executable),
        args: [parameters.game_parameters, parameters.user_parameters, parameters.egl_parameters].concat(),
        folder: parameters.working_directory,
        environment: parameters.environment,
        setup: None,
    };
    if fixes::other_store_id(paths, Store::Epic, id).is_some() { through_epic(paths, launch) } else { Ok(launch) }
}

pub fn rockstar_launcher(paths: &Paths, id: &str) -> Result<Launch, String> {
    let folder = paths.prefix(Store::Epic.id(), id).join("drive_c/Program Files/Rockstar Games/Launcher");
    let program = folder.join("Launcher.exe");
    if !program.exists() {
        return Err("Play the game once first. That installs the Rockstar Games Launcher.".into());
    }
    Ok(Launch {
        id: id.into(),
        store: Store::Epic,
        umu_store: Store::Epic.umu(),
        program,
        args: vec!["-skipPatcherCheck".into()],
        folder,
        environment: HashMap::new(),
        setup: None,
    })
}

fn through_epic(paths: &Paths, mut launch: Launch) -> Result<Launch, String> {
    let launcher = paths.epic().join("EpicGamesLauncher.exe");
    let data = std::fs::read(paths.epic_launcher()).map_err(|e| format!("Couldn't read {}: {e}", paths.epic_launcher().display()))?;
    write_file(&launcher, &data)?;
    let game = std::mem::replace(&mut launch.program, launcher).display().to_string();
    let quoted = launch.args.into_iter().map(|arg| if arg.contains(' ') { format!("\"{arg}\"") } else { arg });
    launch.args = std::iter::once(game).chain(quoted).collect();
    Ok(launch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rockstar_launcher_opens_once_it_is_there() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        assert!(rockstar_launcher(&paths, "a").is_err());
        let program = paths.prefix("epic", "a").join("drive_c/Program Files/Rockstar Games/Launcher/Launcher.exe");
        write_file(&program, b"").unwrap();
        assert_eq!(rockstar_launcher(&paths, "a").unwrap().program, program);
    }

    #[test]
    fn rockstar_games_start_through_the_epic_launcher() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().join("data"), tools: folder.path().into() };
        std::fs::write(paths.epic_launcher(), "exe").unwrap();
        let launch = Launch {
            id: "a".into(),
            store: Store::Epic,
            umu_store: "egs",
            program: "/my games/Play.exe".into(),
            args: vec!["-EpicPortal".into(), "-epicusername=A B".into()],
            folder: "/my games".into(),
            environment: HashMap::new(),
            setup: None,
        };
        let launch = through_epic(&paths, launch).unwrap();
        assert_eq!(std::fs::read_to_string(&launch.program).unwrap(), "exe");
        assert!(launch.program.ends_with("EpicGamesLauncher.exe"));
        assert_eq!(launch.args, ["/my games/Play.exe", "-EpicPortal", "\"-epicusername=A B\""]);
    }
}
