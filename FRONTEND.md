# Kontrak Frontend ↔ Backend (Tauri)

Satu-satunya permukaan API adalah **Tauri commands** + **events** di bawah.
Frontend tidak boleh mengakses printer/OS langsung — semua lewat bridge
`src/api/backend.ts`.

## Commands (Rust `src-tauri/src/commands.rs`)

| Command | Args | Return | Keterangan |
|---|---|---|---|
| `list_printers` | — | `PrinterDto[]` | EnumPrinters level 2 + refresh angka live |
| `get_ui_state` | — | `UiState` | selection, mm, nLines, hotkeyEnabled, hotkeys, miniVisible, miniScale |
| `set_selection` | `kind: "named"\|"manual"\|"none"`, `name: string` | `UiState` | sekaligus refresh tray |
| `set_mm` | `mm: number` | — | clamp 0.5–200 |
| `set_n_lines` | `n: number` | — | clamp 1–200 |
| `set_hotkey_enabled` | `enabled: boolean` | — | gate hotkey global |
| `set_mini_scale` | `scale: number` | `number` (clamp 0.6–1.6) | skala widget: simpan + resize window + emit `mini-scale` |
| `paper` | `action: PaperAction` | `PaperResult` | pakai selection backend (headless-safe); ditolak bila printer tak READY |
| `auto_select` | — | `UiState` | pilih otomatis sekali (dot-matrix → default → pertama) |
| `get_log` | — | `string` | 500 baris terakhir, urutan lama→baru |
| `clear_log` | — | `string` | kosongkan file + tulis penanda; pesan hasil |
| `show_main` | — | — | tampilkan jendela penuh (mini tidak diubah) |
| `set_mini` | `visible: boolean` | — | tampil/sembunyi widget + emit `mini-changed` |

`PaperAction = fwd_line | rev_line | ff | rev_ff | fwd_mm | rev_mm | fwd_n | rev_n`
(`rev_ff` = Feed mundur 1 halaman ≈ 66× `ESC j 36`, tandingan `FF` maju.)

`PrinterDto`: `name, port, driver, statusText, detailLine, debugLine,
jobs, kind (ready|busy|paused|offline|paper|error), isReady, isDefault`
(camelCase — serde `rename_all`).

`Selection` (Rust externally tagged): `{ named: string } | { manual: string } | "none"`.
Helper `selKind()` / `selName()` / `canPrintTarget()` di `backend.ts`
(false bila belum pilih / printer tak READY — kunci tombol di semua UI).

## Events (backend → frontend)

| Event | Payload | Keterangan |
|---|---|---|
| `paper-done` | `PaperResult { ok, message, bytes, hex }` | emit setiap aksi kertas (tombol/tray/hotkey) |
| `mini-changed` | `boolean` | visibilitas widget berubah |
| `mini-scale` | `number` | skala widget berubah (Pengaturan → widget menerapkan zoom live) |

## Aturan tambah command baru

1. Tambah `#[tauri::command]` di `commands.rs` + daftarkan di `generate_handler!` (`lib.rs`).
2. Tambah wrapper + tipe di `src/api/backend.ts`.
3. Update tabel di file ini.
