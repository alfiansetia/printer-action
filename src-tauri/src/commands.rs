//! Tauri commands — kontrak dengan frontend, lihat `FRONTEND.md`.
//! Semua aksi kertas headless (tray/hotkey) lewat `run_paper_action`
///! agar log + event seragam.

use crate::printer::{self, PrinterKind};
use crate::state::{AppState, Selection};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterDto {
    pub name: String,
    pub port: String,
    pub driver: String,
    pub status_text: String,
    pub detail_line: String,
    pub debug_line: String,
    pub jobs: u32,
    pub kind: &'static str,
    pub is_ready: bool,
    pub is_default: bool,
}

fn kind_of(k: PrinterKind) -> &'static str {
    match k {
        PrinterKind::Ready => "ready",
        PrinterKind::Busy => "busy",
        PrinterKind::Paused => "paused",
        PrinterKind::Offline => "offline",
        PrinterKind::PaperOut => "paper",
        PrinterKind::Error => "error",
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyDto {
    pub combo: &'static str,
    pub desc: &'static str,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiState {
    pub selection: Selection,
    pub mm: f32,
    pub n_lines: u32,
    pub hotkey_enabled: bool,
    pub hotkeys: Vec<HotkeyDto>,
    pub mini_visible: bool,
    pub mini_scale: f32,
    pub feed_mm: f32,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperResult {
    pub ok: bool,
    pub message: String,
    pub bytes: usize,
    pub hex: String,
}

pub const HOTKEYS: [(&str, &str); 6] = [
    ("Ctrl+Alt+Up", "Maju 1 baris"),
    ("Ctrl+Alt+Down", "Mundur 1 baris"),
    ("Ctrl+Alt+Right", "Eject 1 halaman (FF)"),
    ("Ctrl+Alt+Left", "Mundur N baris"),
    ("Ctrl+Alt+H", "Tampil / sembunyi"),
    ("Ctrl+Alt+M", "Widget melayang / jendela"),
];

/// Ukuran dasar widget mini (px logis) — dikali mini_scale.
/// Layout ikon sebaris: ramping agar tidak menutupi layar.
pub const MINI_BASE_W: f64 = 272.0;
pub const MINI_BASE_H: f64 = 116.0;

/// Terapkan skala ke window mini (dipakai saat startup tak perlu —
/// cukup saat user ubah di Pengaturan; mini menerapkan zoom CSS sendiri).
fn apply_mini_size(app: &AppHandle, scale: f32) {
    use tauri::LogicalSize;
    if let Some(w) = app.get_webview_window("mini") {
        let s = scale.clamp(0.6, 1.6) as f64;
        let _ = w.set_size(LogicalSize::new(MINI_BASE_W * s, MINI_BASE_H * s));
    }
}

/// Batas file log: dipangkas otomatis bila lewat 1 MiB,
/// 2000 baris terakhir dipertahankan (lihat `trim_log_file`).
const LOG_MAX_BYTES: u64 = 1024 * 1024;
const LOG_KEEP_LINES: usize = 2000;

pub fn push_log(msg: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("printer-action.log");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{}] {}", secs, msg);
    }
    // Auto-clear berbasis ukuran: cek metadata murah tiap tulis,
    // pangkas hanya saat kelebihan (bukan tiap baris).
    if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) > LOG_MAX_BYTES {
        trim_log_file(&path);
    }
}

/// Pangkas file log ke `LOG_KEEP_LINES` baris terakhir (+ pengaman
/// baris raksasa via batas char). Gagal baca/tulis = abaikan.
fn trim_log_file(path: &std::path::Path) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(LOG_KEEP_LINES);
    let mut keep = lines[start..].join("\n");
    keep.push('\n');
    if keep.len() > LOG_MAX_BYTES as usize {
        let cut = keep.len() - (LOG_MAX_BYTES as usize / 2);
        let idx = keep.floor_char_boundary(cut);
        keep = keep[idx..].to_string();
    }
    let _ = std::fs::write(path, keep);
}

#[tauri::command]
pub fn list_printers() -> Vec<PrinterDto> {
    printer::list_printers_detailed()
        .into_iter()
        .map(|p| PrinterDto {
            name: p.name.clone(),
            port: p.port.clone(),
            driver: p.driver.clone(),
            status_text: p.status_text(),
            detail_line: p.detail_line(),
            debug_line: p.debug_line(),
            jobs: p.jobs,
            kind: kind_of(p.kind()),
            is_ready: p.is_ready(),
            is_default: p.is_default,
        })
        .collect()
}

#[tauri::command]
pub fn get_ui_state(app: AppHandle, state: State<AppState>) -> UiState {
    let inner = state.inner.lock().unwrap();
    UiState {
        selection: inner.selection.clone(),
        mm: inner.mm,
        n_lines: inner.n_lines,
        hotkey_enabled: inner.hotkey_enabled,
        hotkeys: HOTKEYS
            .iter()
            .map(|(c, d)| HotkeyDto { combo: c, desc: d })
            .collect(),
        mini_visible: is_mini_visible(&app),
        mini_scale: inner.mini_scale,
        feed_mm: inner.feed_mm,
    }
}

/// kind: "named" | "manual" | "none".
#[tauri::command]
pub fn set_selection(
    app: AppHandle,
    state: State<AppState>,
    kind: String,
    name: String,
) -> UiState {
    {
        let mut inner = state.inner.lock().unwrap();
        inner.selection = match kind.as_str() {
            "named" => Selection::Named(name),
            "manual" => Selection::Manual(name),
            _ => Selection::None,
        };
        AppState::save_settings(&inner);
    }
    crate::tray::refresh_tray(&app);
    get_ui_state(app, state)
}

#[tauri::command]
pub fn set_mm(state: State<AppState>, mm: f32) {
    let mut inner = state.inner.lock().unwrap();
    inner.mm = mm.clamp(0.5, 200.0);
    AppState::save_settings(&inner);
}

#[tauri::command]
pub fn set_n_lines(state: State<AppState>, n: u32) {
    let mut inner = state.inner.lock().unwrap();
    inner.n_lines = n.clamp(1, 200);
    AppState::save_settings(&inner);
}

#[tauri::command]
pub fn set_hotkey_enabled(state: State<AppState>, enabled: bool) {
    let mut inner = state.inner.lock().unwrap();
    inner.hotkey_enabled = enabled;
    AppState::save_settings(&inner);
}

/// Jarak feed custom (10–400 mm) untuk tombol feed widget/Beranda.
/// Default 140 ≈ 1/2 kwarto (cetak setengah → sobek → mundurkan pakai lagi).
#[tauri::command]
pub fn set_feed_mm(state: State<AppState>, feed_mm: f32) -> f32 {
    let v = feed_mm.clamp(10.0, 400.0);
    let mut inner = state.inner.lock().unwrap();
    inner.feed_mm = v;
    AppState::save_settings(&inner);
    v
}

/// Skala widget melayang (0.6–1.6). Disimpan + window mini di-resize
/// + emit `mini-scale` agar widget menerapkan zoom CSS seketika.
#[tauri::command]
pub fn set_mini_scale(app: AppHandle, state: State<AppState>, scale: f32) -> f32 {
    let scaled = scale.clamp(0.6, 1.6);
    {
        let mut inner = state.inner.lock().unwrap();
        inner.mini_scale = scaled;
        AppState::save_settings(&inner);
    }
    apply_mini_size(&app, scaled);
    let _ = app.emit("mini-scale", scaled);
    scaled
}

/// Jalankan aksi kertas memakai pilihan backend (headless-safe).
/// action: fwd_line | rev_line | ff | fwd_mm | rev_mm | fwd_n | rev_n | fwd_feed | rev_feed
/// (`*_feed` memakai jarak feed_mm custom; rev halaman-penuh tetap TIDAK
/// disediakan karena menarik kertas tractor sampai copot).
#[tauri::command]
pub fn paper(
    app: AppHandle,
    state: State<AppState>,
    action: String,
) -> Result<PaperResult, String> {
    let (name, mm, n, feed_mm) = {
        let inner = state.inner.lock().unwrap();
        (
            AppState::printer_name(&inner),
            inner.mm,
            inner.n_lines,
            inner.feed_mm,
        )
    };
    if name.trim().is_empty() {
        return Err("Pilih / isi nama printer dulu.".to_string());
    }
    // Kunci pengaman lapis backend: printer terdaftar tapi tak READY
    // (offline / kertas habis / error) langsung ditolak di sini, sehingga
    // tray, hotkey global, dan mini yang datanya basi tetap tidak bisa kirim.
    // Mode manual yang namanya tak terdaftar tetap dicoba (blind send).
    if let Some(info) = printer::list_printers_detailed()
        .into_iter()
        .find(|p| p.name == name)
    {
        if !info.is_ready() {
            let message = format!("Terkunci: printer tidak siap ({}).", info.status_text());
            push_log(&format!("[KUNCI] {name} status {} — aksi {action} ditolak", info.status_text()));
            return Err(message);
        }
    }
    let (bytes, label) = match action.as_str() {
        "fwd_line" => (printer::cmd_line_feed(), "Maju-1-baris (LF)".to_string()),
        "rev_line" => (
            printer::cmd_reverse_line(),
            "Mundur-1-baris (ESC j 36)".to_string(),
        ),
        "ff" => (printer::cmd_form_feed(), "Eject-1-halaman (FF)".to_string()),
        "fwd_mm" => (
            printer::build_forward_mm(mm),
            format!("Maju-{mm:.1}mm"),
        ),
        "rev_mm" => (
            printer::build_reverse_mm(mm),
            format!("Mundur-{mm:.1}mm"),
        ),
        "fwd_n" => (
            printer::cmd_forward_lines(n),
            format!("Maju-{n}-baris"),
        ),
        "rev_n" => (
            printer::cmd_reverse_lines(n),
            format!("Mundur-{n}-baris"),
        ),
        "fwd_feed" => (
            printer::build_forward_mm(feed_mm),
            format!("Feed-maju-{feed_mm:.0}mm"),
        ),
        "rev_feed" => (
            printer::build_reverse_mm(feed_mm),
            format!("Feed-mundur-{feed_mm:.0}mm"),
        ),
        other => return Err(format!("Aksi tidak dikenal: {other}")),
    };
    let hex = printer::hex_dump(&bytes);
    let doc = format!("PrinterAction-{label}");
    match printer::send_raw(&name, &bytes, &doc) {
        Ok(sent) => {
            let message = format!("OK: {label} -> {name} ({sent} byte)");
            push_log(&format!("[OK] {label} -> [{hex}] ({sent})"));
            let result = PaperResult {
                ok: true,
                message: message.clone(),
                bytes: sent,
                hex,
            };
            let _ = app.emit("paper-done", &result);
            crate::tray::refresh_tray(&app);
            Ok(result)
        }
        Err(e) => {
            let message = format!("GAGAL: {label} — {e}");
            push_log(&format!("[GAGAL] {label} : {e}"));
            let result = PaperResult {
                ok: false,
                message: message.clone(),
                bytes: 0,
                hex,
            };
            let _ = app.emit("paper-done", &result);
            crate::tray::refresh_tray(&app);
            Err(message)
        }
    }
}

/// Pilih otomatis saat pertama kali: tebak dot-matrix (LX-310 dsb),
/// lalu printer default Windows, lalu printer pertama. Paritas dengan app lama.
#[tauri::command]
pub fn auto_select(app: AppHandle, state: State<AppState>) -> UiState {
    let has = {
        !matches!(
            state.inner.lock().unwrap().selection,
            Selection::None
        )
    };
    if !has {
        let printers = printer::list_printers_detailed();
        let pick = printer::guess_dotmatrix(&printers)
            .and_then(|i| printers.get(i))
            .or_else(|| printers.iter().find(|p| p.is_default))
            .or_else(|| printers.first())
            .map(|p| p.name.clone());
        if let Some(name) = pick {
            state.inner.lock().unwrap().selection = Selection::Named(name);
            crate::tray::refresh_tray(&app);
        }
    }
    get_ui_state(app, state)
}

#[tauri::command]
pub fn get_log() -> String {
    let path = std::env::temp_dir().join("printer-action.log");
    let content =
        std::fs::read_to_string(&path).unwrap_or_else(|_| "Belum ada aktivitas.".to_string());
    content.lines().rev().take(500).collect::<Vec<_>>().join("\n")
}

/// Kosongkan file log + tulis 1 baris penanda (tombol Bersihkan).
#[tauri::command]
pub fn clear_log() -> String {
    let path = std::env::temp_dir().join("printer-action.log");
    match std::fs::write(&path, "") {
        Ok(_) => {
            push_log("[INFO] Log dibersihkan dari aplikasi.");
            "Log dibersihkan.".to_string()
        }
        Err(e) => format!("Gagal membersihkan log: {e}"),
    }
}

#[tauri::command]
pub fn show_main(app: AppHandle) {
    crate::tray::show_main(&app);
}

#[tauri::command]
pub fn set_mini(app: AppHandle, visible: bool) {
    crate::tray::set_mini(&app, visible);
    let _ = app.emit("mini-changed", visible);
}

pub fn is_mini_visible(app: &AppHandle) -> bool {
    app.get_webview_window("mini")
        .map(|w| w.is_visible().unwrap_or(false))
        .unwrap_or(false)
}
