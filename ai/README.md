# AI Rules — Printer Action

Folder ini adalah **sumber kebenaran** untuk semua AI / kontributor yang menyentuh repo ini.
Baca berurutan sebelum coding:

1. `STACK.md` — stack yang dikunci + versi + perintah build.
2. `UI_RULES.md` — aturan konsistensi tampilan (wajib).
3. `REUSABLE.md` — katalog fungsi/style reusable (pakai ini, jangan bikin duplikat).
4. `HOTKEY_TRAY.md` — kontrak hotkey + tray (ID stabil).

## Cara pakai untuk AI

- Sebelum edit `src/`, baca minimal `STACK.md` + `UI_RULES.md`.
- Semua teks UI: Bahasa Indonesia, tanpa emoji (ikon phosphor saja).
- Semua pengiriman printer WAJIB lewat `crate::printer::send_raw`.
- Semua tombol aksi WAJIB pakai `crate::ui::ActionButton` + `SectionHeader`.
- Perubahan ID hotkey/menu tray = breaking change, harus update `HOTKEY_TRAY.md` + `README.md`.
- Setelah ubah Rust: jalankan `cargo check` dan `cargo build`. Jangan jalankan `.exe` GUI langsung (blocking).
- Update `README.md` bilaambah tombol / hotkey / perilaku tray.
