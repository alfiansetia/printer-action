//! Tray icon + menu + helper visibility window.
//! Satu-satunya tempat yang mengatur tampil/sembunyi window utama & mini.
//! Aksi headless (tray diklik saat window hidden) memakai state backend
//! sehingga tidak tergantung UI yang sedang terbuka.

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

use crate::state::{AppState, Selection};

pub const ID_INFO: &str = "tray_printer";
pub const ID_SHOW: &str = "tray_show";
pub const ID_MINI: &str = "tray_mini";
pub const ID_FWD: &str = "tray_fwd";
pub const ID_REV: &str = "tray_rev";
pub const ID_FF: &str = "tray_ff";
pub const ID_RFF: &str = "tray_rff";
pub const ID_QUIT: &str = "tray_quit";

/// Handle yang harus hidup selama app jalan (untuk update teks/tooltip).
pub struct TrayHandles {
    pub info: MenuItem<tauri::Wry>,
    pub fwd: MenuItem<tauri::Wry>,
    pub rev: MenuItem<tauri::Wry>,
    pub ff: MenuItem<tauri::Wry>,
    pub rff: MenuItem<tauri::Wry>,
    pub tray: TrayIcon<tauri::Wry>,
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let info = MenuItem::with_id(app, ID_INFO, "Printer: ...", false, None::<&str>)?;
    let show = MenuItem::with_id(app, ID_SHOW, "Tampilkan window", true, None::<&str>)?;
    let mini = MenuItem::with_id(
        app,
        ID_MINI,
        "Widget melayang",
        true,
        None::<&str>,
    )?;
    let fwd = MenuItem::with_id(app, ID_FWD, "Maju 1 baris (LF)", true, None::<&str>)?;
    let rev = MenuItem::with_id(
        app,
        ID_REV,
        "Mundur 1 baris (ESC j)",
        true,
        None::<&str>,
    )?;
    let ff = MenuItem::with_id(app, ID_FF, "Feed maju 1 halaman (FF)", true, None::<&str>)?;
    let rff = MenuItem::with_id(
        app,
        ID_RFF,
        "Feed mundur 1 halaman",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, ID_QUIT, "Keluar", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &info, &sep1, &show, &mini, &sep2, &fwd, &rev, &ff, &rff, &quit,
        ],
    )?;

    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-32.png"))?;
    let tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("Printer Action — Dot Matrix")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id.as_ref()))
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

    app.manage(TrayHandles {
        info,
        fwd,
        rev,
        ff,
        rff,
        tray,
    });
    Ok(())
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        ID_SHOW => show_main(app),
        ID_MINI => toggle_mini(app),
        ID_FWD | ID_REV | ID_FF | ID_RFF => {
            let action = match id {
                ID_FWD => "fwd_line",
                ID_REV => "rev_line",
                ID_RFF => "rev_ff",
                _ => "ff",
            };
            let st = app.state::<AppState>();
            match crate::commands::paper(app.clone(), st, action.to_string()) {
                Ok(_) => {}
                Err(e) => crate::commands::push_log(&format!("[GAGAL-tray] {e}")),
            }
            refresh_tray(app);
        }
        ID_QUIT => app.exit(0),
        _ => {}
    }
}

/// Tampilkan jendela penuh. Independen dari mini: mini tidak diubah,
/// sehingga keduanya bisa tampil bersamaan (mini default terbuka).
pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn hide_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

pub fn toggle_main(app: &AppHandle) {
    let visible = app
        .get_webview_window("main")
        .map(|w| w.is_visible().unwrap_or(false))
        .unwrap_or(false);
    if visible {
        hide_main(app);
    } else {
        show_main(app);
    }
}

/// Tampilkan/sembunyikan widget mini. Independen dari window utama:
/// tidak menyembunyikan/menampilkan main, hanya emit `mini-changed`
/// agar halaman Pengaturan selalu sinkron (tray/hotkey/tombol sama).
pub fn set_mini(app: &AppHandle, visible: bool) {
    if let Some(w) = app.get_webview_window("mini") {
        if visible {
            let _ = w.show();
            let _ = w.set_focus();
        } else {
            let _ = w.hide();
        }
    }
    let _ = app.emit("mini-changed", visible);
}

pub fn toggle_mini(app: &AppHandle) {
    let visible = app
        .get_webview_window("mini")
        .map(|w| w.is_visible().unwrap_or(false))
        .unwrap_or(false);
    set_mini(app, !visible);
}

/// Sinkron teks baris info printer + tooltip dari state + status live.
/// Item Maju/Mundur/Feed dikunci (disabled) bila printer offline /
/// belum dipilih — selaras dengan Beranda & widget mini.
pub fn refresh_tray(app: &AppHandle) {
    let (short, detail) = current_printer_text(app);
    let can = can_print_now(app);
    let handles = app.state::<TrayHandles>();
    // `&` = mnemonic di teks menu → escape.
    let _ = handles.info.set_text(format!("Printer: {}", detail.replace('&', "&&")));
    let _ = handles
        .tray
        .set_tooltip(Some(format!("Printer Action — {short}")));
    let _ = handles.fwd.set_enabled(can);
    let _ = handles.rev.set_enabled(can);
    let _ = handles.ff.set_enabled(can);
    let _ = handles.rff.set_enabled(can);
}

/// Boleh kirim aksi kertas? Cerminan `canPrintTarget` di frontend:
/// false bila belum pilih / printer terdaftar tapi tak READY.
/// Manual yang tak terdaftar tetap diizinkan (blind send).
fn can_print_now(app: &AppHandle) -> bool {
    let sel = app.state::<AppState>().inner.lock().unwrap().selection.clone();
    let target = match &sel {
        Selection::Named(n) => n.clone(),
        Selection::Manual(n) => n.trim().to_string(),
        Selection::None => String::new(),
    };
    if target.trim().is_empty() {
        return false;
    }
    match crate::printer::list_printers_detailed()
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(&target))
    {
        Some(p) => p.is_ready(),
        None => matches!(sel, Selection::Manual(_)),
    }
}

fn current_printer_text(app: &AppHandle) -> (String, String) {
    let sel = app.state::<AppState>().inner.lock().unwrap().selection.clone();
    match sel {
        Selection::Manual(m) => {
            let m = m.trim().to_string();
            if m.is_empty() {
                ("belum diisi".to_string(), "(manual: belum diisi)".to_string())
            } else {
                (m.clone(), format!("{m} (manual)"))
            }
        }
        Selection::Named(name) => {
            let status = crate::printer::list_printers_detailed()
                .into_iter()
                .find(|p| p.name == name)
                .map(|p| p.status_text())
                .unwrap_or_else(|| "tak terdeteksi".to_string());
            (name.clone(), format!("{name} [{status}]"))
        }
        Selection::None => (
            "belum pilih".to_string(),
            "(belum pilih printer)".to_string(),
        ),
    }
}
