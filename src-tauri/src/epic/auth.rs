use super::{cli, library};
use crate::paths::Paths;
use serde::Serialize;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindowBuilder};

const WINDOW: &str = "epic-sign-in";
const CODE_HOST: &str = "coundition.invalid";
pub const SIGN_IN: &str = "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fwww.epicgames.com%2Fid%2Fapi%2Fredirect%3FclientId%3D34a02cf8f4414e29b15921876da36f9a%26responseType%3Dcode";

const READ_CODE: &str = r#"
if (window.top === window && location.origin === 'https://www.epicgames.com' && location.pathname === '/id/api/redirect') {
  const send = () => {
    try {
      const code = JSON.parse(document.body.innerText).authorizationCode
      if (code) location.replace('https://coundition.invalid/?code=' + encodeURIComponent(code))
    } catch {}
  }
  if (document.readyState === 'loading') addEventListener('DOMContentLoaded', send)
  else send()
}
"#;

#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum SignIn {
    Checking,
    Connected { name: String },
    Failed { error: String },
}

pub fn account(paths: &Paths) -> Option<String> {
    let data = std::fs::read(paths.epic().join("user.json")).ok()?;
    let user: serde_json::Value = serde_json::from_slice(&data).ok()?;
    user["displayName"].as_str().map(str::to_string)
}

pub fn open_window(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(WINDOW) {
        return window.set_focus().map_err(|e| e.to_string());
    }
    let url: Url = SIGN_IN.parse().map_err(|_| "The Epic sign-in address is broken.".to_string())?;
    let handle = app.clone();
    WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::External(url))
        .title("Sign in to Epic Games")
        .inner_size(560.0, 780.0)
        .center()
        .incognito(true)
        .initialization_script(READ_CODE)
        .on_new_window(|_, _| NewWindowResponse::Allow)
        .on_navigation(move |url| {
            let Some(code) = code_in(url) else {
                return url.host_str() != Some(CODE_HOST);
            };
            let app = handle.clone();
            tauri::async_runtime::spawn(async move {
                if let Some(window) = app.get_webview_window(WINDOW) {
                    let _ = window.close();
                }
                finish(&app, &code).await;
            });
            false
        })
        .build()
        .map(|_| ())
        .map_err(|e| format!("Couldn't open the sign-in window: {e}"))
}

pub async fn finish(app: &AppHandle, code: &str) {
    let paths = app.state::<Paths>();
    let _ = app.emit("epic://sign-in", SignIn::Checking);
    let result = match sign_in(&paths, code).await {
        Ok(name) => SignIn::Connected { name },
        Err(error) => SignIn::Failed { error },
    };
    let _ = app.emit("epic://sign-in", result);
}

async fn sign_in(paths: &Paths, code: &str) -> Result<String, String> {
    if code.is_empty() || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("That doesn't look like an Epic code. Copy only the authorizationCode value.".into());
    }
    cli::run(paths, &["auth", "--code", code]).await?;
    account(paths).ok_or_else(|| "Epic didn't accept the sign-in. Codes work once, so try again with a new one.".into())
}

pub async fn sign_out(paths: &Paths) -> Result<(), String> {
    cli::run(paths, &["auth", "--delete"]).await?;
    library::forget(paths);
    Ok(())
}

fn code_in(url: &Url) -> Option<String> {
    if url.host_str() != Some(CODE_HOST) {
        return None;
    }
    url.query_pairs().find(|(key, _)| key == "code").map(|(_, code)| code.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_code_only_from_our_address() {
        assert_eq!(code_in(&"https://coundition.invalid/?code=abc1".parse().unwrap()).as_deref(), Some("abc1"));
        assert!(code_in(&"https://www.epicgames.com/?code=abc1".parse().unwrap()).is_none());
    }
}
