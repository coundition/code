use super::cli;
use crate::paths::Paths;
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
    Ok(Launch {
        id: id.into(),
        store: Store::Epic,
        umu_store: Store::Epic.umu(),
        program: parameters.game_directory.join(parameters.game_executable),
        args: [parameters.game_parameters, parameters.user_parameters, parameters.egl_parameters].concat(),
        folder: parameters.working_directory,
        environment: parameters.environment,
        setup: None,
    })
}
