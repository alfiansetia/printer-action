# UI RULES (konsistensi tampilan)

## 1. Bahasa & nada

- Bahasa Indonesia, ringkas, teknis. Contoh: "Maju 1 baris", bukan "Majukan kertas ke depan ya".
- Satuan: `mm`, `baris`, `step (1/216")`. Hex uppercase spasi: `1B 6A 24`.

## 2. Ikon: phosphor SAJA, DILARANG emoji

Izin impor hanya dari `crate::ui::icons` (re-export `egui_phosphor::regular`):

```
PRINTER, ARROW_UP, ARROW_DOWN, ARROWS_CLOCKWISE, EJECT,
KEYBOARD, TRAY, CHECK_CIRCLE, WARNING_CIRCLE, INFO, PLUS, MINUS, EYE,
HOUSE, GEAR, LIST_BULLETS, NOTE_PENCIL
```
Ikon seksi printer: `PRINTER` (judul+kartu), `ARROWS_CLOCKWISE` (Refresh),
`EYE` (lihat semua), `INFO` (peringatan tidak-ready). Badge: `CHECK_CIRCLE` (ready),
`PRINTER` (sibuk), `EYE` (paused), `WARNING_CIRCLE` (offline/paper/error).
Titik `●/○` adalah glyph teks biasa (bukan emoji) untuk aksen daftar.

DILARANG keras di `src/` maupun `README`: emoji apapun
(contoh terlarang: 🖨️ ✅ ❌ ⚠️ 🔄 💡 ▲▼⏩⏪ sebagai emoji — simbol teks `▲▼` di dalam
label phosphor masih boleh karena dirender sebagai teks, tapi prioritas pakai glyph phosphor).

- Header tiap seksi: `SectionHeader::new(icons::X, "Judul")`.
- Status: JANGAN tulis emoji manual — pakai `ui::status_label(ok, teks)` (otomatis pilih CHECK_CIRCLE / WARNING_CIRCLE + warna theme).
- Riwayat pengiriman tampil di halaman Log dan tetap ditulis ke file via `App::push_log` (`%TEMP%\printer-action.log`), prefix `[OK]` / `[GAGAL]`, JANGAN emoji.

## 3. Struktur layar

1. Sidebar kiri: navigasi Beranda, Pengaturan, Log aktivitas; daftar printer yang dapat dipilih; tombol refresh; dan status tray.
2. Panel kanan Beranda: judul/subjudul, ringkasan printer terpilih, aksi cepat, micro-feed, multi-baris, status terakhir, dan catatan LX-310.
3. Panel kanan Pengaturan: hotkey, pemilihan printer manual, dan perilaku tray.
4. Panel kanan Log aktivitas: baca `%TEMP%\printer-action.log`; tampilkan paling banyak 500 baris terbaru.

Badge status printer: `printer_badge` ("ready"=CHECK_CIRCLE hijau, "busy"=PRINTER biru,
"paused"/"paper"=EYE/WARNING_CIRCLE oranye, "offline"=WARNING_CIRCLE abu, "error"=WARNING_CIRCLE merah).
Titik `●/○` = glyph teks biasa (bukan emoji). Kartu "Lihat semua" wajib menampilkan
`detail_line()` + `debug_line()` (`S=.. A=..`) agar status mentah bisa diverifikasi.

## 4. Style baku (`crate::ui::theme`)

- `BTN_BIG = [168, 52]`, `BTN_MID = [168, 42]`. Jangan hardcode ukuran lain.
- `SECTION_GAP = 8.0` antar blok.
- **DILARANG hardcode warna latar terang** (mis. `Color32::from_rgb(248,250,252)`,
  `Color32::WHITE`, `from_rgb(239,246,255)`). Itu penyebab kartu "putih" dengan teks
  terang di dark mode. Pakai:
  - `ui::printer_card_frame(ui, selected)` untuk kartu/baris printer (fill dari
    `visuals.faint_bg_color`, aksen dari `visuals.selection.bg_fill`).
  - `ui::status_color(ui, kind)` untuk warna status (varian light & dark otomatis).
  - `ui::blend(a, b, t)` bila perlu turunan warna.
  - Warna teks selalu dari `visuals` (`strong_text_color()`, `weak_text_color()`, default).
- App mengikuti tema Windows: `ctx.set_theme(ThemePreference::System)` di `App::new`.
  Jangan paksa `set_visuals` light/dark.
- `theme::ok()/err()/warn()/busy()/offline()` hanya varian LIGHT; jangan dipakai
  langsung di widget — bungkus lewat `status_color(ui, kind)`.
- Tombol aksi: SELALU `ActionButton::primary(mid)` dengan `(ikon, label, hint)`. Hint baris-2 = perintah ESC/P atau combo hotkey.
- Riwayat: TIDAK ada panel log di UI. Pakai `App::push_log` (append ke `%TEMP%\printer-action.log`).

## 5. Reusable wajib

| Butuh | Pakai | Jangan |
|---|---|---|
| Tombol maju/mundur/FF | `ActionButton` | `Button::new` mentah |
| Judul blok | `SectionHeader` | `heading`/`strong` manual |
| Status kirim | `status_label` | `colored_label` manual |
| Badge status printer | `printer_badge` | label berwarna manual |
| Kartu printer terpilih | `printer_summary_card` | susun Frame manual |
| Kartu/baris daftar printer | `printer_card_frame(ui, selected)` | `Frame::group` + fill hardcoded |
| Warna status/badge/dot | `status_color(ui, kind)` | `theme::ok()` langsung |
| Turunan warna | `blend(a, b, t)` | hitung manual |
| Riwayat / log | `App::push_log` (file) | panel log di UI |
| Kirim printer | `printer::send_raw` + `printer::cmd_*` | `raw_printer::` langsung |
| List printer + status | `printer::list_printers_detailed` | `EnumPrintersW` langsung |

## 6. Contoh pola tombol yang benar

```rust
use crate::ui::{icons, ActionButton, SectionHeader};
ui.add(SectionHeader::new(icons::ARROW_UP, "Aksi cepat"));
if ui.add(ActionButton::primary(icons::ARROW_UP, "Maju 1 baris", "LF  (Ctrl+Alt+Up)")).clicked() {
    self.act_fwd_line();
}
```

## 7. Checklist review AI

- [ ] Tidak ada emoji di diff? (`grep` karakter non-ASCII selain `— → ≤`? ikon phosphor adalah glyph font, bukan emoji di source)
- [ ] Semua tombol lewat `ActionButton`?
- [ ] Urutan seksi sesuai §3?
- [ ] Hint tombol mencantumkan ESC/P atau hotkey?
- [ ] Halaman Log membaca file yang sama dengan `App::push_log`?
- [ ] Tidak ada warna latar hardcoded terang (cek `from_rgb(` di luar `ui.rs`)?
- [ ] Kartu printer pakai `printer_card_frame`, warna status pakai `status_color`?
- [ ] `cargo check` lolos?
