//! Optional check against the latest GitHub release, and on Windows
//! installing it: the new Levha.exe is downloaded next to the running one,
//! checked against the release's SHA-256, swapped in, and started.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

const RELEASES_URL: &str = "https://api.github.com/repos/kadirkosaner/levha/releases/latest";
const USER_AGENT: &str = "Levha";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Failed,
    /// Downloading and swapping in the new version.
    Installing(String),
    /// The new version is in place; Levha restarts into it.
    Installed,
    /// Installing failed; the download page still works.
    InstallFailed(String),
}

/// What the latest release offers.
#[derive(Clone, Debug, Default)]
struct Release {
    tag: String,
    exe: Option<String>,
    checksum: Option<String>,
}

/// Passed to the new version when it starts after an update, so it waits
/// for this one to close instead of handing over to it.
pub const AFTER_UPDATE: &str = "--after-update";

pub struct UpdateCheck {
    status: UpdateStatus,
    rx: Option<Receiver<Result<Release, ()>>>,
    release: Option<Release>,
    install_rx: Option<Receiver<Result<(), ()>>>,
}

impl Default for UpdateCheck {
    fn default() -> Self {
        Self {
            status: UpdateStatus::Idle,
            rx: None,
            release: None,
            install_rx: None,
        }
    }
}

impl UpdateCheck {
    pub fn status(&self) -> &UpdateStatus {
        &self.status
    }

    /// Starts a background request once. Further calls while busy are no-ops.
    pub fn start(&mut self) {
        if matches!(
            self.status,
            UpdateStatus::Checking
                | UpdateStatus::Available(_)
                | UpdateStatus::UpToDate
                | UpdateStatus::Installing(_)
                | UpdateStatus::Installed
        ) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status = UpdateStatus::Checking;
        thread::spawn(move || {
            let _ = tx.send(fetch_latest());
        });
    }

    /// Polls the worker and refreshes `status`. Call from the UI frame.
    pub fn poll(&mut self) {
        if let Some(rx) = &self.install_rx {
            match rx.try_recv() {
                Ok(result) => {
                    self.install_rx = None;
                    let tag = self
                        .release
                        .as_ref()
                        .map(|r| r.tag.clone())
                        .unwrap_or_default();
                    self.status = match result {
                        Ok(()) => UpdateStatus::Installed,
                        Err(()) => UpdateStatus::InstallFailed(tag),
                    };
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.install_rx = None;
                    self.status = UpdateStatus::Failed;
                }
            }
        }
        let Some(rx) = &self.rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(release)) => {
                self.rx = None;
                self.status = if is_newer(&release.tag, env!("CARGO_PKG_VERSION")) {
                    UpdateStatus::Available(release.tag.clone())
                } else {
                    UpdateStatus::UpToDate
                };
                self.release = Some(release);
            }
            Ok(Err(())) => {
                self.rx = None;
                self.status = UpdateStatus::Failed;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.rx = None;
                self.status = UpdateStatus::Failed;
            }
        }
    }

    pub fn reset(&mut self) {
        if matches!(
            self.status,
            UpdateStatus::Installing(_) | UpdateStatus::Installed
        ) {
            return;
        }
        self.status = UpdateStatus::Idle;
        self.rx = None;
    }

    /// Whether this build can install an update itself: Windows, with the
    /// release carrying both the exe and its checksum.
    pub fn can_install(&self) -> bool {
        cfg!(windows)
            && self
                .release
                .as_ref()
                .is_some_and(|r| r.exe.is_some() && r.checksum.is_some())
    }

    /// Downloads and swaps in the new version in the background.
    pub fn install(&mut self) {
        let Some(release) = self.release.clone().filter(|_| self.can_install()) else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.install_rx = Some(rx);
        self.status = UpdateStatus::Installing(release.tag.clone());
        thread::spawn(move || {
            let _ = tx.send(download_and_swap(&release));
        });
    }

    /// True once, when the new version is in place and Levha should restart.
    pub fn take_installed(&mut self) -> bool {
        if self.status == UpdateStatus::Installed {
            self.status = UpdateStatus::Idle;
            return true;
        }
        false
    }
}

/// Without a limit on silence, a dropped connection would leave Levha
/// "checking" or "installing" until it is closed.
fn request(url: &str) -> ureq::Request {
    ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(20))
        .timeout_read(std::time::Duration::from_secs(30))
        .build()
        .get(url)
}

fn get(url: &str) -> Result<ureq::Response, ()> {
    request(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|_| ())
}

/// Puts the release's Levha.exe in place of the running one. Windows lets
/// a running exe be renamed but not overwritten, so it moves aside as
/// Levha.exe.old (removed at the next start) and the new one takes its name.
fn download_and_swap(release: &Release) -> Result<(), ()> {
    let (Some(exe_url), Some(sum_url)) = (&release.exe, &release.checksum) else {
        return Err(());
    };
    let expected = get(sum_url)?.into_string().map_err(|_| ())?;
    let expected = expected.split_whitespace().next().ok_or(())?.to_lowercase();
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(
        &mut std::io::Read::take(get(exe_url)?.into_reader(), MAX_EXE_BYTES),
        &mut bytes,
    )
    .map_err(|_| ())?;
    if sha256_hex(&bytes) != expected {
        return Err(());
    }
    let current = std::env::current_exe().map_err(|_| ())?;
    swap_in(&current, &bytes)
}

fn swap_in(current: &std::path::Path, bytes: &[u8]) -> Result<(), ()> {
    let fresh = current.with_extension("exe.new");
    let old = current.with_extension("exe.old");
    std::fs::write(&fresh, bytes).map_err(|_| ())?;
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(current, &old).is_err() {
        let _ = std::fs::remove_file(&fresh);
        return Err(());
    }
    if std::fs::rename(&fresh, current).is_err() {
        // Put the running version back where it was.
        let _ = std::fs::rename(&old, current);
        let _ = std::fs::remove_file(&fresh);
        return Err(());
    }
    Ok(())
}

/// Leftover from the last update; it can go once the new version runs.
pub fn remove_old_exe() {
    if let Ok(current) = std::env::current_exe() {
        let _ = std::fs::remove_file(current.with_extension("exe.old"));
    }
}

/// Far above Levha's size; stops a wrong download from filling the disk.
const MAX_EXE_BYTES: u64 = 200 * 1024 * 1024;

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn fetch_latest() -> Result<Release, ()> {
    let response = request(RELEASES_URL)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|_| ())?;
    let body: serde_json::Value = response.into_json().map_err(|_| ())?;
    let tag = body
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or(())?
        .trim()
        .trim_start_matches('v')
        .to_owned();
    if tag.is_empty() {
        return Err(());
    }
    let asset = |name: &str| {
        body.get("assets")?
            .as_array()?
            .iter()
            .find(|asset| asset.get("name").and_then(|n| n.as_str()) == Some(name))?
            .get("browser_download_url")?
            .as_str()
            .filter(|url| url.starts_with("https://"))
            .map(str::to_owned)
    };
    Ok(Release {
        exe: asset("Levha.exe"),
        checksum: asset("Levha.exe.sha256"),
        tag,
    })
}

/// True when `remote` is a higher SemVer than `local` (major.minor.patch only).
fn is_newer(remote: &str, local: &str) -> bool {
    parse_semver(remote) > parse_semver(local)
}

fn parse_semver(text: &str) -> [u64; 3] {
    let text = text.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = [0_u64; 3];
    for (index, part) in text.split('.').take(3).enumerate() {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        parts[index] = digits.parse().unwrap_or(0);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_compare() {
        assert!(is_newer("1.7.0", "1.6.0"));
        assert!(is_newer("2.0.0", "1.9.9"));
        assert!(!is_newer("1.6.0", "1.6.0"));
        assert!(!is_newer("1.5.9", "1.6.0"));
        assert!(is_newer("v1.7.1", "1.7.0"));
    }

    #[test]
    fn checksum_matches_the_release_format() {
        // `Get-FileHash` in release.yml writes the lower-case hex digest.
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn the_new_exe_takes_the_old_ones_place() {
        let dir = std::env::temp_dir().join(format!("levha-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("Levha.exe");
        std::fs::write(&exe, "old").unwrap();
        swap_in(&exe, b"new").unwrap();
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new");
        assert_eq!(
            std::fs::read_to_string(dir.join("Levha.exe.old")).unwrap(),
            "old"
        );
        assert!(!dir.join("Levha.exe.new").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
