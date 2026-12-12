use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Manager, PhysicalPosition, WebviewWindow, WindowEvent,
};

#[cfg(target_os = "windows")]
fn apply_window_rounding(window: &WebviewWindow) {
    use std::ffi::c_void;

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attribute: u32,
            value: *const c_void,
            value_size: u32,
        ) -> i32;
    }

    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: i32 = 2;

    if let Ok(hwnd) = window.hwnd() {
        let preference = DWMWCP_ROUND;
        unsafe {
            DwmSetWindowAttribute(
                hwnd.0 as *mut c_void,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &preference as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn set_window_icon(hwnd: *mut std::ffi::c_void) {
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn CreateIconFromResourceEx(
            resource_bits: *const u8,
            resource_size: u32,
            is_icon: i32,
            version: u32,
            desired_width: i32,
            desired_height: i32,
            flags: u32,
        ) -> *mut c_void;
        fn SendMessageW(
            hwnd: *mut c_void,
            message: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
    }

    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const ICON_BYTES: &[u8] = include_bytes!("../icons/icon.ico");

    fn icon_frame(target_size: u16) -> Option<(&'static [u8], u16, u16)> {
        let count = u16::from_le_bytes(ICON_BYTES.get(4..6)?.try_into().ok()?) as usize;
        for index in 0..count {
            let entry = 6 + index * 16;
            let width = match ICON_BYTES.get(entry)? {
                0 => 256,
                value => *value as u16,
            };
            if width != target_size {
                continue;
            }
            let height = match ICON_BYTES.get(entry + 1)? {
                0 => 256,
                value => *value as u16,
            };
            let size = u32::from_le_bytes(ICON_BYTES.get(entry + 8..entry + 12)?.try_into().ok()?);
            let offset =
                u32::from_le_bytes(ICON_BYTES.get(entry + 12..entry + 16)?.try_into().ok()?)
                    as usize;
            let data = ICON_BYTES.get(offset..offset + size as usize)?;
            return Some((data, width, height));
        }
        None
    }

    for (slot, size) in [(ICON_SMALL, 32), (ICON_BIG, 64)] {
        let Some((data, width, height)) = icon_frame(size) else {
            continue;
        };
        let icon = unsafe {
            CreateIconFromResourceEx(
                data.as_ptr(),
                data.len() as u32,
                1,
                0x0003_0000,
                width as i32,
                height as i32,
                0,
            )
        };
        if !icon.is_null() {
            unsafe {
                SendMessageW(hwnd as *mut c_void, WM_SETICON, slot, icon as isize);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn apply_webview_window_icon(window: &WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        set_window_icon(hwnd.0 as *mut std::ffi::c_void);
    }
}

#[cfg(target_os = "windows")]
fn apply_window_icon(window: &tauri::Window) {
    if let Ok(hwnd) = window.hwnd() {
        set_window_icon(hwnd.0 as *mut std::ffi::c_void);
    }
}

#[cfg(not(target_os = "windows"))]
fn apply_webview_window_icon(window: &WebviewWindow) {
    if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png")) {
        let _ = window.set_icon(icon);
    }
}

#[cfg(not(target_os = "windows"))]
fn apply_window_icon(window: &tauri::Window) {
    if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png")) {
        let _ = window.set_icon(icon);
    }
}

fn is_portable() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("portable.flag").exists()))
        .unwrap_or(false)
}

fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let path = if is_portable() {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        exe.parent()
            .ok_or_else(|| "Cannot locate executable directory".to_string())?
            .join("data")
    } else {
        app.path().app_data_dir().map_err(|error| error.to_string())?
    };
    fs::create_dir_all(&path).map_err(|error| error.to_string())?;
    Ok(path)
}

fn state_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(data_dir(app)?.join("pageisle-state.json"))
}

fn layout_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(data_dir(app)?.join("window-layout.json"))
}

fn save_window_layout(window: &tauri::Window) {
    let Ok(position) = window.outer_position() else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let Ok(path) = layout_path(window.app_handle()) else {
        return;
    };
    let value = serde_json::json!({
        "x": position.x,
        "y": position.y,
        "width": size.width,
        "height": size.height
    });
    let _ = fs::write(path, value.to_string());
}

fn restore_window_layout(window: &tauri::WebviewWindow) {
    let Ok(path) = layout_path(window.app_handle()) else {
        return;
    };
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    if let (Some(x), Some(y)) = (
        value.get("x").and_then(Value::as_i64),
        value.get("y").and_then(Value::as_i64),
    ) {
        let _ = window.set_position(PhysicalPosition::new(x as i32, y as i32));
    }
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn setup_tray(app: &App) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "显示页屿", true, None::<&str>)?;
    let hide_item = MenuItem::with_id(app, "hide", "隐藏", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出页屿", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &hide_item, &separator, &quit_item])?;
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?;

    TrayIconBuilder::with_id("pageisle-tray")
        .icon(icon)
        .tooltip("页屿 PAGEISLE")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

#[tauri::command]
fn load_state(app: AppHandle) -> Result<Option<Value>, String> {
    let path = state_path(&app)?;
    let backup = path.with_extension("json.bak");
    for candidate in [path, backup] {
        if !candidate.exists() {
            continue;
        }
        let text = fs::read_to_string(&candidate).map_err(|error| error.to_string())?;
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            return Ok(Some(value));
        }
    }
    Ok(None)
}

#[tauri::command]
fn save_state(app: AppHandle, state: Value) -> Result<(), String> {
    let path = state_path(&app)?;
    let temp = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");
    let text = serde_json::to_string_pretty(&state).map_err(|error| error.to_string())?;
    fs::write(&temp, text).map_err(|error| error.to_string())?;
    if path.exists() {
        fs::copy(&path, &backup).map_err(|error| error.to_string())?;
        fs::remove_file(&path).map_err(|error| error.to_string())?;
    }
    fs::rename(temp, path).map_err(|error| error.to_string())
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<(), String> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let run = hkcu.open_subkey_with_flags(path, winreg::enums::KEY_SET_VALUE)
        .map_err(|error| error.to_string())?;
    if enabled {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        let command = format!("\"{}\" --hidden", exe.display());
        run.set_value("PageIsle", &command)
            .map_err(|error| error.to_string())
    } else {
        match run.delete_value("PageIsle") {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

#[tauri::command]
fn hide_window(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|error| error.to_string())
}

#[tauri::command]
fn show_window(window: WebviewWindow) -> Result<(), String> {
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

#[tauri::command]
fn set_always_on_top(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    window
        .set_always_on_top(enabled)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn start_window_drag(window: WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|error| error.to_string())
}

#[tauri::command]
fn resize_window(window: WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    window
        .set_size(tauri::LogicalSize::new(width, height))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .setup(|app| {
            setup_tray(app)?;
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                let _ = window_vibrancy::apply_acrylic(&window, Some((25, 25, 25, 118)));
                #[cfg(target_os = "windows")]
                apply_window_rounding(&window);
                apply_webview_window_icon(&window);
                restore_window_layout(&window);

                if std::env::args().any(|argument| argument == "--hidden") {
                    let _ = window.hide();
                }

            }
            Ok(())
        })
        .on_window_event(|window, event| {
            match event {
                WindowEvent::Moved(position) => {
                    if let Ok(Some(monitor)) = window.current_monitor() {
                        let area = monitor.position();
                        let size = monitor.size();
                        let scale = monitor.scale_factor();
                        let threshold = (28.0 * scale) as i32;
                        let outer = window.outer_size().unwrap_or_default();
                        let mut x = position.x;
                        let mut y = position.y;
                        if (x - area.x).abs() <= threshold {
                            x = area.x;
                        } else if (area.x + size.width as i32 - (x + outer.width as i32)).abs() <= threshold {
                            x = area.x + size.width as i32 - outer.width as i32;
                        }
                        if (y - area.y).abs() <= threshold {
                            y = area.y;
                        } else if (area.y + size.height as i32 - (y + outer.height as i32)).abs() <= threshold {
                            y = area.y + size.height as i32 - outer.height as i32;
                        }
                        if x != position.x || y != position.y {
                            let _ = window.set_position(PhysicalPosition::new(x, y));
                        }
                    }
                    save_window_layout(window);
                }
                WindowEvent::Focused(true) => {
                    use std::sync::Once;
                    static ICON_APPLIED: Once = Once::new();
                    ICON_APPLIED.call_once(|| apply_window_icon(window));
                }
                WindowEvent::Resized(_) | WindowEvent::Focused(false) => save_window_layout(window),
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    save_window_layout(window);
                    let _ = window.hide();
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            load_state,
            save_state,
            set_autostart,
            hide_window,
            show_window,
            set_always_on_top,
            start_window_drag,
            resize_window,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running PageIsle");
}
