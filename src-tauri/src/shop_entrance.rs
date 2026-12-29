use crate::epic;
use crate::paths::Paths;
use crate::stores::Store;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager, Url, Webview};

const EXCHANGE: &str = "https://www.epicgames.com/id/exchange";
const GOG_SIGN_IN: &str = "https://auth.gog.com/auth";
const GOG_RETURN: &str = "https://www.gog.com/on_login_success";
const GOG_WEBSITE: &str = "46755278331571209";
const TRIES: usize = 40;
const PAUSE: Duration = Duration::from_millis(250);

#[derive(Default)]
struct State {
    entered: Vec<Store>,
    target: Option<Url>,
}

#[derive(Default)]
pub struct Entrance(Mutex<State>);

impl Entrance {
    pub fn needed(&self, store: Store) -> bool {
        !self.0.lock().unwrap().entered.contains(&store)
    }

    pub fn first_page(&self, store: Store, target: &Url) -> Url {
        if !self.needed(store) {
            return target.clone();
        }
        let page = match store {
            Store::Epic => "about:blank".parse().ok(),
            Store::Gog => {
                self.0.lock().unwrap().entered.push(store);
                through_gog(target)
            }
        };
        page.unwrap_or_else(|| target.clone())
    }

    pub fn redirect(&self, store: Store, url: &Url) -> bool {
        let mut state = self.0.lock().unwrap();
        let waiting = store == Store::Epic && state.target.is_some();
        if waiting {
            state.target = Some(url.clone());
        }
        waiting
    }

    pub fn forget(&self, store: Store) {
        let mut state = self.0.lock().unwrap();
        state.entered.retain(|entered| *entered != store);
        if store == Store::Epic {
            state.target = None;
        }
    }

    fn target(&self) -> Option<Url> {
        self.0.lock().unwrap().target.clone()
    }

    fn finish(&self, signed_in: bool) -> Option<Url> {
        let mut state = self.0.lock().unwrap();
        if signed_in {
            state.entered.push(Store::Epic);
        }
        state.target.take()
    }
}

fn exchange(code: &str, target: &Url) -> Option<Url> {
    Url::parse_with_params(EXCHANGE, [("exchangeCode", code), ("redirectUrl", target.as_str())]).ok()
}

fn through_gog(target: &Url) -> Option<Url> {
    let back = Url::parse_with_params(GOG_RETURN, [("returnTo", target.path())]).ok()?;
    Url::parse_with_params(GOG_SIGN_IN, [("client_id", GOG_WEBSITE), ("response_type", "code"), ("redirect_uri", back.as_str())]).ok()
}

fn waits(url: &Url) -> bool {
    url.scheme() == "about" || url.path() == "/id/exchange"
}

pub fn enter(app: &AppHandle, label: String, target: Url) {
    if app.state::<Entrance>().redirect(Store::Epic, &target) {
        return;
    }
    app.state::<Entrance>().0.lock().unwrap().target = Some(target);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let find = || app.get_webview(&label);
        let entrance = app.state::<Entrance>();
        let sent = match epic::auth::web_code(&app.state::<Paths>()).await {
            Ok(code) => sign_in(find(), &code, entrance.target()),
            Err(_) => None,
        };
        let arrived = match &sent {
            Some(_) => arrive(find).await,
            None => false,
        };
        let wanted = entrance.finish(arrived);
        if let (Some(webview), Some(wanted)) = (find(), wanted) {
            if !arrived || sent.as_ref() != Some(&wanted) {
                let _ = webview.navigate(wanted);
            }
        }
    });
}

fn sign_in(webview: Option<Webview>, code: &str, target: Option<Url>) -> Option<Url> {
    let target = target?;
    webview?.navigate(exchange(code, &target)?).ok()?;
    Some(target)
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
        entrance.0.lock().unwrap().target = Some(url("https://store.epicgames.com/"));
        assert!(entrance.redirect(Store::Epic, &wishlist) && !entrance.redirect(Store::Gog, &wishlist));
        assert_eq!(entrance.finish(true), Some(wishlist));
        assert!(!entrance.needed(Store::Epic));
        entrance.forget(Store::Epic);
        assert!(entrance.needed(Store::Epic));
    }

    #[test]
    fn gog_asks_for_the_sign_in_once_and_again_after_disconnecting() {
        let entrance = Entrance::default();
        let wishlist = url("https://www.gog.com/account/wishlist");
        let page = entrance.first_page(Store::Gog, &wishlist);
        let (_, back) = page.query_pairs().find(|(key, _)| key == "redirect_uri").unwrap();
        assert_eq!(page.host_str(), Some("auth.gog.com"));
        assert_eq!(url(&back).query_pairs().next().unwrap().1, "/account/wishlist");
        assert_eq!(entrance.first_page(Store::Gog, &wishlist), wishlist);
        entrance.forget(Store::Gog);
        assert!(entrance.needed(Store::Gog));
    }
}
