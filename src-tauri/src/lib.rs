//! Entry backend Tauri: plugin, command, tray, hotkey, window.
//! Logika bisnis (printer/tray/state) 100% di sini; frontend hanya
//! menampilkan + memanggil command. Lihat kontrak di `FRONTEND.md`.

mod commands;
mod printer;
mod state;
mod tray;

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Status tahan-tombol per hotkey: (masih_ditekan, terakhir_dieksekusi).
/// OS mengirim Pressed berulang saat tombol DITAHAN (key-repeat) — tanpa
/// ini, menahan Ctrl+Alt+Right berarti FF dikirim berkali-kali sampai
/// kertas habis. Aturan: abaikan Pressed berulang selagi belum ada Released.
static HOTKEY_HELD: Mutex<Option<HashMap<String, (bool, Instant)>>> = Mutex::new(None);

/// true bila Pressed ini eksekusi baru (bukan ulangan karena ditahan).
fn hotkey_press_is_fresh(action: &str) -> bool {
    use std::collections::hash_map::Entry;
    let now = Instant::now();
    let mut guard = HOTKEY_HELD.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    match map.entry(action.to_string()) {
        Entry::Occupied(mut e) => {
            let (held, last) = e.get_mut();
            // Masih ditahan + belum 2 dtk sejak eksekusi terakhir → ulangan OS, abaikan.
            if *held && now.duration_since(*last) < Duration::from_secs(2) {
                return false;
            }
            *held = true;
            *last = now;
            true
        }
        Entry::Vacant(e) => {
            e.insert((true, now));
            true
        }
    }
}

fn hotkey_released(action: &str) {
    if let Some(map) = HOTKEY_HELD.lock().unwrap().as_mut() {
        if let Some((held, _)) = map.get_mut(action) {
            *held = false;
        }
    }
}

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
    // rev halaman-penuh dihapus (bablas/copot di tractor) → Left = Mundur N baris.
    let pairs = [
        ("ctrl+alt+ArrowUp", "fwd_line"),
        ("ctrl+alt+ArrowDown", "rev_line"),
        ("ctrl+alt+ArrowRight", "ff"),
        ("ctrl+alt+ArrowLeft", "rev_n"),
    ];
    for (shortcut, action) in pairs {
        let action = action.to_string();
        if let Err(e) = gs.on_shortcut(shortcut, move |app, _s, e| {
            if e.state == ShortcutState::Pressed {
                if hotkey_press_is_fresh(&action) {
                    paper_hotkey(app, &action);
                }
            } else {
                hotkey_released(&action);
            }
        }) {
            commands::push_log(&format!("[hotkey] daftar {shortcut} gagal: {e}"));
        }
    }
    if let Err(e) = gs.on_shortcut("ctrl+alt+KeyH", |app, _s, e| {
        if e.state == ShortcutState::Pressed {
            if hotkey_press_is_fresh("toggle_main") {
                tray::toggle_main(app);
            }
        } else {
            hotkey_released("toggle_main");
        }
    }) {
        commands::push_log(&format!("[hotkey] daftar ctrl+alt+KeyH gagal: {e}"));
    }
    if let Err(e) = gs.on_shortcut("ctrl+alt+KeyM", |app, _s, e| {
        if e.state == ShortcutState::Pressed {
            if hotkey_press_is_fresh("toggle_mini") {
                tray::toggle_mini(app);
            }
        } else {
            hotkey_released("toggle_mini");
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
            commands::set_feed_mm,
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
