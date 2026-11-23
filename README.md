# Printer Action — Tombol Virtual Dot-Matrix (Rust + Windows)

Aplikasi GUI kecil pengganti **tombol fisik LF / FF / Load-Eject** di printer dot-matrix
contoh **Epson LX-310, LX-300+, FX-890, LQ-2190**, dll.
Tinggal klik — atau tekan hotkey — kertas maju / mundur tanpa menyentuh printer.

Stack: **Rust + egui/eframe**, ikon **Phosphor** (tanpa emoticon),
kirim perintah **RAW ESC/P** langsung ke spooler Windows
(`OpenPrinter` + `WritePrinter` datatype `RAW` via `raw-printer`),
plus **global hotkey** dan **tray icon**.

## 1. Fitur

- Dropdown printer (auto-detect, auto-pilih Epson/LX) + mode ketik manual + Refresh.
- Tombol aksi: Maju 1 baris (LF), Mundur 1 baris (ESC j), Form Feed (FF),
  Micro-feed presisi mm (ESC J / ESC j berlapis), Multi-baris 1–200.
- **Global hotkey** (jalan walau window tidak fokus, bisa on/off dari UI).
- **Tray icon**: klik kiri = tampilkan window, klik kanan = menu Maju/Mundur/FF/Keluar.
  Tombol `X` = sembunyi ke tray (bukan keluar).
- Ikon Phosphor di semua tombol/label status. Tidak ada emoji.
- UI bergaya Settings dengan navigasi dan daftar printer di sidebar kiri, serta halaman Beranda, Pengaturan, dan Log aktivitas.
- Riwayat pengiriman tampil di halaman Log dan tetap ditulis ke `%TEMP%\printer-action.log` (append, ada timestamp Unix).
- Status printer live + badge (READY/SIBUK/PAUSED/OFFLINE/KERTAS HABIS/ERROR),
  termasuk deteksi offline lewat `PRINTER_ATTRIBUTE_WORK_OFFLINE`.

## 2. Tabel perintah ESC/P yang dipakai

| Aksi | Perintah | Hex | Keterangan |
|---|---|---|---|
| Maju 1 baris | `LF` | `0A` | Ikut line-spacing (default 1/6") |
| Mundur 1 baris | `ESC j 36` | `1B 6A 24` | Mundur 1/6" |
| Form Feed | `FF` | `0C` | Eject 1 halaman |
| Maju X mm | `ESC J n` × k | `1B 4A …` | `n = round(mm/25.4*216)`, pecah per max 255 (~30mm) |
| Mundur X mm | `ESC j n` × k | `1B 6A …` | Sama, arah mundur |
| Maju N baris | `LF` × N | `0A …` | 1–200 (clamp 1–500 di lib) dalam 1 job |
| Mundur N baris | `ESC j 36` × N | `1B 6A 24 …` | Digabung dalam 1 job |

> Batasan Epson LX-310: `ESC j` (mundur) **hanya jalan di mode Tractor**
> (kertas continuous/sprocket). Di mode Friction (lembaran) firmware mengabaikannya.
> Ini bukan bug app. Maju (`LF`/`ESC J`) selalu jalan.

## 3. Syarat

- Windows 10/11 64-bit.
- Printer terinstall, status **Online** (`Settings → Bluetooth & devices → Printers`).
- Driver **ESC/P** fisik (bawaan Epson), bukan PDF/XPS/OneNote.
- Untuk build: Rust stabil 1.75+ (`rustc --version`), koneksi crates.io pertama kali.

## 4. Cara compile

```powershell
cd C:\laragon\www\printer-action

# 1) Cek cepat (wajib tiap edit)
cargo check

# 2) Unit test (mm -> step, chunking 255)
cargo test

# 3) Build debug (exe: target\debug\printer-action.exe, masih ada console)
cargo build

# 4) Build release (lebih kecil/cepat, tanpa console hitam)
cargo build --release
# hasil: target\release\printer-action.exe

# 5) Diagnostik status printer (dump nilai mentah Status/Attributes/Jobs)
cargo run --example dump_printers
```

Contoh output diagnostik (printer USB dimatikan):

```
EPSON L120 Series   S=0  A=3648  jobs=0  port=USB001  kind=Offline  [OFFLINE]
Microsoft Print to PDF  S=0  A=576  jobs=0  port=PORTPROMPT:  kind=Ready  [READY]
```

`A=3648` mengandung bit `1024` = `PRINTER_ATTRIBUTE_WORK_OFFLINE` → offline
walau `S=0`. Kalau app menampilkan READY untuk printer yang mati, jalankan probe
ini dan bandingkan nilainya.

Catatan:

- Tanpa console di release diatur via atribut di `src/main.rs`:
  `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`.
  Jangan pakai key `profile.release.windows-subsystem` (tidak dikenal Cargo).
- `Cargo.lock` ikut commit agar build reproducible.
- Jangan naikkan major `eframe/egui/windows/tray-icon/global-hotkey/egui-phosphor`
  tanpa persetujuan (lihat `ai/STACK.md`).

## 5. Cara pakai

### 5.1 Pilih printer

1. Jalankan `target\debug\printer-action.exe` (atau `release`).
2. Judul seksi menunjukkan ringkasan, misal `Printer (3 terdeteksi, 2 ready)`.
3. Pilih printer di dropdown. Setiap item menampilkan titik + status,
   misal `● EPSON LX-310 ESC/P [READY]` atau `○ PDF Printer [OFFLINE (128)]`.
   (`●` = ready, `○` = tidak ready — glyph teks, bukan emoji.)
4. Di bawahnya ada **kartu ringkasan**: ikon printer besar + nama +
   baris detail (`USB001 • EPSON LX-310 ESC/P • antrean 0 • Default`) +
   **badge status** berwarna:
   `READY` hijau, `SIBUK` biru, `PAUSED`/`KERTAS HABIS` oranye,
   `OFFLINE` abu, `ERROR` merah.
5. Bila printer tidak ready, muncul peringatan: tombol tetap bisa diklik
   tapi job akan antre/ditahan Windows sampai printer ready.
6. Klik `Lihat semua printer (N)` untuk daftar kartu semua printer
   (port, driver, antrean job, tanda Default) — klik kartu mana saja untuk memilih.
7. Bila daftar kosong → klik Refresh (ikon panah melingkar). Bila nama tidak
   muncul → centang **Ketik nama manual**, isi persis seperti di
   Settings (`Settings → Bluetooth & devices → Printers`), contoh `EPSON LX-310 ESC/P`.

Status dibaca live dari Windows. Dua sumber digabung:

1. `EnumPrintersW` level 2 (Status, cJobs, Port, Driver) + `GetDefaultPrinterW`.
2. **Refresh per-printer** via `OpenPrinterW` + `GetPrinterW` level 2 —
   perlu karena `EnumPrinters` kerap melaporkan `Status = 0` (basi) untuk
   printer yang sebenarnya offline.

Klasifikasi akhir memakai **Status + Attributes**:
bit `PRINTER_ATTRIBUTE_WORK_OFFLINE` (1024) menang atas `Status = 0`.
Ini kasus nyata **Epson L120 / printer USB dimatikan**: Windows menyimpan
atribut "Work Offline" sehingga app menampilkan `OFFLINE`, bukan `READY`.
Di daftar "Lihat semua printer" ada baris debug `S=<Status> A=<Attributes>`;
`S=0 A=1024` = offline, `S=0 A=0` = benar-benar ready.

Arti badge: `OFFLINE` = kabel/USB lepas atau printer dimatikan (atau opsi
"Use Printer Offline" aktif), `PAUSED` = antrean dijeda di Windows,
`KERTAS HABIS` = sensor kertas kosong, `SIBUK` = sedang mencetak/memproses,
`antrean N` = jumlah job menunggu di spooler.

### 5.2 Klik tombol

- **Aksi cepat**: Maju 1 baris / Mundur 1 baris / Form Feed.
- **Micro-feed**: isi `mm` (0.5–200, contoh 5.0), klik Maju/Mundur. Label `= N step` menunjukkan resolusi 1/216".
- **Multi-baris**: isi jumlah (1–200), klik Maju/Mundur N baris.
- **Status** di bagian bawah (hijau OK / merah GAGAL) menampilkan hasil kirim terakhir.
  Detail hex & riwayat lengkap tidak ditampilkan di UI — lihat file
  `%TEMP%\printer-action.log` bila perlu audit.

Mulai tes dari jarak kecil (2–5mm / 1 baris) sebelum lompat jauh.

### 5.3 Hotkey global

Aktif selama checkbox **Aktifkan hotkey global** menyala (default on bila registrasi OS berhasil):

| Combo | Aksi |
|---|---|
| `Ctrl+Alt+Up` | Maju 1 baris |
| `Ctrl+Alt+Down` | Mundur 1 baris |
| `Ctrl+Alt+Right` | Form Feed |
| `Ctrl+Alt+H` | Tampil / sembunyi window |

Berlaku walau app tidak fokus (misal sedang di Word/Excel).
Bila hotkey tidak bereaksi, biasanya konflik combo dengan app lain atau hak akses —
app tetap bisa dipakai via klik/tray, dan status tercatat di `%TEMP%\printer-action.log`.

### 5.4 Tray icon

- Ikon biru-putih (gambar kertas) muncul di system tray saat app jalan.
- **Klik kiri** = tampilkan window (selalu tampil, bukan toggle).
- **Klik kanan** = menu: baris info printer terpilih, Tampilkan window, Widget melayang, Maju 1 baris, Mundur 1 baris, Form Feed, Keluar.
- **Widget melayang** = jendela mini borderless selalu-di-atas berisi 3 tombol instan (Maju/Mundur/Feed) + nama printer; geser dari nama printer untuk pindah; tombol Rumah = jendela penuh, tombol Min = sembunyi ke tray. Toggle via menu tray atau `Ctrl+Alt+M`.
- **Tombol X** window = sembunyi ke tray (app + hotkey tetap hidup).
- **Keluar beneran** hanya via menu tray → Keluar; event ini menghentikan proses langsung meski jendela tersembunyi.
- Polling tray berjalan di thread terpisah, dan mutex Windows mencegah lebih dari satu instance aplikasi berjalan.
- Bila tray tidak didukung OS, app jalan normal tanpa tray (X = keluar).

## 6. Troubleshooting

| Gejala | Penyebab umum | Solusi |
|---|---|---|
| `Pilih / isi nama printer dulu` | Dropdown kosong + manual kosong | Refresh / isi manual persis |
| `Failed to open printer` | Nama salah (case-sensitive) | Copy-paste dari Settings |
| Job masuk tapi kertas diam | Driver PDF/XPS, atau mundur di mode Friction | Pilih driver ESC/P fisik; uji Maju dulu |
| Mundur tidak gerak, Maju gerak | Mode Friction LX-310 | Ganti ke Tractor / kertas continuous |
| `Access denied` | Hak spooler | Jalankan sebagai Administrator sekali |
| Hotkey tidak bereaksi | Konflik / registrasi gagal | Ganti fokus window; tetap bisa klik |
| Printer terbaca READY padahal mati | Dulu: hanya baca `Status` dari EnumPrinters | Sudah diperbaiki: cek `WORK_OFFLINE` + `GetPrinterW` segar. Cek `A=1024` di "Lihat semua printer" |
| Status tidak berubah | Cache lama | Klik Refresh |
| Kertas maju kejauhan | mm kebesaran | Mulai 2–5mm |

## 7. Struktur proyek

```
printer-action/
  Cargo.toml           # eframe 0.32, egui 0.32, egui-phosphor 0.10, raw-printer 0.1,
                       # windows 0.58 (+Gdi+Security utk PRINTER_INFO_2W), tray-icon 0.19,
                       # global-hotkey 0.6, winit 0.30
  src/
    main.rs            # App eframe: state Vec<PrinterInfo>, kartu printer + badge,
                       # tray+hotkey polling, hide-on-close
    printer.rs         # ESC/P builders + PrinterInfo/status_bits/attr_bits +
                       # classify_status/classify_overall + list_printers_detailed
                       # (level 2 + GetPrinterW segar) + send_raw + unit test
    ui.rs              # theme (+ok/err/warn/busy/offline) + SectionHeader + ActionButton +
                       # status_label + printer_badge + printer_summary_card + icons
                       # (TIDAK ada log_panel)
    hotkeys.rs         # HotkeyHandle (register/poll/describe)
    tray.rs            # AppTray (build/poll, ID menu stabil, ikon prosedural)
  examples/
    dump_printers.rs   # Probe diagnostik: dump S=/A=/jobs/port/kind tiap printer
  ai/
    README.md          # Wajib dibaca AI sebelum coding (urutan baca)
    STACK.md           # Stack dikunci + perintah build
    UI_RULES.md        # Aturan konsistensi tampilan + larangan emoji
    REUSABLE.md        # Katalog fungsi/style reusable + contoh
    HOTKEY_TRAY.md     # Kontrak hotkey + tray (ID stabil)
  README.md            # File ini
```

## 8. Aturan untuk AI / kontributor lanjutan

1. Baca `ai/README.md` → `ai/STACK.md` → `ai/UI_RULES.md` sebelum ubah `src/`.
2. Kirim printer HANYA via `printer::send_raw` + `printer::cmd_*` / `build_*`.
3. Tombol HANYA via `ui::ActionButton`, judul blok via `ui::SectionHeader`,
   status via `ui::status_label`, log via `ui::log_panel`.
4. Ikon HANYA dari `ui::icons` (Phosphor). Dilarang emoji di kode maupun README baru.
5. ID hotkey/menu tray stabil (`tray_show/tray_fwd/tray_rev/tray_ff/tray_quit`,
   `HotkeyAction::*`). Perubahan = update `ai/HOTKEY_TRAY.md` + README + hint tombol.
6. Setelah edit: `cargo check` (+ `cargo test` bila sentuh `printer.rs`).
   Jangan jalankan `.exe` GUI dari sesi otomatis (blocking).

## 9. Lisensi

Bebas dipakai internal/komersial. ESC/P adalah milik Seiko Epson.
Phosphor Icons (SIL OFL). `tray-icon`/`global-hotkey` mengikuti lisensi masing-masing.
