use super::cli;
use crate::library;
use crate::paths::Paths;
use crate::sign_in::Page;
use crate::stores::Store;
use tauri::Url;

const CODE_HOST: &str = "coundition.invalid";

pub const PAGE: Page = Page {
    title: "Sign in to Epic Games",
    address: "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fwww.epicgames.com%2Fid%2Fapi%2Fredirect%3FclientId%3D34a02cf8f4414e29b15921876da36f9a%26responseType%3Dcode",
    script: READ_CODE,
    code_in,
};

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

pub fn account(paths: &Paths) -> Option<String> {
    let data = std::fs::read(paths.epic().join("user.json")).ok()?;
    let user: serde_json::Value = serde_json::from_slice(&data).ok()?;
    user["displayName"].as_str().map(str::to_string)
}

pub async fn sign_in(paths: &Paths, code: &str) -> Result<String, String> {
    if code.is_empty() || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("That doesn't look like an Epic code. Copy only the authorizationCode value.".into());
    }
    cli::run(paths, &["auth", "--code", code]).await?;
    account(paths).ok_or_else(|| "Epic didn't accept the sign-in. Codes work once, so try again with a new one.".into())
}

pub async fn web_code(paths: &Paths) -> Result<String, String> {
    let answer: serde_json::Value = cli::json(paths, &["get-token", "--json"]).await?;
    answer["code"].as_str().map(str::to_string).ok_or_else(|| "Epic didn't send a sign-in code.".into())
}

pub async fn sign_out(paths: &Paths) -> Result<(), String> {
    cli::run(paths, &["auth", "--delete"]).await?;
    library::forget(paths, Store::Epic);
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
