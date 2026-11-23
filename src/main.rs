#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Printer Action — tombol virtual maju/mundur kertas (ESC/P, Windows).
//! Modul: `printer` (ESC/P + RAW), `ui` (theme reusable),
//! `hotkeys` (global hotkey), `tray` (tray icon).
//! Aturan AI: baca `ai/README.md` dulu sebelum ubah file ini.

mod hotkeys;
mod icon;
mod printer;
mod tray;
mod ui;
mod win;

use eframe::egui;
use hotkeys::{HotkeyAction, HotkeyHandle};
use printer::{PrinterInfo, PrinterKind};
use ui::{icons, ActionButton, SectionHeader};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Beranda, Pengaturan, Log }

fn badge_kind_of(kind: PrinterKind) -> &'static str {
    match kind {
        PrinterKind::Ready => "ready",
        PrinterKind::Busy => "busy",
        PrinterKind::Paused => "paused",
        PrinterKind::Offline => "offline",
        PrinterKind::PaperOut => "paper",
        PrinterKind::Error => "error",
    }
}

struct App {
    printers: Vec<PrinterInfo>,
    selected_idx: Option<usize>,
    manual_name: String,
    use_manual: bool,
    mm: f32,
    n_lines: i32,
    last_status: String,
    last_ok: bool,
    hotkey_enabled: bool,
    // Harus hidup selama app jalan (jangan di-drop):
    _hotkey: Option<HotkeyHandle>,
    _tray: Option<tray::AppTray>,
    visible: bool,
    page: Page,
    quit_requested: bool,
    /// Mode widget melayang (window mini borderless always-on-top).
    /// Saat aktif, window utama disembunyikan ke tray.
    mini_mode: bool,
    /// Penanda log sekali per aktivasi widget (diagnosis: apakah
    /// viewport mini benar-benar ter-render).
    mini_painted: bool,
    /// Cache teks info printer terakhir yang dikirim ke tray
    /// (agar set_printer_info hanya dipanggil saat berubah).
    tray_printer_label: String,
}

impl App {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        ui::install_phosphor(&_cc.egui_ctx);
        // Ikuti tema Windows (light/dark) agar kontras kartu & teks selalu pas.
        _cc.egui_ctx.set_theme(egui::ThemePreference::System);
        let printers = printer::list_printers_detailed();
        let selected_idx =
            printer::guess_dotmatrix(&printers).or(if printers.is_empty() { None } else { Some(0) });

        // Hotkey: gagal daftar -> jalan tanpa hotkey (log peringatan).
        let hk = match HotkeyHandle::register() {
            Ok((h, _)) => Some(h),
            Err(e) => {
                eprintln!("hotkey register gagal: {e}");
                None
            }
        };
        let has_hk = hk.is_some();

        // Tray: gagal build -> jalan tanpa tray.
        let tr = match tray::AppTray::build(_cc.egui_ctx.clone()) {
            Ok(t) => Some(t),
            Err(e) => {
                eprintln!("tray build gagal: {e}");
                None
            }
        };

        let app = Self {
            printers,
            selected_idx,
            manual_name: String::new(),
            use_manual: false,
            mm: 5.0,
            n_lines: 3,
            last_status: "Siap.".to_string(),
            last_ok: true,
            hotkey_enabled: has_hk,
            _hotkey: hk,
            _tray: tr,
            visible: true,
            page: Page::Beranda,
            quit_requested: false,
            mini_mode: false,
            mini_painted: false,
            tray_printer_label: String::new(),
        };
        if !has_hk {
            app.push_log("Peringatan: global hotkey tidak aktif di sesi ini.".to_string());
        }
        app
    }

    fn printer_name(&self) -> String {
        if self.use_manual {
            self.manual_name.trim().to_string()
        } else {
            self.selected_idx
                .and_then(|i| self.printers.get(i))
                .map(|p| p.name.clone())
                .unwrap_or_default()
        }
    }

    fn selected_printer(&self) -> Option<&PrinterInfo> {
        if self.use_manual {
            return None;
        }
        self.selected_idx.and_then(|i| self.printers.get(i))
    }

    fn refresh_printers(&mut self) {
        self.printers = printer::list_printers_detailed();
        if self.printers.is_empty() {
            self.push_log("Tidak ada printer terdeteksi.".to_string());
        } else {
            let ringkas: Vec<String> = self
                .printers
                .iter()
                .map(|p| format!("{} [{}]", p.name, p.status_text()))
                .collect();
            self.push_log(format!(
                "Ketemu {} printer: {}",
                self.printers.len(),
                ringkas.join(" | ")
            ));
            if self.selected_idx.map_or(true, |i| i >= self.printers.len()) {
                self.selected_idx = Some(0);
            }
        }
    }

    /// Riwayat pengiriman dicatat ke file (tidak ditampilkan di UI agar ringkas).
    /// Lokasi: %TEMP%\printer-action.log
    fn push_log(&self, msg: String) {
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
    }

    fn do_send(&mut self, bytes: Vec<u8>, label: &str) {
        let name = self.printer_name();
        let doc = format!("PrinterAction-{}", label);
        match printer::send_raw(&name, &bytes, &doc) {
            Ok(n) => {
                self.last_ok = true;
                self.last_status = format!("OK: {} -> {} ({} byte)", label, name, n);
                self.push_log(format!(
                    "[OK] {} -> [{}] ({} byte)",
                    label,
                    printer::hex_dump(&bytes),
                    n
                ));
            }
            Err(e) => {
                self.last_ok = false;
                self.last_status = format!("GAGAL: {} — {}", label, e);
                self.push_log(format!("[GAGAL] {} : {}", label, e));
                self.push_log(
                    "Tips: (1) nama printer harus persis, (2) printer Online & driver ESC/P fisik, (3) LX-310 pakai driver ESC/P.".to_string(),
                );
            }
        }
    }

    fn act_fwd_line(&mut self) {
        self.do_send(printer::cmd_line_feed(), "Maju-1-baris (LF)");
    }
    fn act_rev_line(&mut self) {
        self.do_send(printer::cmd_reverse_line(), "Mundur-1-baris (ESC j 36)");
    }
    fn act_ff(&mut self) {
        self.do_send(printer::cmd_form_feed(), "FormFeed (FF)");
    }
    fn act_fwd_mm(&mut self) {
        let mm = self.mm;
        self.do_send(
            printer::build_forward_mm(mm),
            &format!("Maju-{:.1}mm", mm),
        );
    }
    fn act_rev_mm(&mut self) {
        let mm = self.mm;
        self.do_send(
            printer::build_reverse_mm(mm),
            &format!("Mundur-{:.1}mm", mm),
        );
    }
    fn act_fwd_n(&mut self) {
        let n = self.n_lines.clamp(1, 200) as u32;
        self.do_send(printer::cmd_forward_lines(n), &format!("Maju-{}-baris", n));
    }
    fn act_rev_n(&mut self) {
        let n = self.n_lines.clamp(1, 200) as u32;
        self.do_send(printer::cmd_reverse_lines(n), &format!("Mundur-{}-baris", n));
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        self.visible = true;
        // Perintah ke event loop eframe (sinkronisasi state viewport) ...
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        // ... DITAMBAH Win32 langsung yang sinkron. Ini perbaikan utama:
        // saat window hidden, request_redraw/request_repaint bisa diabaikan
        // OS sehingga update() tidak jalan dan ViewportCommand antre tanpa
        // diproses. ShowWindow(HWND) bekerja walau event loop macet.
        #[cfg(target_os = "windows")]
        {
            let ok = win::win_show();
            self.push_log(format!(
                "show_window: {}",
                if ok { "OK" } else { "HWND tidak ketemu" }
            ));
        }
        ctx.request_repaint();
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        self.visible = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        // Sembunyikan seketika via Win32 juga (sinkron, tidak nunggu frame).
        #[cfg(target_os = "windows")]
        {
            let ok = win::win_hide();
            self.push_log(format!(
                "hide_window: {}",
                if ok { "OK" } else { "HWND tidak ketemu" }
            ));
        }
    }

    fn toggle_window(&mut self, ctx: &egui::Context) {
        if self.visible {
            self.hide_window(ctx);
        } else {
            self.show_window(ctx);
        }
    }

    /// Alihkan mode widget melayang <-> jendela penuh.
    /// Mini ON: window utama disembunyikan, widget tampil.
    /// Mini OFF: widget ditutup, window utama ditampilkan.
    fn toggle_mini(&mut self, ctx: &egui::Context) {
        self.mini_mode = !self.mini_mode;
        if self.mini_mode {
            self.mini_painted = false; // log ulang tiap aktivasi
            self.hide_window(ctx);
            self.push_log("Mode widget melayang aktif.".to_string());
        } else {
            self.show_window(ctx);
            self.push_log("Kembali ke jendela penuh.".to_string());
        }
    }

    /// Nama pendek printer untuk label widget (dipotong bila panjang).
    fn mini_printer_short(&self) -> String {
        let name = self.printer_name();
        if name.trim().is_empty() {
            "(belum pilih)".to_string()
        } else if name.chars().count() > 30 {
            format!("{}…", name.chars().take(30).collect::<String>())
        } else {
            name
        }
    }

    /// Render widget melayang: window kedua borderless, opaque,
    /// always-on-top, tanpa tombol taskbar. Harus dipanggil tiap frame
    /// selama mini_mode aktif (viewport immediate otomatis tertutup
    /// saat tidak dipanggil).
    ///
    /// CATATAN: sengaja OPAQUE (tanpa with_transparent) karena swapchain
    /// transparan wgpu bermasalah di sebagian GPU/PC (window bisa tidak
    /// muncul sama sekali). Kartu tetap terlihat melayang karena
    /// borderless + always-on-top.
    fn render_mini_widget(&mut self, ctx: &egui::Context) {
        let builder = egui::ViewportBuilder::default()
            // Judul TANPA "Dot Matrix" agar tidak tertukar dengan window
            // utama saat dicari via EnumWindows (win.rs mencari "Dot Matrix").
            .with_title("Printer Action Mini")
            .with_inner_size([284.0, 122.0])
            .with_min_inner_size([260.0, 110.0])
            .with_resizable(false)
            .with_decorations(false)
            .with_taskbar(false)
            .with_always_on_top();
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("printer_action_mini"),
            builder,
            |mini_ctx, class| {
                if !self.mini_painted {
                    self.mini_painted = true;
                    let kind = if matches!(class, egui::ViewportClass::Embedded) {
                        "Embedded"
                    } else {
                        "Native"
                    };
                    self.push_log(format!("Widget mini ter-render (class={kind})."));
                }
                // Alt+F4 di widget = kembali ke tray (mini mati, utama tetap hidden).
                if mini_ctx.input(|i| i.viewport().close_requested()) {
                    self.mini_mode = false;
                    self.push_log("Widget mini ditutup (close_requested).".to_string());
                    return;
                }
                egui::CentralPanel::default().show(mini_ctx, |ui| {
                        egui::Frame::NONE
                            .fill(ui.visuals().window_fill())
                            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                            .corner_radius(10)
                            .inner_margin(8)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // Area drag: sisa lebar strip judul.
                                    let reserve = 52.0;
                                    let w = (ui.available_width() - reserve).max(40.0);
                                    let (rect, resp) = ui.allocate_exact_size(
                                        egui::vec2(w, 18.0),
                                        egui::Sense::drag(),
                                    );
                                    ui.painter().text(
                                        rect.left_center(),
                                        egui::Align2::LEFT_CENTER,
                                        self.mini_printer_short(),
                                        egui::FontId::proportional(12.0),
                                        ui.visuals().weak_text_color(),
                                    );
                                    if resp.drag_started() {
                                        mini_ctx.send_viewport_cmd(
                                            egui::ViewportCommand::StartDrag,
                                        );
                                    }
                                    resp.on_hover_text("Geser untuk memindahkan widget");
                                    // Kembali ke jendela penuh.
                                    if ui
                                        .small_button(format!("{}", icons::HOUSE))
                                        .on_hover_text("Jendela penuh")
                                        .clicked()
                                    {
                                        self.mini_mode = false;
                                        self.show_window(mini_ctx);
                                    }
                                    // Sembunyi ke tray (widget + utama hidden).
                                    if ui
                                        .small_button(format!("{}", icons::MINUS))
                                        .on_hover_text("Sembunyi ke tray")
                                        .clicked()
                                    {
                                        self.mini_mode = false;
                                    }
                                });
                                ui.add_space(2.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let sz = egui::vec2(84.0, 48.0);
                                    if ui
                                        .add_sized(
                                            sz,
                                            egui::Button::new(
                                                egui::RichText::new(format!(
                                                    "{}\nMaju",
                                                    icons::ARROW_UP
                                                ))
                                                .size(13.0),
                                            ),
                                        )
                                        .on_hover_text("Maju 1 baris (LF)")
                                        .clicked()
                                    {
                                        self.act_fwd_line();
                                    }
                                    if ui
                                        .add_sized(
                                            sz,
                                            egui::Button::new(
                                                egui::RichText::new(format!(
                                                    "{}\nMundur",
                                                    icons::ARROW_DOWN
                                                ))
                                                .size(13.0),
                                            ),
                                        )
                                        .on_hover_text("Mundur 1 baris (ESC j)")
                                        .clicked()
                                    {
                                        self.act_rev_line();
                                    }
                                    if ui
                                        .add_sized(
                                            sz,
                                            egui::Button::new(
                                                egui::RichText::new(format!(
                                                    "{}\nFeed",
                                                    icons::EJECT
                                                ))
                                                .size(13.0),
                                            ),
                                        )
                                        .on_hover_text("Form Feed")
                                        .clicked()
                                    {
                                        self.act_ff();
                                    }
                                });
                            });
                    });
            },
        );
    }

    fn handle_external_events(&mut self, ctx: &egui::Context) {
        // 1) Hotkey global
        if self.hotkey_enabled {
            if let Some(hk) = &self._hotkey {
                for act in hk.poll() {
                    match act {
                        HotkeyAction::ForwardLine => self.act_fwd_line(),
                        HotkeyAction::ReverseLine => self.act_rev_line(),
                        HotkeyAction::FormFeed => self.act_ff(),
                        HotkeyAction::ToggleWindow => {
                            self.toggle_window(ctx);
                        }
                        HotkeyAction::ToggleMini => {
                            self.toggle_mini(ctx);
                        }
                    }
                }
            }
        }
        // 2) Tray menu / klik kiri
        let (menus, left_click) = self
            ._tray
            .as_ref()
            .map(tray::AppTray::poll)
            .unwrap_or_default();
        for id in menus {
            match id.as_str() {
                tray::MENU_FWD => self.act_fwd_line(),
                tray::MENU_REV => self.act_rev_line(),
                tray::MENU_FF => self.act_ff(),
                tray::MENU_SHOW => {
                    // Selalu tampilkan (bukan toggle) supaya klik
                    // "Tampilkan" tidak mungkin salah arah menyembunyikan
                    // saat flag visible desync dari kondisi window asli.
                    // Tampilkan = jendela penuh (widget mini dimatikan).
                    self.mini_mode = false;
                    self.show_window(ctx);
                }
                tray::MENU_MINI => {
                    self.toggle_mini(ctx);
                }
                tray::MENU_QUIT => {
                    self.quit_requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                _ => {}
            }
        }
        if left_click {
            // Klik kiri = selalu tampilkan jendela penuh (bukan toggle):
            // maksud user mengklik ikon saat hidden hampir pasti "tampilkan".
            // Ini menghilangkan bug toggle-desync dari arah show.
            // Sembunyikan tetap via X / hotkey Ctrl+Alt+H.
            self.mini_mode = false;
            self.show_window(ctx);
        }
    }

    /// Sinkron info printer terpilih ke menu tray + tooltip.
    /// Hanya memanggil Win32 saat teks berubah (bukan tiap frame).
    fn sync_tray_printer(&mut self) {
        let (short, detail) = if self.use_manual {
            let m = self.manual_name.trim().to_string();
            if m.is_empty() {
                ("belum diisi".to_string(), "(manual: belum diisi)".to_string())
            } else {
                (m.clone(), format!("{m} (manual)"))
            }
        } else if let Some(p) = self.selected_printer() {
            (p.name.clone(), format!("{} [{}]", p.name, p.status_text()))
        } else {
            ("belum pilih".to_string(), "(belum pilih printer)".to_string())
        };
        if detail != self.tray_printer_label {
            self.tray_printer_label = detail.clone();
            if let Some(tray) = self._tray.as_ref() {
                tray.set_printer_info(&short, &detail);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Proses event tray/hotkey DULU sebelum cek close_requested.
        // Kalau dibalik (cek close + return duluan), event tray yang antre
        // di frame yang sama tidak diproses dan window bisa macet hidden.
        self.handle_external_events(ctx);
        self.sync_tray_printer();

        // Sembunyikan ke tray saat klik X (bukan keluar), kecuali via menu Keluar.
        if ctx.input(|i| i.viewport().close_requested()) {
            if self._tray.is_some() && !self.quit_requested {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.hide_window(ctx);
                self.push_log("Window disembunyikan ke tray. Klik ikon tray untuk tampil lagi.".to_string());
                return;
            }
        }

        // Poll tiap ~200ms agar hotkey/tray responsif walau idle.
        ctx.request_repaint_after(std::time::Duration::from_millis(200));

        egui::SidePanel::left("settings_sidebar")
            .resizable(true)
            .default_width(230.0)
            .width_range(190.0..=300.0)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(icons::PRINTER).size(22.0));
                    ui.heading("Printer Action");
                });
                ui.add_space(16.0);
                ui.label(egui::RichText::new("NAVIGASI").small().weak());
                for (page, icon, label) in [
                    (Page::Beranda, icons::HOUSE, "Beranda"),
                    (Page::Pengaturan, icons::GEAR, "Pengaturan"),
                    (Page::Log, icons::LIST_BULLETS, "Log aktivitas"),
                ] {
                    let selected = self.page == page;
                    if ui.selectable_label(selected, format!("{}  {}", icon, label)).clicked() {
                        self.page = page;
                    }
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(icons::PRINTER).size(16.0));
                    ui.strong("Printer");
                    if ui.small_button(icons::ARROWS_CLOCKWISE).clicked() {
                        self.refresh_printers();
                    }
                });
                ui.small(format!("{} terdeteksi", self.printers.len()));
                ui.add_space(6.0);
                if self.printers.is_empty() {
                    ui.label("Tidak ada printer terdeteksi.");
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, p) in self.printers.clone().iter().enumerate() {
                        let selected = !self.use_manual && self.selected_idx == Some(i);
                        let status_icon = if p.is_ready() { icons::CHECK_CIRCLE } else { icons::WARNING_CIRCLE };
                        let response = ui.selectable_label(
                            selected,
                            format!("{}  {}\n     {}", status_icon, p.name, p.status_text()),
                        );
                        if response.clicked() {
                            self.selected_idx = Some(i);
                            self.use_manual = false;
                        }
                        response.on_hover_text(p.debug_line());
                    }
                });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.separator();
                    ui.small("Tombol virtual ESC/P");
                    ui.small(format!("{} {}", icons::TRAY, if self._tray.is_some() { "Berjalan di tray" } else { "Tray tidak tersedia" }));
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.page == Page::Log {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(icons::LIST_BULLETS).size(22.0));
                    ui.heading("Log aktivitas");
                    if ui.button(format!("{} Muat ulang", icons::ARROWS_CLOCKWISE)).clicked() { ctx.request_repaint(); }
                });
                ui.label("Riwayat aksi dan status pengiriman printer.");
                ui.add_space(12.0);
                let log_path = std::env::temp_dir().join("printer-action.log");
                let content = std::fs::read_to_string(&log_path).unwrap_or_else(|_| "Belum ada aktivitas yang tercatat.".to_string());
                let rows: Vec<&str> = content.lines().rev().take(500).collect();
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    for line in rows.iter().rev() {
                        let (icon, kind) = if line.contains("[OK]") {
                            (icons::CHECK_CIRCLE, "ready")
                        } else if line.contains("[GAGAL]") || line.contains("Peringatan") {
                            (icons::WARNING_CIRCLE, "error")
                        } else {
                            (icons::INFO, "busy")
                        };
                        ui.horizontal(|ui| {
                            ui.colored_label(ui::status_color(ui, kind), icon);
                            ui.monospace(*line);
                        });
                    }
                });
                return;
            }
            if self.page == Page::Pengaturan {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(icons::GEAR).size(22.0));
                    ui.heading("Pengaturan");
                });
                ui.label("Preferensi aplikasi dan pintasan keyboard.");
                ui.add_space(16.0);
                ui.add(SectionHeader::new(icons::KEYBOARD, "Hotkey global"));
                ui.checkbox(&mut self.hotkey_enabled, format!("{} Aktifkan hotkey global", icons::KEYBOARD));
                ui.small("Berlaku walau jendela aplikasi tidak sedang aktif.");
                egui::Grid::new("hk_grid_settings").num_columns(2).spacing([18.0, 8.0]).show(ui, |ui| {
                    for (combo, desc) in HotkeyHandle::describe() {
                        let icon = if desc.contains("Maju") {
                            icons::ARROW_UP
                        } else if desc.contains("Mundur") {
                            icons::ARROW_DOWN
                        } else if desc.contains("Feed") {
                            icons::EJECT
                        } else {
                            icons::HOUSE
                        };
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(icons::KEYBOARD).weak());
                            ui.monospace(combo);
                        });
                        ui.label(format!("{}  {}", icon, desc));
                        ui.end_row();
                    }
                });
                ui.separator();
                ui.add(SectionHeader::new(icons::PRINTER, "Pemilihan printer"));
                ui.checkbox(&mut self.use_manual, format!("{} Ketik nama printer manual", icons::NOTE_PENCIL));
                if self.use_manual {
                    ui.text_edit_singleline(&mut self.manual_name);
                    ui.small("Gunakan nama persis seperti yang tercantum di pengaturan printer Windows.");
                }
                ui.separator();
                ui.add(SectionHeader::new(icons::TRAY, "Jendela & tray"));
                ui.label("Tombol X menyembunyikan aplikasi ke tray. Pilih Keluar dari menu tray untuk menutup aplikasi.");
                ui.label(format!("{} Catatan LX-310: Mundur hanya berfungsi pada mode Tractor.", icons::INFO));
                return;
            }
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(icons::PRINTER).size(22.0));
                ui.heading("Printer Action — Dot Matrix");
            });
            ui.label("Tombol virtual maju / mundur kertas (pengganti tombol LF/FF/Load di printer).");
            ui.add_space(ui::theme::SECTION_GAP);

            // ---- Printer ----
            let n_ready = self.printers.iter().filter(|p| p.is_ready()).count();
            ui.add(SectionHeader::new(
                icons::PRINTER,
                format!(
                    "Printer ({} terdeteksi, {} ready)",
                    self.printers.len(),
                    n_ready
                ),
            ));
            ui.horizontal(|ui| {
                ui.label(format!("{} Pilih:", icons::PRINTER));
                if self.printers.is_empty() {
                    ui.colored_label(
                        ui::theme::err(),
                        format!("{} tidak terdeteksi", icons::WARNING_CIRCLE),
                    );
                } else if !self.use_manual {
                    let current = self
                        .selected_printer()
                        .map(|p| format!("{}  [{}]", p.name, p.status_text()))
                        .unwrap_or_else(|| "- pilih -".to_string());
                    egui::ComboBox::from_id_salt("printer_combo")
                        .selected_text(current)
                        .width(340.0)
                        .show_ui(ui, |ui| {
                            for (i, p) in self.printers.clone().iter().enumerate() {
                                let dot = if p.is_ready() { "●" } else { "○" };
                                ui.selectable_value(
                                    &mut self.selected_idx,
                                    Some(i),
                                    format!("{} {}  [{}]", dot, p.name, p.status_text()),
                                );
                            }
                        });
                }
                if ui
                    .button(format!("{} Refresh", icons::ARROWS_CLOCKWISE))
                    .clicked()
                {
                    self.refresh_printers();
                }
            });

            // Kartu ringkasan printer terpilih (nama + port/driver + badge status)
            if let Some(p) = self.selected_printer().cloned() {
                ui.add_space(4.0);
                ui::printer_summary_card(
                    ui,
                    &p.name,
                    &p.detail_line(),
                    badge_kind_of(p.kind()),
                    &p.status_text(),
                    p.jobs,
                );
                if !p.is_ready() {
                    ui.small(format!(
                        "{} {} — tombol tetap bisa diklik, tapi job akan antre / ditahan Windows sampai printer ready.",
                        icons::INFO,
                        p.status_text()
                    ));
                }
            }
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.use_manual, format!("{} Ketik nama manual", icons::NOTE_PENCIL));
                if self.use_manual {
                    ui.text_edit_singleline(&mut self.manual_name);
                }
            });
            if self.use_manual && self.manual_name.trim().is_empty() {
                ui.small("Lihat nama persis di Settings > Bluetooth & devices > Printers.");
            }

            ui.separator();

            // ---- Aksi cepat ----
            ui.add(SectionHeader::new(icons::ARROW_UP, "Aksi cepat"));
            ui.horizontal(|ui| {
                if ui
                    .add(ActionButton::primary(
                        icons::ARROW_UP,
                        "Maju 1 baris",
                        "LF  (Ctrl+Alt+Up)",
                    ))
                    .clicked()
                {
                    self.act_fwd_line();
                }
                if ui
                    .add(ActionButton::primary(
                        icons::ARROW_DOWN,
                        "Mundur 1 baris",
                        "ESC j  (Ctrl+Alt+Down)",
                    ))
                    .clicked()
                {
                    self.act_rev_line();
                }
                if ui
                    .add(ActionButton::primary(
                        icons::EJECT,
                        "Form Feed",
                        "Eject  (Ctrl+Alt+Right)",
                    ))
                    .clicked()
                {
                    self.act_ff();
                }
            });

            ui.add_space(ui::theme::SECTION_GAP);
            ui.add(SectionHeader::new(icons::MINUS, "Micro-feed presisi (mm)"));
            ui.horizontal(|ui| {
                ui.label(format!("{} Jarak:", icons::MINUS));
                ui.add(
                    egui::DragValue::new(&mut self.mm)
                        .range(0.5..=200.0)
                        .speed(0.5)
                        .suffix(" mm"),
                );
                ui.label(format!("= {} step (1/216\")", printer::mm_to_steps(self.mm)));
            });
            ui.horizontal(|ui| {
                if ui
                    .add(ActionButton::mid(
                        icons::ARROW_UP,
                        format!("Maju {:.1} mm", self.mm),
                        "ESC J",
                    ))
                    .clicked()
                {
                    self.act_fwd_mm();
                }
                if ui
                    .add(ActionButton::mid(
                        icons::ARROW_DOWN,
                        format!("Mundur {:.1} mm", self.mm),
                        "ESC j",
                    ))
                    .clicked()
                {
                    self.act_rev_mm();
                }
            });

            ui.add_space(ui::theme::SECTION_GAP);
            ui.add(SectionHeader::new(icons::PLUS, "Multi-baris"));
            ui.horizontal(|ui| {
                ui.label(format!("{} Jumlah:", icons::PLUS));
                ui.add(egui::DragValue::new(&mut self.n_lines).range(1..=200).speed(1));
                if ui.button(format!("{} Maju {} baris", icons::ARROW_UP, self.n_lines)).clicked() {
                    self.act_fwd_n();
                }
                if ui
                    .button(format!("{} Mundur {} baris", icons::ARROW_DOWN, self.n_lines))
                    .clicked()
                {
                    self.act_rev_n();
                }
            });

            ui.separator();

            // ---- Hotkey & tray ----
            ui.add(SectionHeader::new(icons::KEYBOARD, "Hotkey global & tray"));
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.hotkey_enabled, format!("{} Aktifkan hotkey global", icons::KEYBOARD));
                ui.small("berlaku walau window tidak fokus");
            });
            egui::Grid::new("hk_grid").num_columns(2).show(ui, |ui| {
                for (combo, desc) in HotkeyHandle::describe() {
                    ui.monospace(combo);
                    ui.label(desc);
                    ui.end_row();
                }
            });
            ui.small(format!(
                "{} Tray: klik kiri ikon / menu Tampilkan = tampilkan window. Klik kanan = menu Maju/Mundur/FF/Keluar. Tombol X = sembunyi ke tray.",
                icons::TRAY
            ));

            ui.separator();
            ui::status_label(ui, self.last_ok, &self.last_status);
            ui.small("Riwayat pengiriman tersimpan di %TEMP%\\printer-action.log");

            ui.separator();
            ui.small(format!(
                "{} Catatan LX-310: Mundur (ESC j) hanya jalan di mode Tractor (kertas continuous), tidak jalan di mode Friction (kertas lembaran). Itu batasan firmware Epson, bukan bug app.",
                icons::INFO
            ));
        });

        // Widget melayang dirender tiap frame selama mini_mode aktif.
        // Viewport immediate otomatis tertutup saat tidak dipanggil lagi.
        if self.mini_mode {
            self.render_mini_widget(ctx);
        }
    }
}

fn main() {
    // Aplikasi release memakai Windows subsystem tanpa console. Simpan error
    // startup ke file agar kegagalan di PC pengguna tetap bisa didiagnosis.
    let startup_log = std::env::temp_dir().join("printer-action-startup.log");
    let panic_log = startup_log.clone();
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&panic_log)
        {
            let _ = writeln!(file, "PANIC: {info}");
        }
    }));

    use std::io::Write;
    if let Ok(mut file) = std::fs::File::create(&startup_log) {
        let _ = writeln!(file, "Printer Action startup");
        let _ = writeln!(file, "OS: {}", std::env::consts::OS);
        let _ = writeln!(file, "Architecture: {}", std::env::consts::ARCH);
        let _ = writeln!(file, "Executable: {:?}", std::env::current_exe());
    }

    // Cegah peluncuran proses kedua bila instance pertama masih tersembunyi
    // di tray. Handle mutex dipertahankan sampai eframe selesai.
    let _instance_mutex = match acquire_single_instance() {
        Ok(Some(handle)) => handle,
        Ok(None) => {
            // Proses kedua: bangunkan window instance pertama (yang sedang
            // hidden di tray) lalu keluar. Tanpa ini, user merasa "klik
            // exe tidak tampil apa-apa" karena proses kedua langsung exit
            // diam-diam sementara instance pertama tetap hidden.
            wake_existing_instance();
            return;
        }
        Err(error) => {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&startup_log)
            {
                let _ = writeln!(file, "SINGLE INSTANCE ERROR: {error}");
            }
            return;
        }
    };

    const ICON_SIZE: usize = 64;
    let icon = egui::IconData {
        rgba: icon::rgba(ICON_SIZE),
        width: ICON_SIZE as u32,
        height: ICON_SIZE as u32,
    };
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([980.0, 760.0])
            .with_min_inner_size([820.0, 640.0])
            .with_title("Printer Action — Dot Matrix")
            .with_app_id("printer-action-dotmatrix")
            .with_icon(icon),
        ..Default::default()
    };
    let result = eframe::run_native(
        "printer-action",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    );
    if let Err(error) = result {
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&startup_log)
        {
            let _ = writeln!(file, "STARTUP ERROR: {error:?}");
        }
    } else if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&startup_log)
    {
        let _ = writeln!(file, "Application exited normally");
    }
}

#[cfg(target_os = "windows")]
struct InstanceMutex(windows::Win32::Foundation::HANDLE);

#[cfg(target_os = "windows")]
impl Drop for InstanceMutex {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(target_os = "windows")]
fn acquire_single_instance() -> Result<Option<InstanceMutex>, String> {
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;

    let handle = unsafe {
        CreateMutexW(
            None,
            false,
            windows::core::w!("Local\\PrinterAction.DotMatrix.SingleInstance"),
        )
    }
    .map_err(|e| format!("CreateMutexW: {e}"))?;

    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(handle);
        }
        Ok(None)
    } else {
        Ok(Some(InstanceMutex(handle)))
    }
}

#[cfg(target_os = "windows")]
fn wake_existing_instance() {
    // Jalur yang terbukti bekerja (dipakai juga oleh thread tray):
    // Win32 langsung, tanpa tergantung event loop proses pertama.
    if win::win_show() {
        log_startup("WAKE: instance pertama dibangunkan (ShowWindow).");
    } else {
        log_startup("WAKE: HWND instance pertama tidak ketemu.");
    }
}

fn log_startup(msg: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("printer-action-startup.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(file, "{msg}");
    }
}

#[cfg(not(target_os = "windows"))]
fn wake_existing_instance() {}

#[cfg(not(target_os = "windows"))]
fn acquire_single_instance() -> Result<Option<()>, String> {
    Ok(Some(()))
}
