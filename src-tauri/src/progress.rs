use serde::Serialize;

#[derive(Clone, Default, Debug, PartialEq, Serialize)]
pub struct Progress {
    pub percent: f64,
    pub eta_seconds: u64,
    pub bytes_per_second: f64,
    pub disk_per_second: f64,
    pub parts_done: u64,
    pub parts: u64,
    pub total: f64,
    pub server: Option<String>,
}

const MIB: f64 = 1024.0 * 1024.0;

impl Progress {
    pub fn read(&mut self, line: &str) -> bool {
        if let Some((_, rest)) = line.split_once("= Progress: ") {
            let Some(percent) = rest.split(['%', ' ']).next().and_then(|n| n.parse().ok()) else {
                return false;
            };
            self.percent = percent;
            if let Some((done, all)) = rest.split_once('(').and_then(|(_, t)| t.split_once(')')).and_then(|(t, _)| t.split_once('/')) {
                self.parts_done = done.parse().unwrap_or(0);
                self.parts = all.parse().unwrap_or(0);
            }
            if let Some(total) = rest.split([' ', ',']).nth(1).and_then(|t| t.split_once('/')).filter(|(done, _)| !done.starts_with('(')) {
                self.total = total.1.parse().unwrap_or(0.0);
            }
            self.eta_seconds = rest.split_once("ETA: ").and_then(|(_, t)| seconds(t.trim())).unwrap_or(0);
        }
        if let Some(speed) = line.split_once("+ Download\t- ").and_then(|(_, rest)| mebibytes(rest)) {
            self.bytes_per_second = speed;
        }
        if let Some((new, changed)) = line.split_once(" New: ").and_then(|(_, rest)| rest.split_once(" Changed: ")) {
            self.parts = new.parse::<u64>().unwrap_or(0) + changed.trim().parse::<u64>().unwrap_or(0);
        }
        if let Some(size) = line.split_once("Download size: ").and_then(|(_, rest)| mebibytes(rest)) {
            self.total = size;
        }
        if let Some((_, rest)) = line.split_once("Selected CDN: ") {
            self.server = rest.split_whitespace().next().map(String::from);
        }
        if let Some(speed) = line.split_once("+ Disk\t- ").and_then(|(_, rest)| mebibytes(rest)) {
            self.disk_per_second = speed;
            return true;
        }
        false
    }
}

pub fn checked(line: &str) -> Option<f64> {
    line.split_once("[Check] INFO: Checked: ")?.1.trim().strip_suffix('%')?.parse().ok()
}

fn mebibytes(text: &str) -> Option<f64> {
    text.split_once(" MiB").and_then(|(n, _)| n.parse::<f64>().ok()).map(|n| n * MIB)
}

fn seconds(time: &str) -> Option<u64> {
    time.split(':').try_fold(0, |total, part| Some(total * 60 + part.parse::<u64>().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_how_much_is_checked() {
        assert_eq!(checked("[Check] INFO: Checked: 42%\n"), Some(42.0));
        assert_eq!(checked("[DLManager] INFO: = Progress: 42.50% (425/1000)"), None);
    }

    #[test]
    fn reads_download_lines() {
        let mut progress = Progress::default();
        assert!(!progress.read("[Core] INFO: Selected CDN: cdn.example.com (https)"));
        assert!(!progress.read("[cli] INFO: Download size: 200.00 MiB (Compression savings: 10.0%)"));
        assert!(!progress.read(
            "[DLManager] INFO: = Progress: 42.50% (425/1000), Running for 00:01:00, ETA: 01:02:03"
        ));
        assert!(!progress.read("[DLManager] INFO:  + Download\t- 12.50 MiB/s (raw) / 20.00 MiB/s (decompressed)"));
        assert!(!progress.read("[DLManager] INFO:  - Cache usage: 1.00 MiB, active tasks: 3"));
        assert!(progress.read("[DLManager] INFO:  + Disk\t- 30.00 MiB/s (write) / 0.00 MiB/s (read)"));
        assert_eq!(
            progress,
            Progress {
                percent: 42.5,
                eta_seconds: 3723,
                bytes_per_second: 12.5 * MIB,
                disk_per_second: 30.0 * MIB,
                parts_done: 425,
                parts: 1000,
                total: 200.0 * MIB,
                server: Some("cdn.example.com".into()),
            }
        );
    }

    #[test]
    fn reads_gog_lines() {
        let mut progress = Progress::default();
        assert!(!progress.read("[V2] INFO: Deleted: 0 New: 15544 Changed: 2"));
        assert!(!progress.read("[PROGRESS] INFO: = Progress: 18.71 26893223/143773539, Running for: 00:00:02, ETA: 00:00:08"));
        assert!(!progress.read("[PROGRESS] INFO: = Downloaded: 28.92 MiB, Written: 25.65 MiB"));
        assert!(!progress.read("[PROGRESS] INFO:  + Download\t- 21.00 MiB/s (raw) / 21.99 MiB/s (decompressed)"));
        assert!(progress.read("[PROGRESS] INFO:  + Disk\t- 22.00 MiB/s (write) / 0.00 MiB/s (read)"));
        assert_eq!((progress.percent, progress.total, progress.eta_seconds, progress.parts), (18.71, 143773539.0, 8, 15546));
        assert_eq!((progress.bytes_per_second, progress.disk_per_second), (21.0 * MIB, 22.0 * MIB));
    }
}
