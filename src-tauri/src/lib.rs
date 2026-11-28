//! Entry backend Tauri: plugin, command, tray, hotkey, window.
//! Logika bisnis (printer/tray/state) 100% di sini; frontend hanya
//! menampilkan + memanggil command. Lihat kontrak di `FRONTEND.md`.

mod commands;
mod printer;
mod state;
mod tray;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Eksekusi aksi kertas dari hotkey global (headless-safe).
fn paper_hotkey(app: &AppHandle, action: &str) {
    let enabled = app
        .state::<state::AppState>()
        .inner
        .lock()
        .map(|i| i.hotkey_enabled)
        .unwrap_or(false);
    if !enabled {
        return;
    }
    let st = app.state::<state::AppState>();
    match commands::paper(app.clone(), st, action.to_string()) {
        Ok(_) => {}
        Err(e) => commands::push_log(&format!("[GAGAL-hotkey] {e}")),
    }
}

fn register_hotkeys(app: &AppHandle) {
    let gs = app.global_shortcut();
    // Aksi kertas: handler per-shortcut (tanpa pencocokan string).
    let pairs = [
        ("ctrl+alt+ArrowUp", "fwd_line"),
        ("ctrl+alt+ArrowDown", "rev_line"),
        ("ctrl+alt+ArrowRight", "ff"),
        ("ctrl+alt+ArrowLeft", "rev_ff"),
    ];
    for (shortcut, action) in pairs {
        let action = action.to_string();
        if let Err(e) = gs.on_shortcut(shortcut, move |app, _s, e| {
            if e.state == ShortcutState::Pressed {
                paper_hotkey(app, &action);
            }
        }) {
            commands::push_log(&format!("[hotkey] daftar {shortcut} gagal: {e}"));
        }
    }
    if let Err(e) = gs.on_shortcut("ctrl+alt+KeyH", |app, _s, e| {
        if e.state == ShortcutState::Pressed {
            tray::toggle_main(app);
        }
    }) {
        commands::push_log(&format!("[hotkey] daftar ctrl+alt+KeyH gagal: {e}"));
    }
    if let Err(e) = gs.on_shortcut("ctrl+alt+KeyM", |app, _s, e| {
        if e.state == ShortcutState::Pressed {
            tray::toggle_mini(app);
        }
    }) {
        commands::push_log(&format!("[hotkey] daftar ctrl+alt+KeyM gagal: {e}"));
    }
}

pub fn run() {
    // Panic/startup log (release tanpa console).
    let startup_log = std::env::temp_dir().join("printer-action-startup.log");
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&startup_log)
        {
            let _ = writeln!(file, "PANIC: {info}");
        }
    }));

    tauri::Builder::default()
        // Instance kedua: bangunkan window utama lalu keluar.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::list_printers,
            commands::get_ui_state,
            commands::set_selection,
            commands::set_mm,
            commands::set_n_lines,
            commands::set_hotkey_enabled,
            commands::set_mini_scale,
            commands::paper,
            commands::auto_select,
            commands::get_log,
            commands::clear_log,
            commands::show_main,
            commands::set_mini,
        ])
        .setup(|app| {
            tray::build_tray(app.handle())?;
            tray::refresh_tray(app.handle());
            // Default saat dibuka: hanya widget melayang yang tampil.
            // Window utama ngumpet (mulai hidden + pastikan hidden),
            // dibuka lewat tray / expand di mini / Ctrl+Alt+H.
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.hide();
            }
            if let Some(mini) = app.get_webview_window("mini") {
                let _ = mini.show();
            }
            // Tombol X = sembunyi ke tray (bukan keluar).
            if let Some(main) = app.get_webview_window("main") {
                let handle = app.handle().clone();
                main.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        tray::hide_main(&handle);
                    }
                });
            }
            register_hotkeys(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Printer Action");
}
