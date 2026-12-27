use std::fs::read_to_string;

pub fn details() -> String {
    let release = read_to_string("/etc/os-release").unwrap_or_default();
    let kernel = read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    let variable = |name| std::env::var(name).unwrap_or_default();
    describe(&release, &variable("XDG_CURRENT_DESKTOP"), &variable("XDG_SESSION_TYPE"), kernel.trim())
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
    use super::describe;

    #[test]
    fn names_the_system_and_leaves_out_what_is_unknown() {
        let release = "NAME=\"Fedora Linux\"\nPRETTY_NAME=\"Fedora Linux 45\"\n";
        assert_eq!(describe(release, "GNOME", "wayland", "7.3.10"), "Fedora Linux 45, GNOME, Wayland, kernel 7.3.10");
        assert_eq!(describe("", "", "", ""), "Linux");
    }
}
