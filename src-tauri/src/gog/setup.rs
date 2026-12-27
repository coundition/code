use super::install::manifest;
use super::library::{text, Record};
use crate::paths::Paths;
use crate::runner::Step;
use serde_json::Value;
use std::path::Path;

const INTERPRETER: &str = "ISI";

fn read(path: &Path) -> Value {
    std::fs::read(path).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default()
}

fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn shared(paths: &Paths) -> Value {
    read(&paths.redist().join(".gogdl-redist-manifest"))
}

fn needed(manifest: &Value) -> Vec<String> {
    let mut found: Vec<String> = match manifest["version"].as_u64() {
        Some(1) => list(&manifest["product"]["depots"]).filter_map(|depot| text(&depot["redist"])).collect(),
        _ => list(&manifest["dependencies"]).filter_map(text).collect(),
    };
    if manifest["scriptInterpreter"] == true {
        found.push(INTERPRETER.into());
    }
    found.sort();
    found.dedup();
    found
}

pub fn libraries(paths: &Paths, id: &str) -> Vec<String> {
    let mut ids = needed(&read(&manifest(paths, id)));
    if !ids.is_empty() {
        ids.extend(list(&shared(paths)["HGLInstalled"]).filter_map(text));
        ids.sort();
        ids.dedup();
    }
    ids
}

pub fn steps(paths: &Paths, id: &str, record: &Record) -> Vec<Step> {
    let manifest = read(&manifest(paths, id));
    let mut steps = scripts(paths, id, record, &manifest);
    let shared = shared(paths);
    for library in needed(&manifest).iter().filter(|library| *library != INTERPRETER) {
        let depot = list(&shared["depots"]).find(|depot| depot["dependencyId"] == **library);
        let Some(program) = depot.and_then(|depot| text(&depot["executable"]["path"])).map(|path| paths.redist().join(path)) else {
            continue;
        };
        let args = split(depot.and_then(|depot| depot["executable"]["arguments"].as_str()).unwrap_or_default());
        if !program.is_file() {
            continue;
        }
        steps.push(if program.extension().is_some_and(|kind| kind == "msi") {
            Step { program: "msiexec".into(), args: [vec!["/i".into(), windows(&program)], args].concat() }
        } else {
            Step { program, args }
        });
    }
    steps
}

fn scripts(paths: &Paths, id: &str, record: &Record, manifest: &Value) -> Vec<Step> {
    let folder = Path::new(&record.folder);
    let support = folder.join("gog-support");
    let args = |product: &str| {
        vec![
            "/VERYSILENT".into(),
            format!("/DIR={}", windows(folder)),
            "/Language=English".into(),
            "/LANG=English".into(),
            format!("/ProductId={product}"),
            "/galaxyclient".into(),
            format!("/buildId={}", record.build),
            format!("/versionName={}", record.version),
            "/lang-code=en-US".into(),
            format!("/supportDir={}", windows(&support)),
            "/nodesktopshorctut".into(),
            "/nodesktopshortcut".into(),
        ]
    };
    let found: Vec<Step> = if manifest["version"] == 1 {
        list(&manifest["product"]["support_commands"])
            .filter(|command| list(&command["languages"]).any(|language| language == "English" || language == "Neutral"))
            .filter_map(|command| Some((text(&command["gameID"])?, text(&command["executable"])?)))
            .map(|(product, program)| Step { program: resolve(&support.join(&product), &program), args: args(&product) })
            .collect()
    } else {
        let owned: Vec<&Value> = list(&manifest["HGLdlcs"]).map(|dlc| &dlc["id"]).collect();
        let products = list(&manifest["products"]).filter(|product| product["productId"] == id || owned.contains(&&product["productId"]));
        products
            .filter_map(|product| {
                let own = text(&product["productId"])?;
                let program = if manifest["scriptInterpreter"] == true {
                    paths.redist().join("__redist/ISI/scriptinterpreter.exe")
                } else {
                    resolve(&support.join(&own), &text(&product["temp_executable"])?)
                };
                Some(Step { program, args: args(&own) })
            })
            .collect()
    };
    found.into_iter().filter(|step| step.program.is_file()).collect()
}

fn windows(path: &Path) -> String {
    format!("Z:{}", path.to_string_lossy().replace('/', "\\"))
}

pub fn resolve(root: &Path, path: &str) -> std::path::PathBuf {
    path.split(['\\', '/']).filter(|part| !part.is_empty() && *part != ".").fold(root.to_path_buf(), |folder, part| {
        let exact = folder.join(part);
        if exact.exists() {
            return exact;
        }
        let entries = std::fs::read_dir(&folder).into_iter().flatten().flatten();
        entries.map(|entry| entry.path()).find(|path| path.file_name().is_some_and(|name| name.to_string_lossy().to_lowercase() == part.to_lowercase())).unwrap_or(exact)
    })
}

pub fn split(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part: Option<String> = None;
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                part.get_or_insert_default();
            }
            c if c.is_whitespace() && !quoted => parts.extend(part.take()),
            c => part.get_or_insert_default().push(c),
        }
    }
    parts.extend(part);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::write_file;
    use serde_json::json;

    #[test]
    fn splits_like_windows_and_keeps_backslashes() {
        assert_eq!(split(r#"-conf "..\my game.conf"  -x """#), [r"-conf", r"..\my game.conf", "-x", ""]);
        assert!(split("  ").is_empty());
    }

    #[test]
    fn runs_the_game_script_and_then_its_libraries() {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths { data: root.path().into(), tools: root.path().into() };
        let put = |path: &Path, value: Value| write_file(path, value.to_string().as_bytes()).unwrap();
        put(&manifest(&paths, "7"), json!({
            "version": 2, "scriptInterpreter": true, "dependencies": ["XNA_40", "MSVC2019", "ScummVM"],
            "products": [{ "productId": "7" }, { "productId": "8" }, { "productId": "9" }], "HGLdlcs": [{ "id": "8" }]
        }));
        assert_eq!(libraries(&paths, "7"), ["ISI", "MSVC2019", "ScummVM", "XNA_40"]);
        put(&paths.redist().join(".gogdl-redist-manifest"), json!({ "HGLInstalled": ["DirectX"], "depots": [
            { "dependencyId": "MSVC2019", "executable": { "path": "__redist/vc.exe", "arguments": "/install /quiet" } },
            { "dependencyId": "XNA_40", "executable": { "path": "__redist/xna.msi", "arguments": "/qn" } },
            { "dependencyId": "ScummVM", "executable": { "path": "", "arguments": "" } }
        ] }));
        for name in ["vc.exe", "xna.msi", "ISI/scriptinterpreter.exe"] {
            put(&paths.redist().join("__redist").join(name), json!(0));
        }
        assert!(libraries(&paths, "7").contains(&"DirectX".to_string()));
        let record = Record { folder: "/games/My Game".into(), size: 1, version: "1.0".into(), build: "5".into() };
        let steps = steps(&paths, "7", &record);
        assert_eq!(steps.len(), 4);
        assert!(steps[0].args.contains(&r"/DIR=Z:\games\My Game".to_string()) && steps[0].args.contains(&"/ProductId=7".to_string()));
        assert!(steps[1].args.contains(&"/ProductId=8".to_string()));
        assert_eq!(steps[2].args, ["/install", "/quiet"]);
        assert_eq!((steps[3].program.to_str(), steps[3].args[0].as_str(), steps[3].args[2].as_str()), (Some("msiexec"), "/i", "/qn"));
    }
}
