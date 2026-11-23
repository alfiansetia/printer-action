//! Bantuan Win32 langsung untuk show/hide window (sinkron).
//!
//! Jangan andalkan `ViewportCommand` saja: saat window hidden, event loop
//! eframe bisa tidak memproses perintah sehingga window macet hidden
//! (klik "Tampilkan" tidak mempan). `ShowWindow(HWND)` bekerja walau
//! event loop macet, dari thread mana pun, sehingga boleh dipanggil
//! langsung dari thread tray / proses kedua.

/// Append satu baris log ke %TEMP%\printer-action.log.
/// Bisa dipanggil dari thread mana pun (dipakai thread tray).
pub fn tmp_log(tag: &str, msg: &str) {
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
        let _ = writeln!(f, "[{}][{}] {}", secs, tag, msg);
    }
}

/// Cari top-level window berdasarkan sebagian judul (substring, bukan
/// exact match agar tahan beda dash/spasi). `EnumWindows` tetap
/// menemukan window yang hidden. Lookup fresh tiap panggilan —
/// murah (hanya saat klik) dan selalu benar.
#[cfg(target_os = "windows")]
pub fn find_hwnd_by_title_part(part: &'static str) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{BOOL, FALSE, HWND, LPARAM, TRUE};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW};

    struct Search {
        part: &'static str,
        found: Option<HWND>,
    }

    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = unsafe { &mut *(lparam.0 as *mut Search) };
        let mut buf = [0u16; 512];
        let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
        if n > 0 {
            let title = String::from_utf16_lossy(&buf[..n as usize]);
            if title.contains(search.part) {
                search.found = Some(hwnd);
                return FALSE; // berhenti
            }
        }
        TRUE // lanjut
    }

    let mut search = Search { part, found: None };
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut search as *mut Search as isize));
    }
    search.found
}

/// Tampilkan window via Win32 langsung. Return true bila HWND ketemu.
/// Idempoten: aman dipanggil walau window sudah tampil.
#[cfg(target_os = "windows")]
pub fn win_show() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    if let Some(hwnd) = find_hwnd_by_title_part("Printer Action") {
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = BringWindowToTop(hwnd);
            // Boleh gagal (aturan foreground Windows) — window tetap tampil,
            // hanya fokus/taskbar yang mungkin sekadar berkedip.
            let _ = SetForegroundWindow(hwnd);
        }
        true
    } else {
        false
    }
}

/// Sembunyikan window via Win32 langsung. Return true bila HWND ketemu.
#[cfg(target_os = "windows")]
pub fn win_hide() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    if let Some(hwnd) = find_hwnd_by_title_part("Printer Action") {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        true
    } else {
        false
    }
}

/// Kondisi tampil window menurut OS. `None` bila HWND tidak ketemu.
#[cfg(target_os = "windows")]
#[allow(dead_code)]
pub fn win_is_visible() -> Option<bool> {
    use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    find_hwnd_by_title_part("Printer Action")
        .map(|hwnd| unsafe { IsWindowVisible(hwnd).as_bool() })
}
