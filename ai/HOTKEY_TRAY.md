# HOTKEY + TRAY (kontrak stabil)

## Hotkey global (aktif walau window tidak fokus)

| Combo | Aksi | Catatan |
|---|---|---|
| `Ctrl+Alt+Up` | Maju 1 baris (LF) | via `HotkeyAction::ForwardLine` |
| `Ctrl+Alt+Down` | Mundur 1 baris (ESC j 36) | `HotkeyAction::ReverseLine` |
| `Ctrl+Alt+Right` | Form Feed (FF) | `HotkeyAction::FormFeed` |
| `Ctrl+Alt+H` | Tampil / sembunyi window | `HotkeyAction::ToggleWindow` |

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
| `tray_show` | Tampilkan / Sembunyikan | toggle `ViewportCommand::Visible` + `Focus` |
| `tray_fwd` | Maju 1 baris (LF) | sama dengan tombol GUI |
| `tray_rev` | Mundur 1 baris (ESC j) | sama dengan tombol GUI |
| `tray_ff` | Form Feed (FF) | sama dengan tombol GUI |
| `tray_quit` | Keluar | `ViewportCommand::Close` (keluar beneran) |

- Klik kiri ikon = sama dengan `tray_show`.
- Klik `X` window = sembunyi ke tray (`CancelClose` + `Visible(false)`), BUKAN keluar. Keluar hanya via `tray_quit`.
- Jika tray tidak didukung OS (build gagal), app tetap jalan tanpa tray; `X` kembali menutup app normal.
- Tooltip: `Printer Action — Dot Matrix`.
