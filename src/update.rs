//! Optional check against the latest GitHub release.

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
}

pub struct UpdateCheck {
    status: UpdateStatus,
    rx: Option<Receiver<Result<String, ()>>>,
}

impl Default for UpdateCheck {
    fn default() -> Self {
        Self {
            status: UpdateStatus::Idle,
            rx: None,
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
            UpdateStatus::Checking | UpdateStatus::Available(_) | UpdateStatus::UpToDate
        ) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status = UpdateStatus::Checking;
        thread::spawn(move || {
            let _ = tx.send(fetch_latest_tag());
        });
    }

    /// Polls the worker and refreshes `status`. Call from the UI frame.
    pub fn poll(&mut self) {
        let Some(rx) = &self.rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(tag)) => {
                self.rx = None;
                self.status = if is_newer(&tag, env!("CARGO_PKG_VERSION")) {
                    UpdateStatus::Available(tag)
                } else {
                    UpdateStatus::UpToDate
                };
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
        self.status = UpdateStatus::Idle;
        self.rx = None;
    }
}

fn fetch_latest_tag() -> Result<String, ()> {
    let response = ureq::get(RELEASES_URL)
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
    Ok(tag)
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
}
