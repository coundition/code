use super::backups::{Kind, Owner};
use super::sync::{Conflict, Keep, Saves};
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use std::path::{Path, PathBuf};

const HELPER: &str = r#"
import os, shutil, sys
from save_files import answer, checksum, fingerprint, scan
action, game, profile, install = sys.argv[1:5]
cloud = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cloud')
folder = os.path.join(profile, 'Saved Games', 'Game')
if os.path.exists(cloud + '-broken') and action != 'look':
    sys.exit('[Saves] ERROR: The store is down.')
if action == 'fetch':
    shutil.copytree(cloud, sys.argv[5], dirs_exist_ok=True)
if action == 'upload':
    shutil.rmtree(cloud, ignore_errors=True)
    shutil.copytree(folder, cloud)
sums = lambda found: [[name, checksum(path)] for name, path in found.items()]
here, there = scan(folder), scan(cloud)
answer({'': folder}, {'': here}, fingerprint(sums(there)), 5, bool(here) and sorted(sums(here)) == sorted(sums(there)))
"#;

struct Computer {
    root: tempfile::TempDir,
    paths: Paths,
}

impl Computer {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths { data: root.path().join("data"), tools: root.path().join("tools") };
        std::fs::create_dir_all(&paths.data).unwrap();
        write_file(&paths.epic_saves(), HELPER.as_bytes()).unwrap();
        write_file(&paths.tools.join("save_files.py"), include_bytes!("../../engine/save_files.py")).unwrap();
        Computer { root, paths }
    }

    fn saves(&self) -> Saves<'_> {
        Saves::of(&self.paths, self.root.path().join("backups"), Store::Epic, "Game", "My: Game".into(), self.install())
    }

    fn install(&self) -> PathBuf {
        self.root.path().join("games/Game")
    }

    fn save(&self, name: &str) -> PathBuf {
        self.paths.profile("epic", "Game").join("Saved Games/Game").join(name)
    }

    fn cloud(&self, name: &str) -> PathBuf {
        self.paths.tools.join("cloud").join(name)
    }

    async fn sync(&self) -> Option<Conflict> {
        self.saves().sync().await.unwrap()
    }
}

fn put(path: &Path, text: &str) {
    write_file(path, text.as_bytes()).unwrap();
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[tokio::test]
async fn follows_the_side_that_changed() {
    let pc = Computer::new();
    assert_eq!(pc.sync().await, None);
    put(&pc.save("a"), "one");
    assert_eq!(pc.sync().await, None);
    assert_eq!(read(&pc.cloud("a")), "one");
    put(&pc.cloud("a"), "two");
    put(&pc.cloud("deep/b"), "new");
    assert_eq!(pc.sync().await, None);
    assert_eq!((read(&pc.save("a")), read(&pc.save("deep/b"))), ("two".into(), "new".into()));
    std::fs::remove_file(pc.save("a")).unwrap();
    assert_eq!(pc.sync().await, None);
    assert!(!pc.cloud("a").exists() && pc.cloud("deep/b").exists());
    std::fs::remove_dir_all(pc.save("")).unwrap();
    assert_eq!(pc.sync().await, None);
    assert_eq!((read(&pc.save("deep/b")), read(&pc.cloud("deep/b"))), ("new".into(), "new".into()));
}

#[tokio::test]
async fn asks_when_both_sides_changed_and_keeps_the_other_copy() {
    for (keep, kept, other) in [(Keep::Computer, "mine", "theirs"), (Keep::Cloud, "theirs", "mine")] {
        let pc = Computer::new();
        put(&pc.save("a"), "mine");
        put(&pc.cloud("a"), "theirs");
        assert!(pc.sync().await.is_some());
        assert_eq!((read(&pc.save("a")), read(&pc.cloud("a"))), ("mine".into(), "theirs".into()));
        pc.saves().settle(keep).await.unwrap();
        assert_eq!((read(&pc.save("a")), read(&pc.cloud("a"))), (kept.into(), kept.into()));
        assert_eq!(pc.sync().await, None);
        let owner = pc.saves().owner;
        let backup = owner.folder().join(&owner.list()[0].name).join("profile/Saved Games/Game/a");
        assert_eq!(read(&backup), other);
    }
}

#[tokio::test]
async fn a_failed_transfer_changes_nothing_and_is_tried_again() {
    let pc = Computer::new();
    put(&pc.save("a"), "one");
    pc.sync().await;
    put(&pc.cloud("a"), "two");
    put(&pc.paths.tools.join("cloud-broken"), "");
    assert_eq!(pc.saves().sync().await.unwrap_err(), "The store is down.");
    assert_eq!(read(&pc.save("a")), "one");
    std::fs::remove_file(pc.paths.tools.join("cloud-broken")).unwrap();
    pc.sync().await;
    assert_eq!(read(&pc.save("a")), "two");
}

fn restore(owner: &Owner, name: &str) {
    owner.restore(name, &[]).unwrap();
}

#[test]
fn backs_up_only_changes_and_restores_them() {
    let pc = Computer::new();
    let owner = pc.saves().owner;
    let cache = pc.paths.profile("epic", "Game").join("AppData/Local/Game/Cache/x");
    put(&pc.save("a"), "one");
    put(&cache, "junk");
    assert!(owner.after_playing(&[]).unwrap());
    assert!(!owner.after_playing(&[]).unwrap());
    let first = owner.list()[0].name.clone();
    assert_eq!(owner.list()[0].size, 3);
    assert!(owner.folder().ends_with("My  Game (epic Game)"));
    put(&pc.save("a"), "second");
    put(&pc.save("b"), "extra");
    restore(&owner, &first);
    assert_eq!((read(&pc.save("a")), pc.save("b").exists(), read(&cache)), ("one".into(), false, "junk".into()));
    let before = owner.list().into_iter().find(|backup| backup.name != first).unwrap();
    assert_eq!(before.size, 11);
    restore(&owner, &before.name);
    assert_eq!(read(&pc.save("b")), "extra");
    assert!(owner.restore("../data", &[]).is_err());
}

#[test]
fn covers_saves_in_the_game_folder_and_keeps_manual_copies() {
    let pc = Computer::new();
    let owner = pc.saves().owner;
    let save = pc.install().join("saves/a");
    put(&save, "0");
    put(&pc.install().join("game.exe"), "program");
    assert!(owner.make(&[save.clone()], Kind::Manual).unwrap());
    for turn in 1..=7 {
        put(&save, &turn.to_string());
        owner.make(&[save.clone()], Kind::Automatic).unwrap();
    }
    let names: Vec<String> = owner.list().into_iter().map(|backup| backup.name).collect();
    assert_eq!((names.len(), names.iter().filter(|name| name.ends_with("manual")).count()), (6, 1));
    let manual = names.iter().find(|name| name.ends_with("manual")).unwrap();
    owner.restore(manual, &[save.clone()]).unwrap();
    assert_eq!((read(&save), read(&pc.install().join("game.exe"))), ("0".into(), "program".into()));
    std::fs::remove_dir_all(pc.install()).unwrap();
    assert!(owner.restore(manual, &[]).unwrap_err().contains("Install the game first"));
}
