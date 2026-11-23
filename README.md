# Printer Action — Dot Matrix (Tauri v2)

Tombol virtual maju / mundur kertas untuk printer dot-matrix (Epson LX-310 dkk)
via ESC/P RAW di Windows. Rewrite dari versi eframe/egui ke **Tauri v2**:
UI web modern (terang/gelap otomatis), backend tetap Rust.

## Fitur

- **Beranda**: pilih printer (dropdown + status live + auto-tebak LX-310),
  aksi cepat (Maju 1 baris / Mundur 1 baris / Form Feed), micro-feed mm,
  multi-baris, toast status + riwayat di `%TEMP%\printer-action.log`
- **Widget melayang**: jendela mini transparan always-on-top berisi 3 tombol
  instan, bisa drag; toggle via menu tray atau `Ctrl+Alt+M`
- **Tray**: baris info printer terpilih + tooltip live, menu
  Tampilkan / Widget / Maju / Mundur / Feed / Keluar; klik kiri = tampilkan;
  tombol X = sembunyi ke tray (bukan keluar)
- **Hotkey global**: `Ctrl+Alt+Up/Down/Right` aksi kertas,
  `Ctrl+Alt+H` tampil/sembunyi, `Ctrl+Alt+M` widget
- **Single instance**: exe kedua membangunkan window pertama lalu keluar

## Syarat

- Windows 10/11 + **WebView2** (bawaan di Windows baru; installer NSIS
  otomatis menangani bila belum ada)
- Untuk dev: Node.js 20+ dan Rust stable + MSVC build tools

## Menjalankan dev

```powershell
npm install          # sekali saja
npm run tauri dev    # Vite di :1420 + binary debug + hot-reload frontend
```

- Syarat: Node.js 20+, Rust stable + MSVC build tools, WebView2 (bawaan Windows 10/11 baru).
- Compile pertama lama (menit) karena `cargo` mengunduh + mengompilasi dependensi; compile berikutnya cepat (incremental).
- `vite.config.ts` sengaja mengabaikan `src-tauri/**` dari file-watcher — kalau tidak, Vite crash `EBUSY` karena exe hasil compile di-lock Windows saat di-watch.
- Izin frontend (invoke command, dengar event, drag widget) didaftarkan di `src-tauri/capabilities/default.json` dan **tertanam di binary saat compile** — setelah mengubahnya, restart `tauri dev` agar binary ke-build ulang.

## Build release

```powershell
npm run tauri build  # vite build + cargo release + bundler
```

### Letak hasil build

| Jenis | Path | Keterangan |
|---|---|---|
| Portable (exe mentah) | `src-tauri\target\release\printer-action-tauri.exe` | Tanpa installer, langsung jalan; butuh WebView2 terinstal di PC target |
| Installer NSIS | `src-tauri\target\release\bundle\nsis\*.exe` | Setup wizard (pilih bahasa, shortcut, uninstaller) |
| MSI | `src-tauri\target\release\bundle\msi\*.msi` | Installer untuk deployment enterprise/GPO |
| Debug (dev) | `src-tauri\target\debug\printer-action-tauri.exe` | Hasil `tauri dev`; jangan disebar |

Catatan: `bundle.targets` di `src-tauri/tauri.conf.json` = `"all"` (NSIS + MSI + dll). Ubah ke `"nsis"` saja bila hanya butuh satu jenis agar build lebih cepat. Folder `target/` dan `dist/` tidak di-commit (lihat `.gitignore`).

Data runtime: pilihan printer, mm, jumlah baris, dan hotkey tersimpan otomatis di
`%APPDATA%\PrinterAction\settings.json` (selamat dari restart); riwayat aksi di
`%TEMP%\printer-action.log`, log startup/panic di `%TEMP%\printer-action-startup.log`.

Utilitas lain: `python scripts/gen_icons.py` (regenerasi ikon dari `src-tauri`),
`cargo test` di `src-tauri` (unit test ESC/P + klasifikasi status).

## Struktur

```text
src/                  # frontend modular (lihat bawah)
src-tauri/            # backend Rust
  src/printer.rs      # lapisan ESC/P + Win32 (port 1:1, ada unit test)
  src/commands.rs     # Tauri commands (kontrak API)
  src/state.rs        # selection/pengaturan milik backend (headless-safe)
  src/tray.rs         # tray + show/hide window utama & mini
  src/lib.rs          # plugin, hotkey, setup window
FRONTEND.md           # kontrak command/event frontend ↔ backend
```

Frontend (`src/`): `styles/` (tokens, base, layout, components, views, mini),
`ui/` (ikon SVG + factory komponen reusable), `api/` (bridge invoke),
`state/` (store + subscribe), `app/` (shell/sidebar/router), `views/`
(home, settings, log, mini — masing-masing satu file fokus).
Tambah pola UI baru di `ui/components.ts`, jangan tiru markup di views.
