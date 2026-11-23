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

#[derive(Clone, Debug)]
pub struct StateInner {
    pub selection: Selection,
    pub mm: f32,
    pub n_lines: u32,
    pub hotkey_enabled: bool,
}

impl Default for StateInner {
    fn default() -> Self {
        Self {
            selection: Selection::None,
            mm: 5.0,
            n_lines: 3,
            hotkey_enabled: true,
        }
    }
}

pub struct AppState {
    pub inner: Mutex<StateInner>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(StateInner::default()),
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
}
