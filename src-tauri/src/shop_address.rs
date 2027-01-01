use crate::stores::Store;
use serde::{Deserialize, Serialize};
use tauri::Url;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    Store,
    Wishlist,
    Free,
    Dreamlist,
    Account,
}

pub fn address(store: Store, section: Section) -> Option<&'static str> {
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

pub fn belongs(store: Store, url: &Url) -> bool {
    let home = match store {
        Store::Epic => "epicgames.com",
        Store::Gog => "gog.com",
    };
    url.scheme() == "https" && url.host_str().is_some_and(|host| host == home || host.ends_with(&format!(".{home}")))
}

fn is_language(part: &str) -> bool {
    let letters = |text: &str| text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_alphabetic());
    part.split_once('-').map_or(letters(part), |(language, country)| letters(language) && letters(country))
}

pub fn section(store: Store, url: &Url) -> Option<Section> {
    if !belongs(store, url) {
        return None;
    }
    let mut parts = url.path_segments()?.filter(|part| !part.is_empty()).peekable();
    parts.next_if(|part| is_language(part));
    let path = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
    match (store, url.host_str()?, path) {
        (Store::Epic, "store.epicgames.com", ("wishlist", _)) => Some(Section::Wishlist),
        (Store::Epic, "store.epicgames.com", ("free-games", _)) => Some(Section::Free),
        (Store::Epic, "store.epicgames.com", ("u", _)) => Some(Section::Account),
        (Store::Epic, "store.epicgames.com", _) => Some(Section::Store),
        (Store::Epic, "www.epicgames.com", ("account", _)) => Some(Section::Account),
        (Store::Epic, "accounts.epicgames.com", (first, _)) if first != "auth" => Some(Section::Account),
        (Store::Gog, "www.gog.com", ("wishlist", _) | ("account", "wishlist")) => Some(Section::Wishlist),
        (Store::Gog, "www.gog.com", ("dreamlist", _)) => Some(Section::Dreamlist),
        (Store::Gog, "www.gog.com", ("account" | "u", _)) => Some(Section::Account),
        (Store::Gog, "www.gog.com", _) => Some(Section::Store),
        _ => None,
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
                    let url = address.parse().unwrap();
                    assert!(belongs(store, &url), "{address}");
                    assert_eq!(super::section(store, &url), Some(section), "{address}");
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
    fn pages_light_the_tab_they_belong_to() {
        for (store, address, expected) in [
            (Store::Epic, "https://store.epicgames.com/tr/", Some(Section::Store)),
            (Store::Epic, "https://store.epicgames.com/en-US/p/rematch", Some(Section::Store)),
            (Store::Epic, "https://store.epicgames.com/en-US/wishlist?sort=name", Some(Section::Wishlist)),
            (Store::Epic, "https://store.epicgames.com/pt-BR/free-games", Some(Section::Free)),
            (Store::Epic, "https://store.epicgames.com/tr/u/abc", Some(Section::Account)),
            (Store::Epic, "https://www.epicgames.com/account/personal?lang=tr", Some(Section::Account)),
            (Store::Epic, "https://accounts.epicgames.com/", Some(Section::Account)),
            (Store::Epic, "https://accounts.epicgames.com/auth/login", None),
            (Store::Epic, "https://www.epicgames.com/id/exchange?exchangeCode=a", None),
            (Store::Epic, "https://coundition.invalid/?link=a", None),
            (Store::Gog, "https://www.gog.com/en##openlogin", Some(Section::Store)),
            (Store::Gog, "https://www.gog.com/en/game/samorost_1", Some(Section::Store)),
            (Store::Gog, "https://www.gog.com/en/account/wishlist", Some(Section::Wishlist)),
            (Store::Gog, "https://www.gog.com/en/account/settings/orders", Some(Section::Account)),
            (Store::Gog, "https://www.gog.com/u/@me/reviews", Some(Section::Account)),
            (Store::Gog, "https://support.gog.com/hc/en-us", None),
        ] {
            assert_eq!(section(store, &address.parse().unwrap()), expected, "{address}");
        }
    }
}
