use crate::commands::open::xdg_open;
use crate::paths::Paths;
use crate::shop_entrance::{self, Entrance};
use crate::stores::Store;
use serde::{Deserialize, Serialize};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::window::Color;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, Url, Webview, WebviewUrl};

const LAUNCHER_SCHEMES: [&str; 2] = ["com.epicgames.launcher", "goggalaxy"];
const BACKGROUND: Color = Color(23, 22, 20, 255);
const UNSEEN: Area = Area { x: 0.0, y: 0.0, width: 1.0, height: 1.0 };
const PAUSE: &str = "document.querySelectorAll('video, audio').forEach((media) => media.pause())";

const LINK_HOST: &str = "coundition.invalid";
const OPEN_LINKS: &str = r#"
addEventListener('click', (event) => {
  const link = event.composedPath().find((part) => part instanceof HTMLAnchorElement)
  if (event.defaultPrevented || link?.target !== '_blank' || !/^https?:$/.test(link.protocol)) return
  event.preventDefault()
  location.href = 'https://coundition.invalid/?link=' + encodeURIComponent(link.href)
})
"#;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    Store,
    Wishlist,
    Free,
    Dreamlist,
    Account,
}

#[derive(Clone, Copy, Deserialize)]
pub struct Area {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    Back,
    Forward,
    Reload,
}

#[derive(Clone, Serialize)]
#[serde(tag = "event", rename_all = "lowercase")]
enum News {
    Loading { host: String },
    Loaded { host: String },
    Library,
    Download,
}

#[derive(Clone, Serialize)]
struct Update {
    store: Store,
    #[serde(flatten)]
    news: News,
}

impl From<Area> for Rect {
    fn from(area: Area) -> Rect {
        Rect {
            position: LogicalPosition::new(area.x, area.y).into(),
            size: LogicalSize::new(area.width.max(1.0), area.height.max(1.0)).into(),
        }
    }
}

fn address(store: Store, section: Section) -> Option<&'static str> {
    match (store, section) {
        (Store::Epic, Section::Store) => Some("https://store.epicgames.com/"),
        (Store::Epic, Section::Wishlist) => Some("https://store.epicgames.com/wishlist"),
        (Store::Epic, Section::Free) => Some("https://store.epicgames.com/free-games"),
        (Store::Epic, Section::Account) => Some("https://www.epicgames.com/account/personal"),
        (Store::Epic, Section::Dreamlist) => None,
        (Store::Gog, Section::Store) => Some("https://www.gog.com/"),
        (Store::Gog, Section::Wishlist) => Some("https://www.gog.com/account/wishlist"),
        (Store::Gog, Section::Dreamlist) => Some("https://www.gog.com/dreamlist"),
        (Store::Gog, Section::Account) => Some("https://www.gog.com/account"),
        (Store::Gog, Section::Free) => None,
    }
}

fn label(store: Store) -> String {
    format!("{}-shop", store.id())
}

pub fn folder(paths: &Paths, store: Store) -> std::io::Result<PathBuf> {
    let folder = paths.web(store.id());
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder)?;
    Ok(folder)
}

fn find(app: &AppHandle, store: Store) -> Option<Webview> {
    app.get_webview(&label(store))
}

fn belongs(store: Store, url: &Url) -> bool {
    let home = match store {
        Store::Epic => "epicgames.com",
        Store::Gog => "gog.com",
    };
    url.scheme() == "https" && url.host_str().is_some_and(|host| host == home || host.ends_with(&format!(".{home}")))
}

fn new_tab(url: &Url) -> Option<Url> {
    if url.host_str() != Some(LINK_HOST) {
        return None;
    }
    let link: Url = url.query_pairs().find(|(key, _)| key == "link")?.1.parse().ok()?;
    matches!(link.scheme(), "http" | "https").then_some(link)
}

fn tell(app: &AppHandle, store: Store, news: News) {
    let _ = app.emit_to("main", "shop://page", Update { store, news });
}

pub fn open(app: &AppHandle, store: Store, section: Section, area: Area, go: bool) -> tauri::Result<()> {
    let Some(url) = address(store, section).and_then(|address| address.parse::<Url>().ok()) else {
        return Ok(());
    };
    if let Some(webview) = find(app, store) {
        if go && !app.state::<Entrance>().redirect(store, &url) {
            webview.navigate(url)?;
        }
        webview.set_bounds(area.into())?;
        return webview.show();
    }
    add(app, store, url, area, true)
}

pub fn prepare(app: &AppHandle, store: Store) -> tauri::Result<()> {
    let Some(url) = address(store, Section::Store).and_then(|address| address.parse().ok()) else {
        return Ok(());
    };
    if find(app, store).is_some() {
        return Ok(());
    }
    add(app, store, url, UNSEEN, false)?;
    hide(app, store)
}

fn add(app: &AppHandle, store: Store, url: Url, area: Area, focused: bool) -> tauri::Result<()> {
    let Some(window) = app.get_window("main") else {
        return Ok(());
    };
    let handle = app.clone();
    let enters = app.state::<Entrance>().needed(store);
    let first = if enters { "about:blank".parse().unwrap_or_else(|_| url.clone()) } else { url.clone() };
    let page = WebviewBuilder::new(label(store), WebviewUrl::External(first))
        .background_color(BACKGROUND)
        .focused(focused)
        .data_directory(folder(&app.state::<Paths>(), store)?)
        .initialization_script(OPEN_LINKS)
        .on_navigation(move |url| {
            if LAUNCHER_SCHEMES.contains(&url.scheme()) {
                tell(&handle, store, News::Library);
                return false;
            }
            let Some(link) = new_tab(url) else {
                return true;
            };
            if belongs(store, &link) {
                if let Some(webview) = find(&handle, store) {
                    let _ = webview.navigate(link);
                }
            } else {
                let _ = xdg_open(link.as_str());
            }
            false
        })
        .on_new_window(|_, _| NewWindowResponse::Allow)
        .on_download(move |webview, _| {
            tell(webview.app_handle(), store, News::Download);
            false
        })
        .on_page_load(move |webview, page| {
            let Some(host) = page.url().host_str().map(str::to_string) else {
                return;
            };
            let news = match page.event() {
                PageLoadEvent::Started => News::Loading { host },
                PageLoadEvent::Finished => News::Loaded { host },
            };
            tell(webview.app_handle(), store, news);
        });
    let Rect { position, size } = area.into();
    let host = url.host_str().unwrap_or_default().to_string();
    window.add_child(page, position, size)?;
    if enters {
        tell(app, store, News::Loading { host });
        shop_entrance::enter(app, store, label(store), url);
    }
    Ok(())
}

pub fn resize(app: &AppHandle, store: Store, area: Area) -> tauri::Result<()> {
    find(app, store).map_or(Ok(()), |webview| webview.set_bounds(area.into()))
}

pub fn hide(app: &AppHandle, store: Store) -> tauri::Result<()> {
    let Some(webview) = find(app, store) else {
        return Ok(());
    };
    let _ = webview.eval(PAUSE);
    webview.hide()
}

pub fn close(app: &AppHandle, store: Store) -> tauri::Result<()> {
    find(app, store).map_or(Ok(()), |webview| webview.close())
}

pub fn step(app: &AppHandle, store: Store, step: Step) -> tauri::Result<()> {
    let Some(webview) = find(app, store) else {
        return Ok(());
    };
    match step {
        Step::Back => webview.eval("history.back()"),
        Step::Forward => webview.eval("history.forward()"),
        Step::Reload => webview.reload(),
    }
}

pub fn current(app: &AppHandle, store: Store) -> Option<Url> {
    find(app, store)?.url().ok()
}

pub fn forget(app: &AppHandle, store: Store) -> Result<(), String> {
    app.state::<Entrance>().forget(store);
    if let Some(webview) = find(app, store) {
        let _ = webview.clear_all_browsing_data();
        webview.close().map_err(|e| e.to_string())?;
    }
    match std::fs::remove_dir_all(app.state::<Paths>().web(store.id())) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(format!("Couldn't delete the store's sign-in: {error}")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_address_belongs_to_its_store() {
        for store in Store::ALL {
            for section in [Section::Store, Section::Wishlist, Section::Free, Section::Dreamlist, Section::Account] {
                if let Some(address) = address(store, section) {
                    assert!(belongs(store, &address.parse().unwrap()), "{address}");
                }
            }
        }
    }

    #[test]
    fn other_sites_do_not_belong_to_a_store() {
        for address in ["https://notgog.com/", "https://gog.com.example.org/", "http://www.gog.com/", "https://www.epicgames.com/"] {
            assert!(!belongs(Store::Gog, &address.parse().unwrap()), "{address}");
        }
    }

    #[test]
    fn only_web_links_open_from_a_new_tab_link() {
        let link = |address: &str| new_tab(&address.parse().unwrap()).map(String::from);
        assert_eq!(link("https://coundition.invalid/?link=https%3A%2F%2Fwww.gog.com%2Fa%3Fb%3D1").as_deref(), Some("https://www.gog.com/a?b=1"));
        assert!(link("https://coundition.invalid/?link=file%3A%2F%2F%2Fetc%2Fpasswd").is_none());
        assert!(link("https://www.gog.com/?link=https%3A%2F%2Fexample.org").is_none());
    }
}
