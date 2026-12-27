use crate::background;
use crate::paths::check_id;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

pub const OPTION: &str = "--play";

#[derive(Default)]
pub struct Wanted(Mutex<Option<String>>);

impl Wanted {
    pub fn take(&self) -> Option<String> {
        self.0.lock().unwrap().take()
    }
}

fn game(args: &[String]) -> Option<&String> {
    let position = args.iter().position(|arg| arg == OPTION)?;
    args.get(position + 1).filter(|id| check_id(id).is_ok())
}

pub fn open(app: &AppHandle, args: &[String]) {
    match game(args) {
        Some(id) => {
            *app.state::<Wanted>().0.lock().unwrap() = Some(id.clone());
            let _ = app.emit("app://play", ());
        }
        None => background::show(app),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_valid_game_starts_without_the_window() {
        let find = |args: &[&str]| game(&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>()).cloned();
        assert_eq!(find(&["coundition", "--play", "Catnip"]).as_deref(), Some("Catnip"));
        for bad in [&["coundition"][..], &["coundition", "--play"], &["coundition", "--play", "../x"]] {
            assert_eq!(find(bad), None);
        }
    }
}
