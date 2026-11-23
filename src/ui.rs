//! Reusable UI theme + helpers. WAJIB dipakai semua layar.
//! Aturan: `ai/UI_RULES.md`. Ikon: phosphor saja, DILARANG emoji/emoticon.
//!
//! Contoh:
//! ```ignore
//! use crate::ui::{theme, ActionButton, SectionHeader};
//! ui.add(SectionHeader::new(icons::PRINTER, "Printer"));
//! if ui.add(ActionButton::primary(icons::ARROW_UP, "Maju 1 baris", "LF")).clicked() { ... }
//! ```
//!
//! Catatan: riwayat/log TIDAK ditampilkan di UI (keputusan produk).
//! Pengiriman dicatat ke file %TEMP%\printer-action.log via `App::push_log`.

use eframe::egui;

/// Kumpulan glyph ikon phosphor yang BOLEH dipakai di app ini.
/// Jangan pakai emoji (lihat `ai/UI_RULES.md` larangan).
pub mod icons {
    pub use egui_phosphor::regular::{
        ARROW_DOWN, ARROW_UP, ARROWS_CLOCKWISE, CHECK_CIRCLE, EJECT_SIMPLE as EJECT,
        EYE, GEAR, HOUSE, INFO, KEYBOARD, LIST_BULLETS, MINUS, PLUS, PRINTER, TRAY, WARNING_CIRCLE,
    };
}

/// Palet + ukuran konsisten.
pub mod theme {
    use eframe::egui;

    pub const BTN_BIG: [f32; 2] = [168.0, 52.0];
    pub const BTN_MID: [f32; 2] = [168.0, 42.0];
    pub const SECTION_GAP: f32 = 8.0;

    // Varian LIGHT (latar terang) — teks gelap di atas latar terang.
    pub fn ok() -> egui::Color32 {
        egui::Color32::from_rgb(22, 101, 52)
    }
    pub fn err() -> egui::Color32 {
        egui::Color32::from_rgb(153, 27, 27)
    }
    pub fn warn() -> egui::Color32 {
        egui::Color32::from_rgb(146, 64, 14)
    }
    pub fn busy() -> egui::Color32 {
        egui::Color32::from_rgb(30, 64, 175)
    }
    pub fn offline() -> egui::Color32 {
        egui::Color32::from_rgb(75, 85, 99)
    }
    #[allow(dead_code)]
    pub fn muted() -> egui::Color32 {
        egui::Color32::GRAY
    }
}

/// Campur dua warna: `t = 0.0` -> `a`, `t = 1.0` -> `b`.
pub fn blend(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    egui::Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Warna status yang aman di light MAUPUN dark mode.
/// `kind`: "ready" | "busy" | "paused" | "offline" | "paper" | "error".
pub fn status_color(ui: &egui::Ui, kind: &str) -> egui::Color32 {
    let dark = ui.visuals().dark_mode;
    match kind {
        "ready" => {
            if dark {
                egui::Color32::from_rgb(74, 222, 128) // hijau terang
            } else {
                theme::ok()
            }
        }
        "busy" => {
            if dark {
                egui::Color32::from_rgb(96, 165, 250) // biru terang
            } else {
                theme::busy()
            }
        }
        "paused" | "paper" => {
            if dark {
                egui::Color32::from_rgb(251, 191, 36) // kuning terang
            } else {
                theme::warn()
            }
        }
        "offline" => {
            if dark {
                egui::Color32::from_rgb(156, 163, 175) // abu terang
            } else {
                theme::offline()
            }
        }
        _ => {
            if dark {
                egui::Color32::from_rgb(248, 113, 113) // merah terang
            } else {
                theme::err()
            }
        }
    }
}

/// Frame kartu printer yang otomatis kontras di light & dark mode.
/// Tidak boleh ada warna hardcoded terang di sini.
pub fn printer_card_frame(ui: &egui::Ui, selected: bool) -> egui::Frame {
    let v = ui.visuals();
    let base = v.faint_bg_color;
    let accent = v.selection.bg_fill;
    let fill = if selected {
        blend(base, accent, 0.20)
    } else {
        base
    };
    let stroke = if selected {
        egui::Stroke::new(1.5_f32, accent)
    } else {
        v.widgets.noninteractive.bg_stroke
    };
    egui::Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .inner_margin(egui::Margin::symmetric(8, 6))
        .corner_radius(6)
}

/// Header seksi: `[ikon] JUDUL` + garis tipis. Pakai untuk setiap blok.
pub struct SectionHeader {
    icon: &'static str,
    title: String,
}

impl SectionHeader {
    pub fn new(icon: &'static str, title: impl Into<String>) -> Self {
        Self {
            icon,
            title: title.into(),
        }
    }
}

impl egui::Widget for SectionHeader {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(self.icon).size(16.0));
            ui.strong(self.title);
        })
        .response
    }
}

/// Tombol aksi besar dua baris: baris-1 `[ikon] label`, baris-2 `hint` kecil.
pub struct ActionButton {
    icon: &'static str,
    label: String,
    hint: String,
    size: [f32; 2],
    enabled: bool,
}

impl ActionButton {
    pub fn primary(icon: &'static str, label: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            icon: icon,
            label: label.into(),
            hint: hint.into(),
            size: theme::BTN_BIG,
            enabled: true,
        }
    }
    pub fn mid(icon: &'static str, label: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            icon: icon,
            label: label.into(),
            hint: hint.into(),
            size: theme::BTN_MID,
            enabled: true,
        }
    }
    #[allow(dead_code)]
    pub fn enabled(mut self, v: bool) -> Self {
        self.enabled = v;
        self
    }
}

impl egui::Widget for ActionButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let text = format!("{} {}\n{}", self.icon, self.label, self.hint);
        ui.add_enabled(
            self.enabled,
            egui::Button::new(text).min_size(self.size.into()),
        )
    }
}

/// Label status OK/GAGAL dengan ikon phosphor (bukan emoji).
/// Warna otomatis menyesuaikan light/dark mode.
pub fn status_label(ui: &mut egui::Ui, ok: bool, text: &str) {
    let (icon, kind) = if ok {
        (icons::CHECK_CIRCLE, "ready")
    } else {
        (icons::WARNING_CIRCLE, "error")
    };
    let col = status_color(ui, kind);
    ui.colored_label(col, format!("{} Status: {}", icon, text));
}

/// Titik status + label badge untuk satu printer.
/// `kind`: "ready" | "busy" | "paused" | "offline" | "paper" | "error".
/// Contoh: `printer_badge(ui, "ready", "READY")`.
pub fn printer_badge(ui: &mut egui::Ui, kind: &str, text: &str) {
    let icon = match kind {
        "ready" => icons::CHECK_CIRCLE,
        "busy" => icons::PRINTER,
        "paused" => icons::EYE,
        _ => icons::WARNING_CIRCLE,
    };
    let col = status_color(ui, kind);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(egui::RichText::new("●").color(col).size(12.0));
        ui.label(
            egui::RichText::new(format!("{} {}", icon, text))
                .color(col)
                .strong(),
        );
    });
}

/// Kartu ringkasan printer terpilih: ikon besar + nama + baris detail + badge.
/// Pakai `printer_card_frame` agar kontras aman di light & dark mode.
pub fn printer_summary_card(
    ui: &mut egui::Ui,
    name: &str,
    detail: &str,
    badge_kind: &str,
    badge_text: &str,
    jobs: u32,
) {
    printer_card_frame(ui, true).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(icons::PRINTER)
                    .size(28.0)
                    .color(ui.visuals().strong_text_color()),
            );
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.strong(name);
                    if jobs > 0 {
                        ui.small(format!("(antrean {})", jobs));
                    }
                });
                ui.small(detail);
                printer_badge(ui, badge_kind, badge_text);
            });
        });
    });
}

/// Daftarkan font ikon phosphor ke ctx. WAJIB dipanggil sekali saat startup.
pub fn install_phosphor(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);
}
