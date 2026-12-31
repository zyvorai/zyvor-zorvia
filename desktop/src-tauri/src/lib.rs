// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

mod paths;
mod secrets;
mod server;
#[cfg(test)]
mod testutil;

use paths::AppSettings;
use server::ServerState;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::webview::{DownloadEvent, NewWindowResponse};
use tauri::{AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_clipboard_manager::ClipboardExt;

#[tauri::command]
fn app_url(state: tauri::State<ServerState>) -> Result<Option<String>, String> {
    server::app_url(&state)
}

#[tauri::command]
fn get_settings() -> Result<AppSettings, String> {
    paths::load_settings()
}

#[tauri::command]
fn set_settings(settings: AppSettings) -> Result<(), String> {
    paths::save_settings(settings)
}

#[tauri::command]
fn save_and_restart(app: AppHandle, settings: AppSettings) -> Result<(), String> {
    paths::save_settings(settings)?;
    // A restart from the main thread skips the exit events.
    server::shutdown(&app.state::<ServerState>());
    app.restart()
}

/// How long a copied password stays on the clipboard.
const CLIPBOARD_TTL: Duration = Duration::from_secs(60);

#[derive(Default)]
struct Zoom(Mutex<Option<f64>>);

fn next_zoom(current: f64, action: &str) -> f64 {
    match action {
        "zoom-in" => (current + 0.1).min(2.0),
        "zoom-out" => (current - 0.1).max(0.5),
        _ => 1.0,
    }
}

fn zoom(app: &AppHandle, action: &str) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    let state = app.state::<Zoom>();
    let Ok(mut g) = state.0.lock() else { return };
    let z = next_zoom(g.unwrap_or(1.0), action);
    if w.set_zoom(z).is_ok() {
        *g = Some(z);
    }
}

fn main_eval(app: &AppHandle, script: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.eval(script);
    }
}

/// Hands a fixed program one argument; no shell is involved.
fn open_with_system(args: &[&std::ffi::OsStr]) -> bool {
    match std::process::Command::new("/usr/bin/open")
        .args(args)
        .spawn()
    {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            true
        }
        Err(_) => false,
    }
}

fn server_url(app: &AppHandle) -> Option<Url> {
    let url = server::app_url(&app.state::<ServerState>()).ok()??;
    Url::parse(&url).ok()
}

fn open_in_browser(app: &AppHandle) {
    match server_url(app) {
        Some(url) => {
            open_with_system(&[url.as_str().as_ref()]);
        }
        None => notify(app, "The server is not ready yet.".into()),
    }
}

fn show_log(app: &AppHandle) {
    let log = server::log_path();
    if log.is_file() {
        open_with_system(&["-t".as_ref(), log.as_os_str()]);
    } else {
        notify(
            app,
            "There is no server log yet. A remote server keeps its own.".into(),
        );
    }
}

#[derive(Debug, PartialEq)]
enum NewWindow {
    /// The console itself: a second app window.
    App,
    /// Another web site: the default browser.
    Browser,
    Refuse,
}

fn classify_new_window(url: &Url, server: Option<&Url>) -> NewWindow {
    if !matches!(url.scheme(), "http" | "https") {
        NewWindow::Refuse
    } else if server.is_some_and(|s| s.origin() == url.origin()) {
        NewWindow::App
    } else {
        NewWindow::Browser
    }
}

/// The main window is built here, not from the config alone, because without
/// these handlers WKWebView ignores `target="_blank"` links and downloads.
fn create_main_window(app: &AppHandle) -> tauri::Result<()> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .cloned()
        .ok_or(tauri::Error::WindowNotFound)?;
    let handle = app.clone();
    let count = AtomicUsize::new(0);
    let downloads = app.clone();
    WebviewWindowBuilder::from_config(app, &config)?
        .on_new_window(move |url, features| {
            match classify_new_window(&url, server_url(&handle).as_ref()) {
                NewWindow::App => {
                    // These labels are in no capability: no IPC access.
                    let label = format!("console-{}", count.fetch_add(1, Ordering::Relaxed));
                    let blank =
                        WebviewUrl::External(Url::parse("about:blank").expect("static URL"));
                    match WebviewWindowBuilder::new(&handle, label, blank)
                        .window_features(features)
                        .title("Zorvia")
                        .build()
                    {
                        Ok(window) => NewWindowResponse::Create { window },
                        Err(_) => NewWindowResponse::Deny,
                    }
                }
                NewWindow::Browser => {
                    open_with_system(&[url.as_str().as_ref()]);
                    NewWindowResponse::Deny
                }
                NewWindow::Refuse => NewWindowResponse::Deny,
            }
        })
        // The default destination is ~/Downloads, never over an existing file.
        .on_download(move |_, event| {
            if let DownloadEvent::Finished { success, .. } = event {
                let body = if success {
                    "Download saved to your Downloads folder."
                } else {
                    "The download failed."
                };
                notify(&downloads, body.into());
            }
            true
        })
        .build()?;
    Ok(())
}

fn open_settings_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("Zorvia Settings")
        .inner_size(460.0, 460.0)
        .resizable(false)
        .build();
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn copy_admin_password(app: &AppHandle) {
    if paths::load_settings().is_ok_and(|s| s.remote_url.is_some_and(|u| !u.trim().is_empty())) {
        return notify(app, "A remote server has its own passwords.".into());
    }
    let body = match secrets::admin_password() {
        Ok(pw) => match app.clipboard().write_text(pw.clone()) {
            Ok(()) => {
                clear_clipboard_later(app.clone(), pw);
                "Admin password copied for 60 seconds. Sign in as “admin”.".to_string()
            }
            Err(e) => format!("Could not copy: {e}"),
        },
        Err(e) => format!("Could not read the password: {e}"),
    };
    notify(app, body);
}

/// Clears the clipboard, unless the user has copied something else since.
fn clear_clipboard_later(app: AppHandle, secret: String) {
    std::thread::spawn(move || {
        std::thread::sleep(CLIPBOARD_TTL);
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if handle.clipboard().read_text().is_ok_and(|t| t == secret) {
                let _ = handle.clipboard().clear();
            }
        });
    });
}

/// Shows a desktop notification without blocking the menu handler. Failures are
/// ignored: the notification is only a confirmation.
pub(crate) fn notify(app: &AppHandle, body: String) {
    // macOS attributes a notification to an application bundle; an unbundled
    // development run has none, so it borrows Terminal's.
    #[cfg(target_os = "macos")]
    let _ = notify_rust::set_application(if tauri::is_dev() {
        "com.apple.Terminal"
    } else {
        app.config().identifier.as_str()
    });
    #[cfg(not(target_os = "macos"))]
    let _ = app;
    tauri::async_runtime::spawn_blocking(move || {
        let _ = notify_rust::Notification::new()
            .summary("Zorvia")
            .body(&body)
            .auto_icon()
            .show();
    });
}

fn setup_menu(app: &AppHandle) -> tauri::Result<()> {
    let app_menu = Submenu::with_items(
        app,
        "Zorvia",
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "settings", "Settings…", true, Some("CmdOrCtrl+,"))?,
            &MenuItem::with_id(app, "copy-pw", "Copy Admin Password", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let item =
        |id: &str, text: &str, key: Option<&str>| MenuItem::with_id(app, id, text, true, key);
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &item("reload", "Reload", Some("CmdOrCtrl+R"))?,
            &item("back", "Back", Some("CmdOrCtrl+["))?,
            &item("forward", "Forward", Some("CmdOrCtrl+]"))?,
            &PredefinedMenuItem::separator(app)?,
            &item("zoom-reset", "Actual Size", Some("CmdOrCtrl+0"))?,
            &item("zoom-in", "Zoom In", Some("CmdOrCtrl+="))?,
            &item("zoom-out", "Zoom Out", Some("CmdOrCtrl+-"))?,
            &PredefinedMenuItem::separator(app)?,
            &item("open-browser", "Open in Browser", None)?,
            &item("show-log", "Show Server Log", None)?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::fullscreen(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    app.set_menu(Menu::with_items(app, &[&app_menu, &edit, &view, &window])?)?;
    app.on_menu_event(|app, event| match event.id().as_ref() {
        "settings" => open_settings_window(app),
        "copy-pw" => copy_admin_password(app),
        "reload" => {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.reload();
            }
        }
        "back" => main_eval(app, "history.back()"),
        "forward" => main_eval(app, "history.forward()"),
        id @ ("zoom-reset" | "zoom-in" | "zoom-out") => zoom(app, id),
        "open-browser" => open_in_browser(app),
        "show-log" => show_log(app),
        _ => {}
    });
    Ok(())
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "tray-open", "Open Zorvia", true, None::<&str>)?,
            &MenuItem::with_id(app, "tray-settings", "Settings…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "tray-quit", "Quit Zorvia", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Zorvia")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray-open" => show_main(app),
            "tray-settings" => open_settings_window(app),
            "tray-quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(ServerState::default())
        .manage(Zoom::default())
        .invoke_handler(tauri::generate_handler![
            app_url,
            get_settings,
            set_settings,
            save_and_restart
        ])
        .setup(|app| {
            create_main_window(app.handle())?;
            setup_menu(app.handle())?;
            setup_tray(app.handle())?;
            server::start_in_background(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building the Zorvia desktop app");

    app.run(|app, event| match event {
        // Closing the main window hides it; the tray keeps the app alive.
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::CloseRequested { api, .. },
            ..
        } if label == "main" => {
            api.prevent_close();
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.hide();
            }
        }
        // Clicking the Dock icon brings a hidden window back.
        RunEvent::Reopen { .. } => show_main(app),
        RunEvent::ExitRequested { .. } | RunEvent::Exit => {
            server::shutdown(&app.state::<ServerState>());
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_windows_stay_in_the_app_only_for_the_console() {
        let url = |s| Url::parse(s).unwrap();
        let server = url("http://127.0.0.1:5000/");
        let of = |s| classify_new_window(&url(s), Some(&server));
        assert_eq!(of("http://127.0.0.1:5000/pods/logs"), NewWindow::App);
        assert_eq!(of("http://127.0.0.1:5001/"), NewWindow::Browser);
        assert_eq!(of("https://zyvor.dev"), NewWindow::Browser);
        assert_eq!(of("file:///etc/passwd"), NewWindow::Refuse);
        assert_eq!(of("javascript:alert(1)"), NewWindow::Refuse);
    }

    #[test]
    fn zoom_stays_in_range() {
        assert_eq!(next_zoom(2.0, "zoom-in"), 2.0);
        assert_eq!(next_zoom(0.5, "zoom-out"), 0.5);
        assert_eq!(next_zoom(1.7, "zoom-reset"), 1.0);
    }
}
