use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use std::io::{stdin, Read, Write};
use std::process::{Command, ExitCode};

const CONFIG: &str = include_str!("../../tauri.conf.json");
const LARGEST: u64 = 1 << 30;

fn main() -> ExitCode {
    match run() {
        Ok(done) if done => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<bool, String> {
    let signature = std::env::args().nth(1).ok_or("The signature is missing.")?;
    let mut package = Vec::new();
    stdin().take(LARGEST).read_to_end(&mut package).map_err(|e| e.to_string())?;
    verify(&package, &signature)?;
    let (ending, program, options) = installer(&package).ok_or("This isn't an rpm or deb package.")?;
    let mut file = tempfile::Builder::new().prefix("coundition-").suffix(ending).tempfile().map_err(|e| e.to_string())?;
    file.write_all(&package).map_err(|e| e.to_string())?;
    let status = Command::new(program).args(options).arg(file.path()).status().map_err(|e| format!("{program}: {e}"))?;
    Ok(status.success())
}

fn installer(package: &[u8]) -> Option<(&'static str, &'static str, [&'static str; 2])> {
    if package.starts_with(&[0xed, 0xab, 0xee, 0xdb]) {
        return Some((".rpm", "rpm", ["-U", "--nosignature"]));
    }
    package.starts_with(b"!<arch>\n").then_some((".deb", "dpkg", ["--refuse-downgrade", "-i"]))
}

fn verify(package: &[u8], signature: &str) -> Result<(), String> {
    let config: serde_json::Value = serde_json::from_str(CONFIG).map_err(|e| e.to_string())?;
    let key = text(config["plugins"]["updater"]["pubkey"].as_str().unwrap_or_default())?;
    let key = PublicKey::decode(&key).map_err(|e| e.to_string())?;
    let signature = Signature::decode(&text(signature)?).map_err(|e| e.to_string())?;
    key.verify(package, &signature, false).map_err(|_| "The package isn't signed by Coundition.".into())
}

fn text(encoded: &str) -> Result<String, String> {
    let bytes = STANDARD.decode(encoded.trim()).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASED: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUNHh0VFo4WHgxYTh1cFFhZ29wT3Iwc2VwY3BNTHFyUW10LzhMa0JBN2t1SUN1NUNCQ2ZBRHVLRVBUbW54bUd4TDdMS29QSWpPTVJaelhCMkF5YWlsN3IwMDVMNGFxZHc4PQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4NDA2NjEzCWZpbGU6Q291bmRpdGlvbi0yNi4xMjI4LjEtMS54ODZfNjQucnBtCXZlcnNpb246MjYuMTIyOC4xCmVJa1lhdy9pdU4yVW4zS2hVdmQzWENkZXBlVkpERU5icmlVcFF5OVJBNjdHUGozb1hJTnBNeTd0VjBJcGFLQjVQRUlRRG9jdHYzRm4zNzRwYzYzbEF3PT0K";

    #[test]
    fn refuses_a_package_that_was_changed() {
        assert_eq!(verify(b"something else", RELEASED), Err("The package isn't signed by Coundition.".into()));
        assert!(verify(b"something else", "").is_err());
    }

    #[test]
    fn knows_the_package_by_its_content() {
        assert_eq!(installer(&[0xed, 0xab, 0xee, 0xdb, 3]).map(|found| found.1), Some("rpm"));
        assert_eq!(installer(b"!<arch>\ndebian-binary").map(|found| found.1), Some("dpkg"));
        assert!(installer(b"#!/bin/sh").is_none());
    }
}
