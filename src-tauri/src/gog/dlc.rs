use super::info::answer;
use super::install::manifest;
use super::library::text;
use crate::dlc::Dlc;
use crate::downloads::Work;
use crate::paths::{write_file, Paths};
use serde_json::Value;
use std::path::PathBuf;

fn saved(paths: &Paths, id: &str) -> PathBuf {
    paths.cache(&format!("gog-dlc/{id}.json"))
}

pub fn installed(paths: &Paths, id: &str) -> Option<Vec<String>> {
    let manifest: Value = serde_json::from_slice(&std::fs::read(manifest(paths, id)).ok()?).ok()?;
    Some(manifest["HGLdlcs"].as_array()?.iter().filter_map(|dlc| text(&dlc["id"])).collect())
}

fn marked(paths: &Paths, id: &str, mut list: Vec<Dlc>) -> Vec<Dlc> {
    let here = if super::library::installed(paths).contains_key(id) { installed(paths, id).unwrap_or_default() } else { Vec::new() };
    list.iter_mut().for_each(|dlc| dlc.installed = here.contains(&dlc.id));
    list
}

pub fn known(paths: &Paths, id: &str) -> Vec<Dlc> {
    let list = std::fs::read(saved(paths, id)).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default();
    marked(paths, id, list)
}

pub async fn refresh(paths: &Paths, id: &str) -> Result<Vec<Dlc>, String> {
    answer(paths, id).await?;
    Ok(known(paths, id))
}

pub fn remember(paths: &Paths, id: &str, answer: &Value) {
    if let Ok(data) = serde_json::to_vec(&read(answer)) {
        let _ = write_file(&saved(paths, id), &data);
    }
}

fn read(answer: &Value) -> Vec<Dlc> {
    let found = answer["dlcs"].as_array().into_iter().flatten().filter_map(|dlc| {
        let size = ["*", "en-US"].iter().filter_map(|part| dlc["size"][part]["disk_size"].as_u64()).sum();
        Some(Dlc { id: text(&dlc["id"])?, title: text(&dlc["title"])?, size: Some(size), downloadable: size > 0, installed: false })
    });
    let mut list: Vec<Dlc> = found.collect();
    list.sort_by(|a, b| a.title.cmp(&b.title));
    list
}

pub fn wanted(work: &Work, here: Option<Vec<String>>) -> Option<Vec<String>> {
    let Work::Dlc { add, remove } = work else {
        return here;
    };
    let kept = here.unwrap_or_default().into_iter().filter(|id| !remove.contains(id) && !add.contains(id));
    Some(kept.chain(add.iter().cloned()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_change_keeps_the_other_dlc() {
        let here = || Some(vec!["1".to_string(), "2".to_string()]);
        let change = Work::Dlc { add: vec!["3".into()], remove: vec!["1".into()] };
        assert_eq!(wanted(&change, here()).unwrap(), ["2", "3"]);
        assert_eq!(wanted(&Work::Install, here()), here());
        assert_eq!(wanted(&Work::Install, None), None);
    }

    #[test]
    fn remembers_what_can_be_downloaded() {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths { data: root.path().into(), tools: root.path().into() };
        let size = |disk: u64| json!({ "*": { "disk_size": disk } });
        remember(&paths, "7", &json!({ "dlcs": [{ "id": "9", "title": "Story", "size": size(5) }, { "id": "8", "title": "Skin", "size": size(0) }] }));
        write_file(&manifest(&paths, "7"), br#"{"HGLdlcs": [{"id": "9"}]}"#).unwrap();
        let list = known(&paths, "7");
        assert_eq!(list.iter().map(|dlc| (dlc.title.as_str(), dlc.downloadable, dlc.installed)).collect::<Vec<_>>(), [("Skin", false, false), ("Story", true, false)]);
        let record = super::super::library::Record { folder: "/x".into(), size: 1, version: "1".into(), build: "1".into() };
        super::super::library::save_installed(&paths, &super::super::library::Records::from([("7".to_string(), record)])).unwrap();
        assert!(known(&paths, "7")[1].installed);
    }
}
