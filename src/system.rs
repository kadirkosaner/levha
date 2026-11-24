//! Handing things to the operating system: opening folders, files and web
//! links with whatever program the person has set up for them.

use std::path::Path;
use std::process::Command;

/// Opens a folder in the file manager, creating it first if needed.
pub fn open_folder(path: &Path) {
    let _ = std::fs::create_dir_all(path);
    open_path(path);
}

/// Opens a file or folder with its default program.
pub fn open_path(path: &Path) {
    #[cfg(target_os = "windows")]
    let _ = Command::new("explorer").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(path).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let _ = Command::new("xdg-open").arg(path).spawn();
}

/// Shows a file selected in the file manager, where the system supports it.
pub fn reveal(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let mut select = std::ffi::OsString::from("/select,");
        select.push(path);
        let _ = Command::new("explorer").arg(select).spawn();
    }
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg("-R").arg(path).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    if let Some(parent) = path.parent() {
        open_path(parent);
    }
}

/// Whether a link from a card description may be opened: web and mail
/// addresses only, never local programs or files.
pub fn is_openable_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    (lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:"))
        && !url.chars().any(|c| c.is_control() || c == '"')
}

/// Opens a web or mail link in the default browser or mail program.
pub fn open_url(url: &str) {
    if !is_openable_url(url) {
        return;
    }
    let url = url.trim();
    // Passed as a single argument, never through a shell, so characters
    // such as & in the address can't run anything.
    #[cfg(target_os = "windows")]
    let _ = Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let _ = Command::new("xdg-open").arg(url).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_and_mail_links_open() {
        assert!(is_openable_url("https://example.com/a?b=1&c=2"));
        assert!(is_openable_url("mailto:someone@example.com"));
        assert!(!is_openable_url("file:///C:/Windows/system32/calc.exe"));
        assert!(!is_openable_url("javascript:alert(1)"));
        assert!(!is_openable_url("C:\\\\Windows\\\\notepad.exe"));
        assert!(!is_openable_url("https://example.com/\"x"));
    }
}
