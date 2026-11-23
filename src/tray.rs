//! Tray icon + menu klik-kanan.
//! Aturan AI: label menu & ID stabil, lihat `ai/HOTKEY_TRAY.md`.
//! Ikon diambil dari `crate::icon` (sama dengan ikon window & exe).

use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub const MENU_SHOW: &str = "tray_show";
pub const MENU_FWD: &str = "tray_fwd";
pub const MENU_REV: &str = "tray_rev";
pub const MENU_FF: &str = "tray_ff";
pub const MENU_QUIT: &str = "tray_quit";

pub struct AppTray {
    #[allow(dead_code)]
    pub icon: TrayIcon,
    #[allow(dead_code)]
    pub item_show: MenuItem,
    #[allow(dead_code)]
    pub item_fwd: MenuItem,
    #[allow(dead_code)]
    pub item_rev: MenuItem,
    #[allow(dead_code)]
    pub item_ff: MenuItem,
    #[allow(dead_code)]
    pub item_quit: MenuItem,
}

fn make_icon() -> tray_icon::Icon {
    const S: usize = 32;
    let rgba = crate::icon::rgba(S);
    tray_icon::Icon::from_rgba(rgba, S as u32, S as u32).expect("tray icon rgba")
}

impl AppTray {
    pub fn build() -> Result<Self, String> {
        let menu = Menu::new();
        let item_show = MenuItem::with_id(MENU_SHOW, "Tampilkan / Sembunyikan", true, None);
        let item_fwd = MenuItem::with_id(MENU_FWD, "Maju 1 baris (LF)", true, None);
        let item_rev = MenuItem::with_id(MENU_REV, "Mundur 1 baris (ESC j)", true, None);
        let item_ff = MenuItem::with_id(MENU_FF, "Form Feed (FF)", true, None);
        let item_quit = MenuItem::with_id(MENU_QUIT, "Keluar", true, None);
        menu.append_items(&[
            &item_show, &item_fwd, &item_rev, &item_ff, &item_quit,
        ])
        .map_err(|e| format!("tray menu: {e}"))?;

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Printer Action — Dot Matrix")
            .with_icon(make_icon())
            .build()
            .map_err(|e| format!("tray build: {e}"))?;

        Ok(Self {
            icon,
            item_show,
            item_fwd,
            item_rev,
            item_ff,
            item_quit,
        })
    }

    /// Poll event tray. Kembalikan string ID menu yang diklik (jika ada)
    /// dan apakah ikon di-klik-kiri.
    pub fn poll() -> (Vec<String>, bool) {
        let mut menus = Vec::new();
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            menus.push(ev.id.0.clone());
        }
        let mut left_click = false;
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: tray_icon::MouseButton::Left,
                ..
            } = ev
            {
                left_click = true;
            }
        }
        (menus, left_click)
    }
}
