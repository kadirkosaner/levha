//! Desktop integration on Windows: a tray icon that keeps Levha running
//! when the window is closed, and system notifications for reminders.
//!
//! Notifications come from a background thread, because the interface
//! doesn't redraw while its window is hidden in the tray. The interface
//! hands the thread a list of upcoming reminders whenever the board changes.
//!
//! On other systems these are no-ops; reminders still show inside the window.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use chrono::NaiveDate;

/// A reminder the notification thread may announce.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub card_id: u64,
    pub due: NaiveDate,
    /// Unix time the reminder goes off.
    pub fire_at: i64,
    pub snoozed_until: Option<i64>,
    pub title: String,
    pub body: String,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Pending {
    /// Announced once per card, due date and snooze.
    fn key(&self) -> (u64, NaiveDate, Option<i64>) {
        (self.card_id, self.due, self.snoozed_until)
    }

    fn is_due(&self, now: i64) -> bool {
        now >= self.fire_at && self.snoozed_until.is_none_or(|until| now >= until)
    }
}

/// The reminders that should be announced now and haven't been yet.
#[cfg_attr(not(windows), allow(dead_code))]
fn take_due(
    pending: &[Pending],
    now: i64,
    sent: &mut HashSet<(u64, NaiveDate, Option<i64>)>,
) -> Vec<Pending> {
    pending
        .iter()
        .filter(|item| item.is_due(now) && sent.insert(item.key()))
        .cloned()
        .collect()
}

/// Whether Levha is already running for this user. If it is, its window is
/// brought forward, and this start should end: two copies would each keep
/// their own board and save over each other. Windows only; elsewhere always
/// false.
/// With `wait`, gives a closing copy a few seconds to go first.
pub fn already_running(data_dir: &std::path::Path, wait: bool) -> bool {
    #[cfg(windows)]
    return windows::already_running(data_dir, wait);
    #[cfg(not(windows))]
    {
        let _ = (data_dir, wait);
        false
    }
}

pub struct Desktop {
    pending: Arc<Mutex<Vec<Pending>>>,
    notifications: Arc<AtomicBool>,
    /// Set from the tray menu; the interface then closes for real.
    pub quit: Arc<AtomicBool>,
    /// Set by Ctrl+Alt+Space or the tray menu: show the quick-add window.
    quick_add: Arc<AtomicBool>,
    /// The window is hidden in the tray.
    hidden: Arc<AtomicBool>,
    #[cfg(windows)]
    windows: windows::State,
}

impl Desktop {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        data_dir: &std::path::Path,
        notifications: bool,
    ) -> Self {
        let pending = Arc::new(Mutex::new(Vec::new()));
        let notifications = Arc::new(AtomicBool::new(notifications));
        let quit = Arc::new(AtomicBool::new(false));
        let quick_add = Arc::new(AtomicBool::new(false));
        let hidden = Arc::new(AtomicBool::new(false));
        #[cfg(windows)]
        let windows = windows::State::new(
            cc,
            data_dir,
            pending.clone(),
            notifications.clone(),
            quick_add.clone(),
        );
        #[cfg(not(windows))]
        let _ = (cc, data_dir);
        Self {
            pending,
            notifications,
            quit,
            quick_add,
            hidden,
            #[cfg(windows)]
            windows,
        }
    }

    /// Replaces the list of upcoming reminders the notification thread watches.
    pub fn set_pending(&self, list: Vec<Pending>) {
        if let Ok(mut pending) = self.pending.lock()
            && *pending != list
        {
            *pending = list;
        }
    }

    pub fn set_notifications(&self, on: bool) {
        self.notifications.store(on, Ordering::Relaxed);
    }

    /// Shows or removes the tray icon, with its menu in the current language.
    pub fn set_tray(&mut self, ctx: &egui::Context, on: bool) {
        #[cfg(windows)]
        self.windows.set_tray(
            ctx,
            on,
            self.quit.clone(),
            self.quick_add.clone(),
            self.hidden.clone(),
        );
        #[cfg(not(windows))]
        let _ = (ctx, on);
    }

    /// Whether closing the window can hide it in the tray instead.
    pub fn has_tray(&self) -> bool {
        #[cfg(windows)]
        return self.windows.has_tray();
        #[cfg(not(windows))]
        false
    }

    pub fn hide_window(&self) {
        #[cfg(windows)]
        {
            self.windows.hide();
            self.hidden.store(true, Ordering::Relaxed);
        }
    }

    /// Brings the main window back, from the tray too.
    pub fn show_window(&self, ctx: &egui::Context) {
        #[cfg(windows)]
        self.windows.show();
        self.hidden.store(false, Ordering::Relaxed);
        ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
    }

    /// Once per press of the quick-add shortcut: `Some(was_hidden)`, so the
    /// window can go back to the tray after the card is added.
    pub fn take_quick_add(&self) -> Option<bool> {
        self.quick_add
            .swap(false, Ordering::Relaxed)
            .then(|| self.hidden.swap(false, Ordering::Relaxed))
    }
}

#[cfg(windows)]
mod windows {
    use std::collections::HashSet;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
    };

    use super::{Pending, take_due};
    use crate::i18n::t;

    /// The id Windows shows notifications under, registered for this user.
    const APP_ID: &str = "Levha.Levha";

    /// Where the running copy notes its window, for a second start to find.
    fn window_file(data_dir: &Path) -> std::path::PathBuf {
        data_dir.join("levha.window")
    }

    pub fn already_running(data_dir: &Path, wait: bool) -> bool {
        use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        use windows_sys::Win32::UI::WindowsAndMessaging::IsWindow;
        let name: Vec<u16> = "Local\\Levha.SingleInstance"
            .encode_utf16()
            .chain(Some(0))
            .collect();
        // SAFETY: the name is NUL-terminated. The handle is kept open for the
        // life of the process on purpose: Windows frees it when Levha exits,
        // even after a crash.
        let mut tries = if wait { 40 } else { 1 };
        let exists = loop {
            // SAFETY: as above; a handle to a mutex someone else owns is
            // closed before trying again.
            let exists = unsafe {
                let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
                let exists = !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS;
                if exists && tries > 1 {
                    CloseHandle(handle);
                }
                exists
            };
            tries -= 1;
            if !exists || tries == 0 {
                break exists;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        };
        if !exists {
            return false;
        }
        if let Some(hwnd) = std::fs::read_to_string(window_file(data_dir))
            .ok()
            .and_then(|text| text.trim().parse::<isize>().ok())
            // SAFETY: IsWindow only checks the handle.
            .filter(|hwnd| unsafe { IsWindow(*hwnd as _) } != 0)
        {
            show_window(hwnd);
        }
        true
    }

    pub struct State {
        hwnd: Option<isize>,
        tray: Option<TrayIcon>,
    }

    impl State {
        pub fn new(
            cc: &eframe::CreationContext<'_>,
            data_dir: &Path,
            pending: Arc<Mutex<Vec<Pending>>>,
            enabled: Arc<AtomicBool>,
            quick_add: Arc<AtomicBool>,
        ) -> Self {
            let hwnd = cc
                .window_handle()
                .ok()
                .and_then(|handle| match handle.as_raw() {
                    RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
                    _ => None,
                });
            let app_id = if register_app_id(data_dir) {
                APP_ID
            } else {
                tauri_winrt_notification::Toast::POWERSHELL_APP_ID
            };
            std::thread::Builder::new()
                .name("levha-reminders".into())
                .spawn(move || notify_loop(app_id, pending, enabled))
                .ok();
            if let Some(hwnd) = hwnd {
                let ctx = cc.egui_ctx.clone();
                std::thread::Builder::new()
                    .name("levha-hotkey".into())
                    .spawn(move || hotkey_loop(hwnd, quick_add, ctx))
                    .ok();
            }
            Self { hwnd, tray: None }
        }

        pub fn has_tray(&self) -> bool {
            self.tray.is_some() && self.hwnd.is_some()
        }

        pub fn set_tray(
            &mut self,
            ctx: &egui::Context,
            on: bool,
            quit: Arc<AtomicBool>,
            quick_add: Arc<AtomicBool>,
            hidden: Arc<AtomicBool>,
        ) {
            // Rebuilt on every call so the menu follows the language.
            self.tray = None;
            if !on {
                return;
            }
            let Some(hwnd) = self.hwnd else {
                return;
            };
            let show = MenuItem::new(t().tray_show, true, None);
            let add = MenuItem::new(t().quick_add, true, None);
            let exit = MenuItem::new(t().tray_quit, true, None);
            let menu = Menu::new();
            if menu
                .append_items(&[&show, &add, &PredefinedMenuItem::separator(), &exit])
                .is_err()
            {
                return;
            }
            let Some(icon) = tray_image() else {
                return;
            };
            self.tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("Levha")
                .with_icon(icon)
                .build()
                .ok();

            let (show_id, add_id, exit_id) =
                (show.id().clone(), add.id().clone(), exit.id().clone());
            let menu_ctx = ctx.clone();
            let menu_hidden = hidden.clone();
            // Replaces the handler of the menu built before, whose items had
            // other ids.
            let _ = MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
                if event.id == exit_id {
                    quit.store(true, Ordering::Relaxed);
                }
                if event.id == add_id {
                    // Stays marked hidden, so it goes back after adding.
                    quick_add.store(true, Ordering::Relaxed);
                } else {
                    menu_hidden.store(false, Ordering::Relaxed);
                }
                if event.id == show_id || event.id == add_id || event.id == exit_id {
                    show_window(hwnd);
                    menu_ctx.request_repaint();
                }
            })));
            let click_ctx = ctx.clone();
            TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
                let open = matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } | TrayIconEvent::DoubleClick { .. }
                );
                if open {
                    hidden.store(false, Ordering::Relaxed);
                    show_window(hwnd);
                    click_ctx.request_repaint();
                }
            }));
        }

        pub fn show(&self) {
            if let Some(hwnd) = self.hwnd {
                show_window(hwnd);
            }
        }

        pub fn hide(&self) {
            if let Some(hwnd) = self.hwnd {
                // SAFETY: the handle is this program's own main window.
                unsafe {
                    ShowWindow(hwnd as _, SW_HIDE);
                }
            }
        }
    }

    /// Ctrl+Alt+Space from anywhere in Windows opens quick add. If another
    /// program already owns the shortcut, it simply isn't there.
    fn hotkey_loop(hwnd: isize, quick_add: Arc<AtomicBool>, ctx: egui::Context) {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, VK_SPACE,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
        // SAFETY: a thread-wide hotkey (no window), and this thread's own
        // message queue, read until Levha exits.
        unsafe {
            let modifiers = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
            if RegisterHotKey(std::ptr::null_mut(), 1, modifiers, u32::from(VK_SPACE)) == 0 {
                return;
            }
            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
                if message.message == WM_HOTKEY {
                    quick_add.store(true, Ordering::Relaxed);
                    show_window(hwnd);
                    ctx.request_repaint();
                }
            }
        }
    }

    fn show_window(hwnd: isize) {
        // SAFETY: the handle is this program's own main window.
        unsafe {
            if IsIconic(hwnd as _) != 0 {
                ShowWindow(hwnd as _, SW_RESTORE);
            } else {
                ShowWindow(hwnd as _, SW_SHOW);
            }
            SetForegroundWindow(hwnd as _);
        }
    }

    fn tray_image() -> Option<tray_icon::Icon> {
        let image = image::load_from_memory(include_bytes!("../assets/levha.png"))
            .ok()?
            .resize(32, 32, image::imageops::FilterType::Lanczos3)
            .into_rgba8();
        let (width, height) = image.dimensions();
        tray_icon::Icon::from_rgba(image.into_raw(), width, height).ok()
    }

    /// Windows shows notifications only from an app it knows. Registering
    /// the name and icon under the user's own registry key is enough for a
    /// program that wasn't installed.
    fn register_app_id(data_dir: &Path) -> bool {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let icon = data_dir.join("levha-icon.png");
        if !icon.exists() {
            let _ = std::fs::create_dir_all(data_dir);
            let _ = std::fs::write(&icon, include_bytes!("../assets/levha.png"));
        }
        let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(format!("Software\\Classes\\AppUserModelId\\{APP_ID}"))
        else {
            return false;
        };
        key.set_value("DisplayName", &"Levha").is_ok()
            && key
                .set_value("IconUri", &icon.display().to_string())
                .is_ok()
    }

    fn notify_loop(
        app_id: &'static str,
        pending: Arc<Mutex<Vec<Pending>>>,
        enabled: Arc<AtomicBool>,
    ) {
        let mut sent = HashSet::new();
        loop {
            // Often enough for the end of a focus time.
            std::thread::sleep(Duration::from_secs(3));
            if !enabled.load(Ordering::Relaxed) {
                continue;
            }
            let now = chrono::Utc::now().timestamp();
            let due = match pending.lock() {
                Ok(list) => take_due(&list, now, &mut sent),
                Err(_) => continue,
            };
            for reminder in due {
                let _ = tauri_winrt_notification::Toast::new(app_id)
                    .title(&reminder.title)
                    .text1(&reminder.body)
                    .show();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_reminder_is_announced_once_and_again_after_a_snooze() {
        let due = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let mut item = Pending {
            card_id: 7,
            due,
            fire_at: 100,
            snoozed_until: None,
            title: "Pay rent".into(),
            body: String::new(),
        };
        let mut sent = HashSet::new();
        assert!(take_due(std::slice::from_ref(&item), 99, &mut sent).is_empty());
        assert_eq!(
            take_due(std::slice::from_ref(&item), 100, &mut sent).len(),
            1
        );
        assert!(
            take_due(std::slice::from_ref(&item), 200, &mut sent).is_empty(),
            "only once"
        );
        item.snoozed_until = Some(300);
        assert!(take_due(std::slice::from_ref(&item), 250, &mut sent).is_empty());
        assert_eq!(
            take_due(std::slice::from_ref(&item), 300, &mut sent).len(),
            1
        );
    }
}
