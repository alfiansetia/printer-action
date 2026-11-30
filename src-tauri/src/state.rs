//! State milik backend — sumber kebenaran untuk pilihan printer &
//! pengaturan. Frontend hanya mencerminkan (mirror); aksi headless
//! (tray, hotkey, instance kedua) selalu membaca dari sini sehingga
//! tetap jalan walau window disembunyikan.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Selection {
    Named(String),
    Manual(String),
    #[default]
    None,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct StateInner {
    pub selection: Selection,
    pub mm: f32,
    pub n_lines: u32,
    pub hotkey_enabled: bool,
    /// Skala widget melayang (1.0 = normal). Diatur di Pengaturan.
    pub mini_scale: f32,
    /// Jarak feed custom (mm) untuk tombol feed widget/Beranda.
    /// Default 140 ≈ 1/2 kwarto: cetak setengah → sobek → mundurkan pakai lagi.
    pub feed_mm: f32,
}

impl Default for StateInner {
    fn default() -> Self {
        Self {
            selection: Selection::None,
            mm: 5.0,
            n_lines: 3,
            hotkey_enabled: true,
            mini_scale: 1.0,
            feed_mm: 140.0,
        }
    }
}

pub struct AppState {
    pub inner: Mutex<StateInner>,
}

impl Default for AppState {
    fn default() -> Self {
        // Muat pilihan tersimpan agar selamat dari restart aplikasi.
        Self {
            inner: Mutex::new(AppState::load_settings()),
        }
    }
}

impl AppState {
    /// Nama printer efektif dari pilihan saat ini (kosong = belum pilih).
    pub fn printer_name(inner: &StateInner) -> String {
        match &inner.selection {
            Selection::Named(n) => n.clone(),
            Selection::Manual(n) => n.trim().to_string(),
            Selection::None => String::new(),
        }
    }

    /// Lokasi file pengaturan persisten. `%APPDATA%\PrinterAction\`
    /// di Windows; override via env `PRINTER_ACTION_SETTINGS` (test/portable).
    pub fn settings_path() -> std::path::PathBuf {
        if let Ok(p) = std::env::var("PRINTER_ACTION_SETTINGS") {
            if !p.trim().is_empty() {
                return std::path::PathBuf::from(p);
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            std::path::PathBuf::from(appdata)
                .join("PrinterAction")
                .join("settings.json")
        } else {
            std::env::temp_dir().join("printer-action-settings.json")
        }
    }

    /// Muat pengaturan tersimpan (dipanggil sekali saat startup via `Default`).
    /// File rusak/hilang → default pabrik. Nilai dijepit ke rentang valid.
    pub fn load_settings() -> StateInner {
        let loaded: Option<StateInner> = std::fs::read_to_string(Self::settings_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok());
        match loaded {
            Some(mut v) => {
                v.mm = v.mm.clamp(0.5, 200.0);
                v.n_lines = v.n_lines.clamp(1, 200);
                v.mini_scale = if v.mini_scale.is_finite() {
                    v.mini_scale.clamp(0.6, 1.6)
                } else {
                    1.0
                };
                // File lama (sebelum ada feed_mm) → 0 → default 1/2 kwarto.
                v.feed_mm = if v.feed_mm.is_finite() && v.feed_mm > 0.0 {
                    v.feed_mm.clamp(10.0, 400.0)
                } else {
                    140.0
                };
                v
            }
            None => StateInner::default(),
        }
    }

    /// Simpan pengaturan (dipanggil tiap ada perubahan). Tulis atomik
    /// via file tmp + rename agar crash di tengah tulis tak merusak file.
    pub fn save_settings(inner: &StateInner) {
        let path = Self::settings_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(inner) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_dan_clamp() {
        let dir = std::env::temp_dir().join(format!("pa-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("settings.json");
        std::env::set_var("PRINTER_ACTION_SETTINGS", &path);

        let src = StateInner {
            selection: Selection::Named("LX-310".to_string()),
            mm: 999.0, // di luar rentang → dijepit saat load
            n_lines: 0,
            hotkey_enabled: false,
            mini_scale: 9.0, // di luar rentang → dijepit ke 1.6
            feed_mm: 999.0, // di luar rentang → dijepit ke 400
        };
        AppState::save_settings(&src);
        let back = AppState::load_settings();
        assert!(matches!(back.selection, Selection::Named(ref n) if n == "LX-310"));
        assert_eq!(back.mm, 200.0);
        assert_eq!(back.n_lines, 1);
        assert!(!back.hotkey_enabled);
        assert_eq!(back.mini_scale, 1.6);
        assert_eq!(back.feed_mm, 400.0);

        let _ = std::fs::remove_dir_all(&dir);
        std::env::remove_var("PRINTER_ACTION_SETTINGS");
    }

    #[test]
    fn settings_hilang_berarti_default() {
        let dir = std::env::temp_dir().join(format!("pa-test-missing-{}", std::process::id()));
        let path = dir.join("settings.json"); // sengaja tidak dibuat
        std::env::set_var("PRINTER_ACTION_SETTINGS", &path);
        let back = AppState::load_settings();
        assert!(matches!(back.selection, Selection::None));
        assert_eq!(back.mm, 5.0);
        assert_eq!(back.feed_mm, 140.0); // default 1/2 kwarto
        std::env::remove_var("PRINTER_ACTION_SETTINGS");
    }
}
