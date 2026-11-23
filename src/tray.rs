//! Tray icon + menu klik-kanan.
//! Aturan AI: label menu & ID stabil, lihat `ai/HOTKEY_TRAY.md`.
//! Ikon diambil dari `crate::icon` (sama dengan ikon window & exe).

use std::sync::mpsc::{self, Receiver};
use std::time::Duration;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub const MENU_SHOW: &str = "tray_show";
pub const MENU_MINI: &str = "tray_mini";
pub const MENU_FWD: &str = "tray_fwd";
pub const MENU_REV: &str = "tray_rev";
pub const MENU_FF: &str = "tray_ff";
pub const MENU_QUIT: &str = "tray_quit";
/// Baris info (disabled, tidak bisa diklik): menampilkan printer terpilih.
pub const MENU_PRINTER: &str = "tray_printer";

pub struct AppTray {
    #[allow(dead_code)]
    pub icon: TrayIcon,
    #[allow(dead_code)]
    pub item_printer: MenuItem,
    #[allow(dead_code)]
    pub item_show: MenuItem,
    #[allow(dead_code)]
    pub item_mini: MenuItem,
    #[allow(dead_code)]
    pub item_fwd: MenuItem,
    #[allow(dead_code)]
    pub item_rev: MenuItem,
    #[allow(dead_code)]
    pub item_ff: MenuItem,
    #[allow(dead_code)]
    pub item_quit: MenuItem,
    events: Receiver<TrayAction>,
}

enum TrayAction {
    Menu(String),
    LeftClick,
}

fn make_icon() -> tray_icon::Icon {
    const S: usize = 32;
    let rgba = crate::icon::rgba(S);
    tray_icon::Icon::from_rgba(rgba, S as u32, S as u32).expect("tray icon rgba")
}

impl AppTray {
    pub fn build(ctx: egui::Context) -> Result<Self, String> {
        let menu = Menu::new();
        // Baris info paling atas (disabled): "Printer: xxx".
        // Diupdate via set_printer_info() setiap pilihan berubah.
        let item_printer = MenuItem::with_id(MENU_PRINTER, "Printer: ...", false, None);
        let item_show = MenuItem::with_id(MENU_SHOW, "Tampilkan window", true, None);
        let item_mini = MenuItem::with_id(MENU_MINI, "Widget melayang", true, None);
        let item_fwd = MenuItem::with_id(MENU_FWD, "Maju 1 baris (LF)", true, None);
        let item_rev = MenuItem::with_id(MENU_REV, "Mundur 1 baris (ESC j)", true, None);
        let item_ff = MenuItem::with_id(MENU_FF, "Form Feed (FF)", true, None);
        let item_quit = MenuItem::with_id(MENU_QUIT, "Keluar", true, None);
        menu.append_items(&[&item_printer, &item_show, &item_mini, &item_fwd, &item_rev, &item_ff, &item_quit])
            .map_err(|e| format!("tray menu: {e}"))?;

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Printer Action — Dot Matrix")
            .with_icon(make_icon())
            .build()
            .map_err(|e| format!("tray build: {e}"))?;

        // Show/hide dieksekusi LANGSUNG di thread ini via Win32 (sinkron),
        // TANPA menunggu update(). Alasannya: saat window hidden, event loop
        // eframe bisa berhenti memproses repaint sehingga ViewportCommand
        // yang dikirim dari update() tidak pernah dieksekusi (window macet
        // hidden). Event tetap diteruskan ke channel agar update() nanti
        // menyinkronkan flag `visible` + state viewport saat jalan lagi.
        // Idempoten: ShowWindow berulang aman.
        let (tx, events) = mpsc::channel();
        std::thread::Builder::new()
            .name("printer-action-tray-events".to_string())
            .spawn(move || loop {
                while let Ok(ev) = MenuEvent::receiver().try_recv() {
                    if ev.id.0 == MENU_QUIT {
                        // Keluar tidak bergantung pada repaint jendela. Ini
                        // penting karena jendela bisa tersembunyi di tray.
                        std::process::exit(0);
                    }
                    #[cfg(target_os = "windows")]
                    if ev.id.0 == MENU_SHOW {
                        let ok = crate::win::win_show();
                        crate::win::tmp_log(
                            "tray",
                            &format!(
                                "menu_show -> win_show {}",
                                if ok { "OK" } else { "HWND-TIDAK-KETEMU" }
                            ),
                        );
                    }
                    if tx.send(TrayAction::Menu(ev.id.0.clone())).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
                while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
                    if matches!(
                        ev,
                        TrayIconEvent::Click {
                            button: tray_icon::MouseButton::Left,
                            ..
                        }
                    ) {
                        #[cfg(target_os = "windows")]
                        {
                            let ok = crate::win::win_show();
                            crate::win::tmp_log(
                                "tray",
                                &format!(
                                    "left_click -> win_show {}",
                                    if ok { "OK" } else { "HWND-TIDAK-KETEMU" }
                                ),
                            );
                        }
                        if tx.send(TrayAction::LeftClick).is_err() {
                            return;
                        }
                        ctx.request_repaint();
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            })
            .map_err(|e| format!("tray event thread: {e}"))?;

        Ok(Self {
            icon,
            item_printer,
            item_show,
            item_mini,
            item_fwd,
            item_rev,
            item_ff,
            item_quit,
            events,
        })
    }

    /// Update baris info printer di menu tray + tooltip ikon.
    /// `short`: nama pendek untuk tooltip. `detail`: teks lengkap untuk
    /// baris menu (mis. "EPSON LX-310 [READY]" / "xxx (manual)").
    /// Dipanggil hanya saat pilihan berubah (bukan tiap frame).
    pub fn set_printer_info(&self, short: &str, detail: &str) {
        // `&` di teks menu = mnemonic, jadi escape jadi `&&`.
        let safe = detail.replace('&', "&&");
        self.item_printer.set_text(format!("Printer: {safe}"));
        let _ = self
            .icon
            .set_tooltip(Some(format!("Printer Action — {short}")));
    }

    /// Poll event tray. Kembalikan string ID menu yang diklik (jika ada)
    /// dan apakah ikon di-klik-kiri.
    pub fn poll(&self) -> (Vec<String>, bool) {
        let mut menus = Vec::new();
        let mut left_click = false;
        while let Ok(ev) = self.events.try_recv() {
            match ev {
                TrayAction::Menu(id) => menus.push(id),
                TrayAction::LeftClick => left_click = true,
            }
        }
        (menus, left_click)
    }
}
