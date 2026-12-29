use crate::paths::Paths;
use crate::stores::Store;
use crate::{epic, gog};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager, Url, Webview};

const EXCHANGE: &str = "https://www.epicgames.com/id/exchange";
const TRIES: usize = 40;
const PAUSE: Duration = Duration::from_millis(250);

#[derive(Default)]
struct State {
    entered: Vec<Store>,
    targets: HashMap<Store, Url>,
}

#[derive(Default)]
pub struct Entrance(Mutex<State>);

impl Entrance {
    pub fn needed(&self, store: Store) -> bool {
        !self.0.lock().unwrap().entered.contains(&store)
    }

    pub fn redirect(&self, store: Store, url: &Url) -> bool {
        match self.0.lock().unwrap().targets.get_mut(&store) {
            Some(target) => {
                *target = url.clone();
                true
            }
            None => false,
        }
    }

    pub fn forget(&self, store: Store) {
        let mut state = self.0.lock().unwrap();
        state.entered.retain(|entered| *entered != store);
        state.targets.remove(&store);
    }

    fn aim(&self, store: Store, target: Url) {
        self.0.lock().unwrap().targets.insert(store, target);
    }

    fn target(&self, store: Store) -> Option<Url> {
        self.0.lock().unwrap().targets.get(&store).cloned()
    }

    fn finish(&self, store: Store, signed_in: bool) -> Option<Url> {
        let mut state = self.0.lock().unwrap();
        if signed_in {
            state.entered.push(store);
        }
        state.targets.remove(&store)
    }
}

fn exchange(code: &str, target: &Url) -> Option<Url> {
    Url::parse_with_params(EXCHANGE, [("exchangeCode", code), ("redirectUrl", target.as_str())]).ok()
}

fn waits(url: &Url) -> bool {
    url.scheme() == "about" || url.path() == "/id/exchange"
}

pub fn enter(app: &AppHandle, store: Store, label: String, target: Url) {
    if app.state::<Entrance>().redirect(store, &target) {
        return;
    }
    app.state::<Entrance>().aim(store, target);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let find = || app.get_webview(&label);
        let entrance = app.state::<Entrance>();
        let sent = sign_in(&app, store, find).await;
        let arrived = match &sent {
            Some(_) => arrive(find).await,
            None => false,
        };
        let wanted = entrance.finish(store, arrived);
        if let (Some(webview), Some(wanted)) = (find(), wanted) {
            if !arrived || sent.as_ref() != Some(&wanted) {
                let _ = webview.navigate(wanted);
            }
        }
    });
}

async fn sign_in(app: &AppHandle, store: Store, find: impl Fn() -> Option<Webview>) -> Option<Url> {
    let paths = app.state::<Paths>();
    let target = || app.state::<Entrance>().target(store);
    match store {
        Store::Epic => {
            let code = epic::auth::web_code(&paths).await.ok()?;
            let target = target()?;
            find()?.navigate(exchange(&code, &target)?).ok()?;
            Some(target)
        }
        Store::Gog => {
            let cookies = gog::auth::web_cookies(&paths).await.ok()?;
            let target = target()?;
            let webview = find()?;
            for cookie in cookies {
                webview.set_cookie(cookie).ok()?;
            }
            webview.navigate(target.clone()).ok()?;
            Some(target)
        }
    }
}

async fn arrive(find: impl Fn() -> Option<Webview>) -> bool {
    for _ in 0..TRIES {
        tokio::time::sleep(PAUSE).await;
        match find().map(|webview| webview.url()) {
            Some(Ok(url)) if waits(&url) => {}
            Some(Ok(_)) => return true,
            _ => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        text.parse().unwrap()
    }

    #[test]
    fn the_sign_in_address_leads_back_to_the_page() {
        let address = exchange("abc1", &url("https://store.epicgames.com/wishlist")).unwrap();
        assert_eq!(address.as_str(), "https://www.epicgames.com/id/exchange?exchangeCode=abc1&redirectUrl=https%3A%2F%2Fstore.epicgames.com%2Fwishlist");
        assert!(waits(&address) && waits(&url("about:blank")) && !waits(&url("https://store.epicgames.com/")));
    }

    #[test]
    fn a_click_during_the_sign_in_changes_where_it_leads() {
        let entrance = Entrance::default();
        let wishlist = url("https://store.epicgames.com/wishlist");
        assert!(!entrance.redirect(Store::Epic, &wishlist));
        entrance.aim(Store::Epic, url("https://store.epicgames.com/"));
        assert!(entrance.redirect(Store::Epic, &wishlist) && !entrance.redirect(Store::Gog, &wishlist));
        assert_eq!(entrance.finish(Store::Epic, true), Some(wishlist));
        assert!(!entrance.needed(Store::Epic) && entrance.needed(Store::Gog));
        entrance.forget(Store::Epic);
        assert!(entrance.needed(Store::Epic));
    }

    #[test]
    fn a_failed_sign_in_is_tried_again() {
        let entrance = Entrance::default();
        entrance.aim(Store::Gog, url("https://www.gog.com/"));
        assert_eq!(entrance.finish(Store::Gog, false), Some(url("https://www.gog.com/")));
        assert!(entrance.needed(Store::Gog));
    }
}
