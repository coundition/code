use crate::paths::Paths;
use crate::shop;
use crate::stores::Store;
use crate::{epic, gog};
use serde::Serialize;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindowBuilder};

pub struct Page {
    pub title: &'static str,
    pub address: &'static str,
    pub script: &'static str,
    pub code_in: fn(&Url) -> Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum State {
    Checking,
    Connected { name: String },
    Failed { error: String },
}

#[derive(Clone, Serialize)]
struct Update {
    store: Store,
    #[serde(flatten)]
    state: State,
}

pub fn page(store: Store) -> &'static Page {
    match store {
        Store::Epic => &epic::auth::PAGE,
        Store::Gog => &gog::auth::PAGE,
    }
}

pub fn open_window(app: &AppHandle, store: Store) -> Result<(), String> {
    let label = format!("{}-sign-in", store.id());
    if let Some(window) = app.get_webview_window(&label) {
        return window.set_focus().map_err(|e| e.to_string());
    }
    let page = page(store);
    let url: Url = page.address.parse().map_err(|_| "The sign-in address is broken.".to_string())?;
    let folder = shop::folder(&app.state::<Paths>(), store).map_err(|e| format!("Couldn't create the sign-in folder: {e}"))?;
    let handle = app.clone();
    WebviewWindowBuilder::new(app, &label, WebviewUrl::External(url))
        .title(page.title)
        .inner_size(560.0, 780.0)
        .center()
        .data_directory(folder)
        .initialization_script(page.script)
        .on_new_window(|_, _| NewWindowResponse::Allow)
        .on_navigation(move |url| {
            let Some(code) = (page.code_in)(url) else {
                return true;
            };
            let (app, label) = (handle.clone(), format!("{}-sign-in", store.id()));
            tauri::async_runtime::spawn(async move {
                if let Some(window) = app.get_webview_window(&label) {
                    let _ = window.close();
                }
                finish(&app, store, &code).await;
            });
            false
        })
        .build()
        .map(|_| ())
        .map_err(|e| format!("Couldn't open the sign-in window: {e}"))
}

pub async fn finish(app: &AppHandle, store: Store, code: &str) {
    let paths = app.state::<Paths>();
    let tell = |state: State| {
        let _ = app.emit("store://sign-in", Update { store, state });
    };
    tell(State::Checking);
    let result = match store {
        Store::Epic => epic::auth::sign_in(&paths, code).await,
        Store::Gog => gog::auth::sign_in(&paths, code).await,
    };
    tell(match result {
        Ok(name) => State::Connected { name },
        Err(error) => State::Failed { error },
    });
}
