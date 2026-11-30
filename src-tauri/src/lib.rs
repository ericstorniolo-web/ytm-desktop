use std::sync::Mutex;

use serde_json::Value;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

const YTM_URL: &str = "https://music.youtube.com";
const INJECT_JS: &str = include_str!("inject.js");
// A normal browser user agent that matches the engine underneath, so Google
// sign-in and YouTube Music treat the app like a regular browser.
#[cfg(target_os = "windows")]
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";
#[cfg(target_os = "macos")]
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15";

#[derive(Default)]
struct NowPlaying(Mutex<Value>);

/// Called by the injected script on music.youtube.com with the current track.
#[tauri::command]
fn now_playing(app: AppHandle, state: State<NowPlaying>, info: Value) {
    let changed_title = {
        let mut cur = state.0.lock().unwrap();
        let changed = cur.get("title") != info.get("title") || cur.get("playing") != info.get("playing");
        *cur = info.clone();
        changed
    };
    let _ = app.emit_to("mini", "now-playing", &info);
    if changed_title {
        if let Some(tray) = app.tray_by_id("main") {
            let title = info.get("title").and_then(Value::as_str).unwrap_or("");
            let artist = info.get("artist").and_then(Value::as_str).unwrap_or("");
            let tip = if title.is_empty() {
                "YTM Desktop".to_string()
            } else {
                format!("{title} - {artist}")
            };
            // Windows caps tray tooltips at 127 characters.
            let tip: String = tip.chars().take(120).collect();
            let _ = tray.set_tooltip(Some(tip));
        }
    }
}

#[tauri::command]
fn get_now_playing(state: State<NowPlaying>) -> Value {
    state.0.lock().unwrap().clone()
}

/// Play/pause, next or previous, sent to the YouTube Music page.
#[tauri::command]
fn control(app: AppHandle, action: String) {
    send_control(&app, &action);
}

#[tauri::command]
fn show_main(app: AppHandle) {
    show_main_window(&app);
}

#[tauri::command]
fn hide_mini(app: AppHandle) {
    if let Some(w) = app.get_webview_window("mini") {
        let _ = w.hide();
    }
}

fn send_control(app: &AppHandle, action: &str) {
    if !matches!(action, "playpause" | "next" | "previous") {
        return;
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.eval(&format!("window.__ytmDesktop && window.__ytmDesktop.control('{action}')"));
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn toggle_mini(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("mini") {
        if w.is_visible().unwrap_or(false) {
            let _ = w.hide();
        } else {
            let _ = w.show();
            let _ = w.set_focus();
        }
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show YouTube Music", true, None::<&str>)?;
    let playpause = MenuItem::with_id(app, "playpause", "Play / Pause", true, None::<&str>)?;
    let next = MenuItem::with_id(app, "next", "Next", true, None::<&str>)?;
    let previous = MenuItem::with_id(app, "previous", "Previous", true, None::<&str>)?;
    let mini = MenuItem::with_id(app, "mini", "Mini player", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[&show, &mini, &sep1, &playpause, &next, &previous, &sep2, &quit],
    )?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("YTM Desktop")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "mini" => toggle_mini(app),
            "quit" => app.exit(0),
            action => send_control(app, action),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_denylist(&["mini"])
                .build(),
        )
        .manage(NowPlaying::default())
        .invoke_handler(tauri::generate_handler![
            now_playing,
            get_now_playing,
            control,
            show_main,
            hide_mini
        ])
        .setup(|app| {
            let url = YTM_URL.parse().expect("valid url");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("YouTube Music")
                .inner_size(1200.0, 800.0)
                .min_inner_size(420.0, 320.0)
                .user_agent(USER_AGENT)
                .initialization_script(INJECT_JS)
                .build()?;
            build_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing either window hides it; music keeps playing from the tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building YTM Desktop")
        .run(|_app, _event| {
            // macOS: clicking the Dock icon brings the hidden window back.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show_main_window(_app);
            }
        });
}
