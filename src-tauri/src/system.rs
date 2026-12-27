use std::ffi::{OsStr, OsString};
use std::fs::read_to_string;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn details() -> String {
    let release = read_to_string("/etc/os-release").unwrap_or_default();
    let kernel = read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    let variable = |name| std::env::var(name).unwrap_or_default();
    describe(&release, &variable("XDG_CURRENT_DESKTOP"), &variable("XDG_SESSION_TYPE"), kernel.trim())
}

pub fn program() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE").map(PathBuf::from).or_else(|| std::env::current_exe().ok())
}

pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    let Some(image) = std::env::var_os("APPDIR") else {
        return command;
    };
    for (name, value) in std::env::vars_os() {
        match without(&value, Path::new(&image)) {
            Some(rest) if rest.is_empty() => command.env_remove(name),
            Some(rest) => command.env(name, rest),
            None => continue,
        };
    }
    for name in ["APPIMAGE", "ARGV0", "OWD"] {
        command.env_remove(name);
    }
    command
}

fn without(value: &OsStr, image: &Path) -> Option<OsString> {
    let parts: Vec<_> = std::env::split_paths(value).collect();
    let rest: Vec<_> = parts.iter().filter(|part| !part.starts_with(image)).filter(|part| !part.as_os_str().is_empty()).collect();
    if !parts.iter().any(|part| part.starts_with(image)) {
        return None;
    }
    std::env::join_paths(rest).ok()
}

fn describe(release: &str, desktop: &str, session: &str, kernel: &str) -> String {
    let name = release.lines().find_map(|line| line.strip_prefix("PRETTY_NAME=")).unwrap_or("Linux").trim_matches('"');
    let session = match session {
        "wayland" => "Wayland",
        "x11" => "X11",
        other => other,
    };
    let kernel = if kernel.is_empty() { String::new() } else { format!("kernel {kernel}") };
    [name, desktop, session, &kernel].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_system_and_leaves_out_what_is_unknown() {
        let release = "NAME=\"Fedora Linux\"\nPRETTY_NAME=\"Fedora Linux 45\"\n";
        assert_eq!(describe(release, "GNOME", "wayland", "7.3.10"), "Fedora Linux 45, GNOME, Wayland, kernel 7.3.10");
        assert_eq!(describe("", "", "", ""), "Linux");
    }

    #[test]
    fn leaves_the_appimage_out_of_other_programs() {
        let clean = |value: &str| without(OsStr::new(value), Path::new("/tmp/.mount_a"));
        assert_eq!(clean("/tmp/.mount_a/usr/"), Some("".into()));
        assert_eq!(clean("/tmp/.mount_a/usr/bin/:/tmp/.mount_a/bin:/usr/bin:"), Some("/usr/bin".into()));
        assert_eq!(clean("/usr/bin:/bin"), None);
        assert_eq!(clean("https://example.com"), None);
    }
}
