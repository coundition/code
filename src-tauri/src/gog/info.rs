use super::library::{newest, text};
use super::{auth, cli, dlc};
use crate::library::InstallSize;
use crate::paths::Paths;
use serde_json::Value;
use std::path::{Component, Path};

#[derive(Debug, PartialEq)]
pub struct Info {
    pub folder: String,
    pub version: String,
    pub build: String,
    pub size: InstallSize,
}

pub async fn install_size(paths: &Paths, id: &str) -> Result<InstallSize, String> {
    Ok(load(paths, id, None).await?.size)
}

pub async fn answer(paths: &Paths, id: &str) -> Result<Value, String> {
    auth::credentials(paths).await?;
    let answer = cli::json(paths, &["info", id, "--platform", "windows"]).await?;
    dlc::remember(paths, id, &answer);
    Ok(answer)
}

pub async fn load(paths: &Paths, id: &str, dlc: Option<&[String]>) -> Result<Info, String> {
    read_info(&answer(paths, id).await?, dlc).ok_or_else(|| "GOG didn't say how to download this game.".into())
}

pub fn read_info(answer: &Value, wanted: Option<&[String]>) -> Option<Info> {
    let is_wanted = |dlc: &&Value| wanted.is_none_or(|ids| ids.iter().any(|id| dlc["id"] == id.as_str()));
    let dlcs = answer["dlcs"].as_array().into_iter().flatten().filter(is_wanted).map(|dlc| &dlc["size"]);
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
