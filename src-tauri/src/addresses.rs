pub const PROJECT: &str = "https://github.com/coundition/code";

pub fn site(path: &str) -> String {
    let site = if tauri::is_dev() { "http://localhost:2412" } else { "https://coundition.net" };
    format!("{site}/{path}")
}
