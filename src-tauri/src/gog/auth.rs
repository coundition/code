use super::cli;
use crate::library;
use crate::paths::{write_file, Paths};
use crate::sign_in::Page;
use crate::stores::Store;
use serde::Deserialize;
use serde_json::{json, Value};
use std::os::unix::fs::DirBuilderExt;
use tauri::webview::Cookie;
use tauri::Url;

pub const PAGE: Page = Page {
    title: "Sign in to GOG",
    address: "https://auth.gog.com/auth?client_id=46899977096215655&redirect_uri=https%3A%2F%2Fembed.gog.com%2Fon_login_success%3Forigin%3Dclient&response_type=code&layout=galaxy",
    script: "",
    code_in,
};

const ACCOUNT_CHECK: &str = "https://www.gog.com/userData.json";
const SESSION: &str = "gog-al";

#[derive(Deserialize)]
pub struct Credentials {
    pub access_token: String,
    user_id: String,
}

#[derive(Deserialize)]
struct User {
    username: String,
}

pub fn account(paths: &Paths) -> Option<String> {
    let data = std::fs::read(paths.gog().join("account.json")).ok()?;
    let account: Value = serde_json::from_slice(&data).ok()?;
    account["name"].as_str().map(str::to_string)
}

pub async fn credentials(paths: &Paths) -> Result<Credentials, String> {
    let found: Option<Credentials> = cli::json(paths, &["auth"]).await?;
    found.ok_or_else(|| "Your GOG sign-in has expired. Connect your account again.".into())
}

pub async fn web_cookies(paths: &Paths) -> Result<Vec<Cookie<'static>>, String> {
    let token = credentials(paths).await?.access_token;
    let answer = client()?.get(ACCOUNT_CHECK).bearer_auth(token).send().await.map_err(|_| cli::UNREACHABLE)?;
    let lines = answer.headers().get_all("set-cookie").iter().filter_map(|line| line.to_str().ok());
    let cookies: Vec<_> = lines.filter_map(cookie).collect();
    if cookies.iter().any(|cookie| cookie.name() == SESSION) {
        Ok(cookies)
    } else {
        Err("GOG didn't sign in to its website.".into())
    }
}

fn cookie(line: &str) -> Option<Cookie<'static>> {
    let mut cookie = Cookie::parse(line.to_string()).ok()?;
    if cookie.max_age().is_some_and(|age| age.whole_seconds() <= 0) {
        return None;
    }
    let every_gog_site = format!("..{}", cookie.domain().filter(|domain| *domain == "gog.com")?);
    cookie.set_domain(every_gog_site);
    Some(cookie)
}

pub async fn sign_in(paths: &Paths, text: &str) -> Result<String, String> {
    let code = text.parse().ok().and_then(|url| code_in(&url)).unwrap_or_else(|| text.into());
    if code.is_empty() || !code.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')) {
        return Err("That doesn't look like the GOG address. Copy the whole address of the page you see after signing in.".into());
    }
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(paths.gog())
        .map_err(|e| format!("Couldn't create {}: {e}", paths.gog().display()))?;
    let answer: Value = cli::json(paths, &["auth", &format!("--code={code}")]).await?;
    let user = Credentials::deserialize(&answer)
        .map_err(|_| "GOG didn't accept the sign-in. Codes work once, so try again with a new one.")?;
    let User { username } = client()?
        .get(format!("https://users.gog.com/users/{}", user.user_id))
        .bearer_auth(&user.access_token)
        .send()
        .await
        .and_then(|answer| answer.error_for_status())
        .map_err(|_| cli::UNREACHABLE)?
        .json()
        .await
        .map_err(|_| "GOG didn't say which account this is. Try again.")?;
    write_file(&paths.gog().join("account.json"), json!({ "name": username }).to_string().as_bytes())?;
    Ok(username)
}

pub fn sign_out(paths: &Paths) -> Result<(), String> {
    for name in ["auth.json", "account.json"] {
        match std::fs::remove_file(paths.gog().join(name)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(format!("Couldn't sign out: {error}")),
            _ => {}
        }
    }
    library::forget(paths, Store::Gog);
    Ok(())
}

pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())
}

fn code_in(url: &Url) -> Option<String> {
    if url.host_str() != Some("embed.gog.com") || url.path() != "/on_login_success" {
        return None;
    }
    url.query_pairs().find(|(key, _)| key == "code").map(|(_, code)| code.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_code_only_from_the_gog_success_page() {
        let code = |text: &str| code_in(&text.parse().unwrap());
        assert_eq!(code("https://embed.gog.com/on_login_success?origin=client&code=a-b_1").as_deref(), Some("a-b_1"));
        assert!(code("https://login.gog.com/auth?code=abc").is_none());
        assert!(code(PAGE.address).is_none());
    }

    #[test]
    fn website_cookies_reach_every_gog_site() {
        let found = cookie("gog-al=abc; Max-Age=23670000; path=/; domain=.gog.com; secure; httponly").unwrap();
        assert_eq!((found.name(), found.value(), found.domain()), ("gog-al", "abc", Some(".gog.com")));
        assert!(found.secure() == Some(true) && found.http_only() == Some(true));
        assert!(cookie("gog_pn=x; Max-Age=0; path=/; domain=.gog.com").is_none());
        assert!(cookie("gog-al=abc; path=/; domain=.example.org").is_none());
    }

    #[test]
    fn signing_out_keeps_install_records() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        for name in ["auth.json", "account.json", "installed.json"] {
            write_file(&paths.gog().join(name), br#"{"name":"Ada"}"#).unwrap();
        }
        assert_eq!(account(&paths).as_deref(), Some("Ada"));
        sign_out(&paths).unwrap();
        sign_out(&paths).unwrap();
        assert!(account(&paths).is_none() && !paths.gog().join("auth.json").exists());
        assert!(paths.gog().join("installed.json").exists());
    }
}
