# HOTKEY + TRAY (kontrak stabil)

## Hotkey global (aktif walau window tidak fokus)

| Combo | Aksi | Catatan |
|---|---|---|
| `Ctrl+Alt+Up` | Maju 1 baris (LF) | via `HotkeyAction::ForwardLine` |
| `Ctrl+Alt+Down` | Mundur 1 baris (ESC j 36) | `HotkeyAction::ReverseLine` |
| `Ctrl+Alt+Right` | Eject 1 halaman (FF) | sekali tekan = 1x kirim (tahan = diabaikan, anti-bablas) |
| `Ctrl+Alt+Left` | Mundur N baris | ikut setting Multi-baris; revers halaman-penuh dihapus (copot di tractor) |
| `Ctrl+Alt+H` | Tampil / sembunyi window utama | `HotkeyAction::ToggleWindow` |
| `Ctrl+Alt+M` | Widget melayang / jendela penuh | `HotkeyAction::ToggleMini` |

- Implementasi: `src/hotkeys.rs` (`global-hotkey 0.6` + `winit`).
- Daftarkan sekali di `App::new` via `HotkeyHandle::register()`. Simpan handle di App (drop = hotkey mati).
- Poll tiap frame di `handle_external_events()` + `ctx.request_repaint_after(200ms)`.
- Checkbox "Aktifkan hotkey global" hanya mengatur apakah `poll()` diproses, tidak unregister OS.
- Jika register gagal (hak akses / konflik), app tetap jalan, log: "Peringatan: global hotkey tidak aktif di sesi ini."
- JANGAN ganti combo tanpa update: file ini + grid UI (`HotkeyHandle::describe`) + hint tombol + README.

## Tray icon

- Implementasi: `src/tray.rs` (`tray-icon 0.19` + `winit`). Ikon 32x32 prosedural (tanpa file).
- Menu kanan (ID stabil — JANGAN rename):

| ID | Label | Efek |
|---|---|---|
| `tray_printer` | Printer: ... (info, disabled) | teks + tooltip diupdate otomatis ikut printer terpilih via `set_printer_info()` |
| `tray_show` | Tampilkan window | selalu tampilkan jendela penuh (matikan mini): Win32 `ShowWindow` **langsung dari thread tray** (tidak nunggu update) + sinkron `ViewportCommand` saat update jalan |
| `tray_mini` | Widget melayang | toggle `mini_mode`: mini ON = utama hidden + widget tampil; mini OFF = widget tutup + utama tampil |
| `tray_fwd` | Maju 1 baris (LF) | sama dengan tombol GUI |
| `tray_rev` | Mundur 1 baris (ESC j) | sama dengan tombol GUI |
| `tray_ff` | Form Feed (FF) | sama dengan tombol GUI |
| `tray_quit` | Keluar | `process::exit(0)` langsung dari thread tray (tidak tergantung repaint) |

- Klik kiri ikon = sama dengan `tray_show` (selalu tampilkan, bukan toggle — anti-desync).
- Klik `X` window = sembunyi ke tray (`CancelClose` + `Visible(false)` + Win32 `ShowWindow(SW_HIDE)`), BUKAN keluar. Keluar hanya via `tray_quit`.
- Jika tray tidak didukung OS (build gagal), app tetap jalan tanpa tray; `X` kembali menutup app normal.
- Tooltip: `Printer Action — Dot Matrix`.
