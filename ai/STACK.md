# STACK (dikunci)

Target: **Windows 10/11 x86_64**, aplikasi desktop GUI satu exe.

| Lapisan | Crate + versi | Kegunaan |
|---|---|---|
| GUI | `eframe 0.32` + `egui 0.32` | Window + widget. `NativeOptions.viewport` ukuran awal 620x800, min 560x680, app_id `printer-action-dotmatrix` |
| Ikon | `egui-phosphor 0.10` (Regular) | SATU-SATUNYA sumber ikon. Dilarang emoji/kaomoji. Init wajib `ui::install_phosphor(&ctx)` sekali di `App::new`. Cocok dengan egui 0.32 (0.7/0.9/0.14 mismatch) |
| Cetak RAW | `raw-printer 0.1` | `write_to_device(nama, bytes, Some(doc))` — datatype RAW |
| Enum printer | `windows 0.58` (`Win32_Graphics_Printing`, `Win32_Graphics_Gdi`, `Win32_Security`, `Win32_Foundation`) | `EnumPrintersW` **level 2** (Status/cJobs/Port/Driver) + `GetPrinterW` segar + `GetDefaultPrinterW`. Gdi+Security wajib: `PRINTER_INFO_2W` di-gate di balik keduanya. Jangan upgrade ke 0.6x tanpa uji |
| Tray | `tray-icon 0.19` | Ikon tray + menu kanan. Ikon digambar prosedural di `tray.rs` (tanpa file eksternal) |
| Hotkey | `global-hotkey 0.6` | Hotkey OS-level. Poll tiap frame via `GlobalHotKeyEvent::receiver().try_recv()` |
| Event loop glue | `winit 0.30` | Dibutuhkan implisit oleh eframe/tray/hotkey |

Edisi Rust: `2021`. Profil release: `opt-level=2`, `strip=true`.
Tanpa console di release via atribut `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` di `src/main.rs`.

## Perintah standar

```powershell
cargo check        # validasi cepat (wajib tiap edit)
cargo build        # debug exe -> target/debug/printer-action.exe
cargo build --release  # exe final -> target/release/printer-action.exe
cargo test        # unit test printer.rs (mm, chunking, klasifikasi status + WORK_OFFLINE)
cargo run --example dump_printers  # probe status mentah tiap printer (S=/A=/jobs/kind)
cargo run         # JANGAN di sesi AI/otomatis (GUI blocking). Untuk manusia saja.
```

## Aturan versi

- Jangan naikkan major eframe/egui/windows/tray/global-hotkey/egui-phosphor tanpa persetujuan manusia.
- Tambah crate baru: daftarkan di sini + alasan + update README.
- `Cargo.lock` ikut commit agar build reproducible.
