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

## Perintah

```powershell
npm install          # sekali saja
npm run tauri dev    # dev + hot-reload
npm run tauri build  # release + installer (MSI + NSIS di src-tauri/target/release/bundle)
```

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
