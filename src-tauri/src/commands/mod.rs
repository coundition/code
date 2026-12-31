pub mod accounts;
pub mod app;
pub mod install;
pub mod library;
pub mod open;
pub mod play;
pub mod saves;
pub mod shop;
pub mod update;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

type Answer<T> = Result<T, String>;

#[derive(Clone, Serialize)]
pub struct Update<T> {
    id: String,
    #[serde(flatten)]
    status: T,
}

fn tell<T: Serialize + Clone>(app: &AppHandle, event: &str, id: &str, status: T) {
    let _ = app.emit(event, Update { id: id.into(), status });
}

fn updates<T>(list: Vec<(String, T)>) -> Vec<Update<T>> {
    list.into_iter().map(|(id, status)| Update { id, status }).collect()
}
