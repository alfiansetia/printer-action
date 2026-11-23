//! Tray icon + menu klik-kanan.
//! Aturan AI: label menu & ID stabil, lihat `ai/HOTKEY_TRAY.md`.
//! Ikon digambar prosedural (tanpa file eksternal) agar build tetap 1 exe.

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

fn make_icon_rgba() -> tray_icon::Icon {
    // 32x32: background biru tua + kotak putih (simbol kertas printer).
    const S: usize = 32;
    let mut rgba = vec![0u8; S * S * 4];
    for y in 0..S {
        for x in 0..S {
            let i = (y * S + x) * 4;
            let border = x < 2 || y < 2 || x >= S - 2 || y >= S - 2;
            if border {
                rgba[i..i + 4].copy_from_slice(&[30, 64, 175, 255]); // biru
            } else {
                // kertas putih di tengah
                let paper = x >= 9 && x < 23 && y >= 7 && y < 25;
                if paper {
                    rgba[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                } else {
                    rgba[i..i + 4].copy_from_slice(&[219, 234, 254, 255]); // biru muda
                }
            }
        }
    }
    // garis teks di kertas
    for row in [11usize, 14, 17, 20] {
        for x in 11..21 {
            let i = (row * S + x) * 4;
            rgba[i..i + 4].copy_from_slice(&[30, 64, 175, 255]);
        }
    }
    tray_icon::Icon::from_rgba(rgba, 32, 32).expect("tray icon rgba")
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
            .with_icon(make_icon_rgba())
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
