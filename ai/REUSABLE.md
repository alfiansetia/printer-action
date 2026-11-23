# REUSABLE — katalog fungsi & style

Jangan duplikasi. Import dari sini.

## `src/printer.rs` — logika ESC/P + Windows

```rust
use crate::printer;
printer::mm_to_steps(5.0)            // f32 mm -> u32 step
printer::build_forward_mm(5.0)      // Vec<u8>  ESC J n ...
printer::build_reverse_mm(5.0)      // Vec<u8>  ESC j n ...
printer::cmd_line_feed()            // vec![0x0A]
printer::cmd_forward_lines(n)       // N x LF, clamp 1..=500
printer::cmd_reverse_line()         // vec![1B 6A 24]
printer::cmd_reverse_lines(n)       // N x ESC j 36
printer::cmd_form_feed()            // vec![0x0C]
printer::hex_dump(&bytes)           // "1B 6A 24"
// --- daftar printer + status (UI baru, WAJIB pakai ini) ---
printer::list_printers_detailed()   // Vec<PrinterInfo> sort A-Z (level 2, fallback level 1)
printer::list_printers()            // Vec<String> nama saja (kompat lama)
printer::guess_dotmatrix(&infos)    // Option<usize> (lx-310/lx-300/epson/l310)
printer::classify_status(raw)       // PrinterKind dari Status saja (murni)
printer::classify_overall(status, attributes) // PrinterKind final (WORK_OFFLINE diutamakan)
printer::send_raw(&name, &bytes, "doc-name") // Result<usize, String>
printer::STEPS_PER_LINE // 36
// PrinterInfo: { name, port, driver, status, attributes, jobs, is_default }
//   .kind() -> PrinterKind::{Ready,Busy,Paused,Offline,PaperOut,Error}
//   .is_ready() -> bool, .status_text() -> "READY" / "OFFLINE" / "SIBUK (1024)"
//   .detail_line() -> "USB001  •  driver  •  antrean N  •  Default"
//   .debug_line()  -> "S=0 A=1024 • antrean 0"  (untuk verifikasi status)
// PrinterKind::label() -> "READY"|"SIBUK"|"PAUSED"|"OFFLINE"|"KERTAS HABIS"|"ERROR"
// status_bits::OFFLINE/ERROR/PAPER_OUT/... = nilai SDK Win32 (PRINTER_STATUS_*)
// attr_bits::WORK_OFFLINE (1024) = PRINTER_ATTRIBUTE_WORK_OFFLINE
```

### Kenapa printer offline bisa terbaca READY (kasus Epson L120)

`EnumPrintersW` sering melaporkan `Status = 0` untuk printer yang dimatikan/kabel
lepas. Penanda sebenarnya ada di `Attributes & PRINTER_ATTRIBUTE_WORK_OFFLINE (1024)`.
Karena itu:

1. `list_printers_detailed()` **menyegarkan** angka tiap printer lewat
   `OpenPrinterW` + `GetPrinterW` level 2 (`fresh_numbers`), bukan hanya EnumPrinters.
2. `classify_overall()` mengecek `WORK_OFFLINE` **sebelum** `Status`.
3. Kartu "Lihat semua printer" menampilkan `debug_line()` (`S=.. A=..`) agar bisa
   dibuktikan: `A=1024` = offline walaupun `S=0`.

JANGAN menghapus pengecekan `WORK_OFFLINE` — itu regresi yang membuat L120 tampak READY.

### Alat verifikasi status

```powershell
cargo run --example dump_printers
```

Output: `nama  S=<Status> A=<Attributes> jobs=<n> port=<port> kind=<Kind> [<status_text>]`.
Contoh nyata (Epson L120 USB dimatikan): `S=0 A=3648 jobs=0 ... kind=Offline`
karena `3648 & 1024 != 0`. Printer PDF normal: `A=576` (tanpa bit 1024) → Ready.
Pakai alat ini untuk membuktikan bug status sebelum mengubah logika.
```

Konstanta: `LF=0x0A`, `FF=0x0C`, `ESC=0x1B`, `STEPS_PER_LINE=36`.

## `src/ui.rs` — theme + widget

```rust
use crate::ui::{icons, theme, ActionButton, SectionHeader, status_label};
ui::install_phosphor(&ctx);                       // sekali di App::new
ui.add(SectionHeader::new(icons::PRINTER, "Printer"));
ui.add(ActionButton::primary(icons::ARROW_UP, "Maju 1 baris", "LF"));
ui.add(ActionButton::mid(icons::ARROW_DOWN, "Mundur 5.0 mm", "ESC j"));
ui::status_label(ui, ok: bool, "teks status");
// --- tema (WAJIB, jangan hardcode warna) ---
ui::printer_card_frame(ui, selected: bool) -> egui::Frame  // kartu printer
ui::status_color(ui, kind: &str) -> Color32                // "ready"|"busy"|"paused"|"offline"|"paper"|"error"
ui::blend(a, b, t)                                         // campur warna
ui.visuals().strong_text_color() / weak_text_color()       // warna teks
theme::BTN_BIG / BTN_MID / SECTION_GAP
```

TIDAK ADA `log_panel`: log hanya ke file via `App::push_log` (append `%TEMP%\printer-action.log`).

### Aturan kontras (light & dark)

- `theme::ok()/err()/warn()/busy()/offline()` = varian **light saja**. Jangan pakai
  langsung untuk widget; pakai `status_color(ui, kind)`.
- `printer_card_frame` mengambil fill dari `visuals.faint_bg_color` dan aksen dari
  `visuals.selection.bg_fill`, jadi aman di dua mode.
- App memanggil `ctx.set_theme(ThemePreference::System)` agar ikut Windows.
- Jangan pernah `Color32::WHITE` / `from_rgb(248,250,252)` sebagai latar kartu.

Ikon tersedia: `PRINTER ARROW_UP ARROW_DOWN ARROWS_CLOCKWISE EJECT KEYBOARD TRAY CHECK_CIRCLE WARNING_CIRCLE INFO PLUS MINUS EYE`

## `src/ui.rs` — lanjutan (khusus printer)

```rust
ui::printer_badge(ui, kind, text)
// kind: "ready"|"busy"|"paused"|"offline"|"paper"|"error"
// contoh: ui::printer_badge(ui, "ready", "READY")
ui::printer_summary_card(ui, name, detail, badge_kind, badge_text, jobs)
// kartu grup: ikon 28px + nama strong + "(antrean N)" + detail kecil + badge
// detail: pakai info.detail_line() ("USB001  •  EPSON LX-310 ESC/P  •  antrean 2  •  Default")
```
Mapping wajib di `main.rs`: `badge_kind_of(PrinterKind) -> "ready"|"busy"|"paused"|"offline"|"paper"|"error"`.

## `src/hotkeys.rs` — global hotkey

```rust
let (hk, _tx) = HotkeyHandle::register()?;  // simpan hk di App agar hidup
for act in hk.poll() { match act {
  HotkeyAction::ForwardLine => ...,
  HotkeyAction::ReverseLine => ...,
  HotkeyAction::FormFeed => ...,
  HotkeyAction::ToggleWindow => ...,
}}
HotkeyHandle::describe() // Vec<(&str combo, &str desc)> untuk grid UI
```

## `src/tray.rs` — tray icon

```rust
let tray = tray::AppTray::build()?; // simpan di App agar hidup
let (menus, left_click) = tray::AppTray::poll();
match id.as_str() {
  tray::MENU_SHOW | tray::MENU_FWD | tray::MENU_REV | tray::MENU_FF | tray::MENU_QUIT => ...
}
```

ID menu stabil: `tray_show tray_fwd tray_rev tray_ff tray_quit` (lihat `HOTKEY_TRAY.md`).

## Pola `App::do_send` baku

```rust
fn do_send(&mut self, bytes: Vec<u8>, label: &str) {
    match printer::send_raw(&self.printer_name(), &bytes, &format!("PrinterAction-{label}")) {
        Ok(n) => { self.last_ok = true; /* + push_log "[OK] {label} -> [hex] (n byte)" */ }
        Err(e) => { self.last_ok = false; /* + push_log "[GAGAL] ..." + tips */ }
    }
}
```

Unit test: `cargo test` mencakup `mm_to_steps` + chunking 255.
