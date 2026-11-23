//! Global hotkey: jalan walau window tidak fokus.
//! Default (bisa diubah di UI):
//! - Ctrl+Alt+Up    = Maju 1 baris
//! - Ctrl+Alt+Down  = Mundur 1 baris
//! - Ctrl+Alt+Right = Form Feed
//! - Ctrl+Alt+H     = Tampilkan / sembunyikan window
//!
//! Aturan AI: ID hotkey stabil, jangan ganti tanpa update `ai/HOTKEY_TRAY.md`.

use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager,
};
use std::sync::mpsc::{channel, Receiver, Sender};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    ForwardLine,
    ReverseLine,
    FormFeed,
    ToggleWindow,
    ToggleMini,
}

pub struct HotkeyHandle {
    _manager: GlobalHotKeyManager, // harus hidup selama app jalan
    pub rx: Receiver<HotkeyAction>,
    ids: Vec<(u32, HotkeyAction)>,
}

impl HotkeyHandle {
    pub fn register() -> Result<(Self, Sender<HotkeyAction>), String> {
        let manager = GlobalHotKeyManager::new().map_err(|e| format!("hotkey init: {e}"))?;
        let (tx, rx) = channel::<HotkeyAction>();
        // Sender kembalian dipakai bila perlu trigger manual dari tray.
        let (stx, _) = (tx.clone(), ());
        let defs: Vec<(Modifiers, Code, HotkeyAction)> = vec![
            (
                Modifiers::CONTROL | Modifiers::ALT,
                Code::ArrowUp,
                HotkeyAction::ForwardLine,
            ),
            (
                Modifiers::CONTROL | Modifiers::ALT,
                Code::ArrowDown,
                HotkeyAction::ReverseLine,
            ),
            (
                Modifiers::CONTROL | Modifiers::ALT,
                Code::ArrowRight,
                HotkeyAction::FormFeed,
            ),
            (
                Modifiers::CONTROL | Modifiers::ALT,
                Code::KeyH,
                HotkeyAction::ToggleWindow,
            ),
            (
                Modifiers::CONTROL | Modifiers::ALT,
                Code::KeyM,
                HotkeyAction::ToggleMini,
            ),
        ];
        let mut ids = Vec::new();
        for (mods, code, act) in defs {
            let hk = HotKey::new(Some(mods), code);
            manager.register(hk).map_err(|e| format!("register {act:?}: {e}"))?;
            ids.push((hk.id(), act));
        }
        // Catat: GlobalHotKeyEvent::receiver() adalah global singleton;
        // polling dilakukan di `poll()` tiap frame eframe.
        Ok((
            Self {
                _manager: manager,
                rx,
                ids,
            },
            stx,
        ))
    }

    /// Panggil tiap frame. Kembalikan aksi yang ditekan sejak frame lalu.
    pub fn poll(&self) -> Vec<HotkeyAction> {
        let mut out = Vec::new();
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if ev.state == global_hotkey::HotKeyState::Pressed {
                if let Some((_, act)) = self.ids.iter().find(|(id, _)| *id == ev.id) {
                    out.push(*act);
                }
            }
        }
        // Pesan manual (dari tray/menu) via channel:
        while let Ok(a) = self.rx.try_recv() {
            out.push(a);
        }
        out
    }

    pub fn describe() -> Vec<(&'static str, &'static str)> {
        vec![
            ("Ctrl+Alt+Up", "Maju 1 baris"),
            ("Ctrl+Alt+Down", "Mundur 1 baris"),
            ("Ctrl+Alt+Right", "Form Feed"),
            ("Ctrl+Alt+H", "Tampil / sembunyi"),
            ("Ctrl+Alt+M", "Widget melayang / jendela"),
        ]
    }
}
