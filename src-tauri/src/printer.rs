//! Reusable ESC/P + Windows RAW printing layer.
//! Aturan AI: jangan ubah signature publik tanpa update `ai/REUSABLE.md`.
//! Lihat: `ai/STACK.md`, `ai/UI_RULES.md`.

/// 1 baris default = 1/6 inch = 36/216 inch.
pub const STEPS_PER_LINE: u8 = 36;
/// 216 step per inch (satuan ESC J / ESC j).
pub const STEPS_PER_INCH: f32 = 216.0;
pub const MM_PER_INCH: f32 = 25.4;
/// 1 perintah ESC J/j max n=255 (~30mm). Lebih dari itu wajib dipecah.
pub const MAX_STEPS_PER_CMD: u32 = 255;

pub const LF: u8 = 0x0A;
pub const FF: u8 = 0x0C;
pub const ESC: u8 = 0x1B;

/// mm -> step (1/216 inch), dibulatkan. Min 1.
pub fn mm_to_steps(mm: f32) -> u32 {
    ((mm / MM_PER_INCH) * STEPS_PER_INCH).round().clamp(1.0, 100_000.0) as u32
}

/// Bangun `ESC J n` (maju) untuk jarak jauh. Otomatis pecah per 255 step.
pub fn build_forward_mm(mm: f32) -> Vec<u8> {
    let mut steps = mm_to_steps(mm);
    let mut out = Vec::new();
    while steps > 0 {
        let n = steps.min(MAX_STEPS_PER_CMD) as u8;
        out.extend_from_slice(&[ESC, 0x4A, n]); // ESC J n
        steps -= n as u32;
    }
    out
}

/// Bangun `ESC j n` (mundur) untuk jarak jauh. Otomatis pecah per 255 step.
pub fn build_reverse_mm(mm: f32) -> Vec<u8> {
    let mut steps = mm_to_steps(mm);
    let mut out = Vec::new();
    while steps > 0 {
        let n = steps.min(MAX_STEPS_PER_CMD) as u8;
        out.extend_from_slice(&[ESC, 0x6A, n]); // ESC j n
        steps -= n as u32;
    }
    out
}

/// 1x LF.
pub fn cmd_line_feed() -> Vec<u8> {
    vec![LF]
}

/// Nx LF dalam 1 job.
pub fn cmd_forward_lines(n: u32) -> Vec<u8> {
    vec![LF; n.clamp(1, 500) as usize]
}

/// 1x mundur 1 baris (ESC j 36).
pub fn cmd_reverse_line() -> Vec<u8> {
    vec![ESC, 0x6A, STEPS_PER_LINE]
}

/// Panjang 1 halaman untuk Feed Mundur (reverse FF): 66 baris = 11 inch
/// pada 6 lpi (kertas continuous form standar). Printer ESC/P tidak punya
/// perintah "reverse FF", jadi ditiru dengan 66x ESC j.
pub const LINES_PER_FORM: u32 = 66;

/// Mundur 1 halaman (tandingan FF maju). Dipakai aksi `rev_ff`.
pub fn cmd_reverse_form_feed() -> Vec<u8> {
    cmd_reverse_lines(LINES_PER_FORM)
}

/// Nx mundur 1 baris, digabung dalam 1 job.
pub fn cmd_reverse_lines(n: u32) -> Vec<u8> {
    let n = n.clamp(1, 500);
    let mut out = Vec::with_capacity(n as usize * 3);
    for _ in 0..n {
        out.extend_from_slice(&[ESC, 0x6A, STEPS_PER_LINE]);
    }
    out
}

/// FF (form feed / eject 1 halaman).
pub fn cmd_form_feed() -> Vec<u8> {
    vec![FF]
}

pub fn hex_dump(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Status mentah dari Win32 (PRINTER_STATUS_*). Nilai mengikuti SDK Windows
/// agar klasifikasi bisa diuji tanpa API Windows.
pub mod status_bits {
    pub const PAUSED: u32 = 1;
    pub const ERROR: u32 = 2;
    pub const PENDING_DELETION: u32 = 4;
    pub const PAPER_JAM: u32 = 8;
    pub const PAPER_OUT: u32 = 16;
    pub const MANUAL_FEED: u32 = 32;
    pub const PAPER_PROBLEM: u32 = 64;
    pub const OFFLINE: u32 = 128;
    pub const IO_ACTIVE: u32 = 256;
    pub const BUSY: u32 = 512;
    pub const PRINTING: u32 = 1024;
    pub const OUTPUT_BIN_FULL: u32 = 2048;
    pub const NOT_AVAILABLE: u32 = 4096;
    pub const WAITING: u32 = 8192;
    pub const PROCESSING: u32 = 16384;
    pub const INITIALIZING: u32 = 32768;
    pub const WARMING_UP: u32 = 65536;
    pub const TONER_LOW: u32 = 131072;
    pub const NO_TONER: u32 = 262144;
    pub const PAGE_PUNT: u32 = 524288;
    pub const USER_INTERVENTION: u32 = 1048576;
    pub const OUT_OF_MEMORY: u32 = 2097152;
    pub const DOOR_OPEN: u32 = 4194304;
    pub const SERVER_UNKNOWN: u32 = 8388608;
    pub const POWER_SAVE: u32 = 16777216;
}

/// Bit atribut dari PRINTER_INFO_2W.Attributes yang dipakai klasifikasi.
/// Nilai mengikuti SDK Win32 (winspool.h).
pub mod attr_bits {
    /// Printer dipaksa offline ("Use Printer Offline" / kabel lepas).
    /// Kasus nyata: Epson L120 offline tapi Status=0 → bit inilah penandanya.
    pub const WORK_OFFLINE: u32 = 1024;
}

/// Klasifikasi sederhana untuk badge UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrinterKind {
    Ready,
    Busy,
    Paused,
    Offline,
    PaperOut,
    Error,
}

impl PrinterKind {
    pub fn label(self) -> &'static str {
        match self {
            PrinterKind::Ready => "READY",
            PrinterKind::Busy => "SIBUK",
            PrinterKind::Paused => "PAUSED",
            PrinterKind::Offline => "OFFLINE",
            PrinterKind::PaperOut => "KERTAS HABIS",
            PrinterKind::Error => "ERROR",
        }
    }
}

/// Klasifikasikan status mentah Win32 -> PrinterKind (murni, bisa di-unit-test).
/// Catatan: ini HANYA melihat Status. Untuk hasil akhir pakai `classify_overall`
/// yang juga mempertimbangkan Attributes (bit WORK_OFFLINE).
pub fn classify_status(status: u32) -> PrinterKind {
    use status_bits as S;
    if status & S::OFFLINE != 0 {
        return PrinterKind::Offline;
    }
    if status & (S::PAPER_OUT | S::PAPER_JAM | S::PAPER_PROBLEM | S::OUTPUT_BIN_FULL) != 0 {
        // PAPER_OUT paling sering di dot-matrix (kertas habis / tidak terpasang)
        if status & S::PAPER_OUT != 0 {
            return PrinterKind::PaperOut;
        }
        return PrinterKind::Error;
    }
    if status
        & (S::ERROR
            | S::NOT_AVAILABLE
            | S::NO_TONER
            | S::OUT_OF_MEMORY
            | S::DOOR_OPEN
            | S::USER_INTERVENTION
            | S::SERVER_UNKNOWN)
        != 0
    {
        return PrinterKind::Error;
    }
    if status & S::PAUSED != 0 {
        return PrinterKind::Paused;
    }
    if status
        & (S::PRINTING
            | S::PROCESSING
            | S::BUSY
            | S::IO_ACTIVE
            | S::WAITING
            | S::INITIALIZING
            | S::WARMING_UP
            | S::POWER_SAVE
            | S::TONER_LOW
            | S::PAGE_PUNT
            | S::MANUAL_FEED
            | S::PENDING_DELETION)
        != 0
    {
        return PrinterKind::Busy;
    }
    if status == 0 {
        return PrinterKind::Ready;
    }
    PrinterKind::Error
}

/// Klasifikasi akhir: Status + Attributes (murni, bisa di-unit-test).
/// Bit WORK_OFFLINE dicek duluan — inilah yang terlewat sebelumnya sehingga
/// printer offline (mis. Epson L120, Status=0) terbaca READY.
pub fn classify_overall(status: u32, attributes: u32) -> PrinterKind {
    if attributes & attr_bits::WORK_OFFLINE != 0 {
        return PrinterKind::Offline;
    }
    classify_status(status)
}

/// Info lengkap satu printer untuk daftar yang menarik + status.
#[derive(Clone, Debug)]
pub struct PrinterInfo {
    pub name: String,
    pub port: String,
    pub driver: String,
    #[allow(dead_code)]
    pub location: String,
    #[allow(dead_code)]
    pub comment: String,
    /// Nilai mentah PRINTER_STATUS_* (0 = idle/ready).
    pub status: u32,
    /// Nilai mentah PRINTER_ATTRIBUTE_* (bit 1024 = WORK_OFFLINE).
    pub attributes: u32,
    /// Jumlah job antre (cJobs). Bermanfaat untuk badge "antrean N".
    pub jobs: u32,
    /// Printer default Windows.
    pub is_default: bool,
}

impl PrinterInfo {
    pub fn kind(&self) -> PrinterKind {
        classify_overall(self.status, self.attributes)
    }
    pub fn is_ready(&self) -> bool {
        matches!(self.kind(), PrinterKind::Ready)
    }
    /// Teks status ringkas untuk badge + log, mis. "READY", "OFFLINE", "SIBUK (1024)".
    pub fn status_text(&self) -> String {
        let k = self.kind();
        if k == PrinterKind::Ready {
            return "READY".to_string();
        }
        if self.status == 0 {
            // Offline via Attributes (Status=0) — kasus L120.
            return k.label().to_string();
        }
        format!("{} ({})", k.label(), self.status)
    }
    /// Baris debug mentah untuk kartu "Lihat semua" + file log.
    pub fn debug_line(&self) -> String {
        format!(
            "S={} A={} • antrean {}",
            self.status, self.attributes, self.jobs
        )
    }
    /// Deskripsi baris-2 kartu: port, driver, antrean.
    pub fn detail_line(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.port.is_empty() {
            parts.push(self.port.clone());
        }
        if !self.driver.is_empty() {
            parts.push(self.driver.clone());
        }
        parts.push(format!(
            "antrean {}",
            self.jobs
        ));
        if self.is_default {
            parts.push("Default".to_string());
        }
        parts.join("  •  ")
    }
}

/// Daftar nama saja (kompat lama). Untuk UI baru pakai `list_printers_detailed`.
#[allow(dead_code)]
pub fn list_printers() -> Vec<String> {
    list_printers_detailed().into_iter().map(|p| p.name).collect()
}

/// Daftar lengkap printer + status (EnumPrintersW level 2), terurut A-Z.
/// Fallback ke level 1 (status tak diketahui) bila level 2 gagal.
pub fn list_printers_detailed() -> Vec<PrinterInfo> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Graphics::Printing::{
            EnumPrintersW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL,
            PRINTER_INFO_1W, PRINTER_INFO_2W,
        };
        use windows::core::PWSTR;

        fn pw(s: PWSTR) -> String {
            if s.is_null() {
                return String::new();
            }
            unsafe { s.to_string().unwrap_or_default() }
        }
        fn default_name() -> String {
            use windows::Win32::Graphics::Printing::GetDefaultPrinterW;
            unsafe {
                let mut needed: u32 = 0;
                // Panggilan pertama dengan buffer null untuk tahu ukuran.
                let _ = GetDefaultPrinterW(PWSTR::null(), &mut needed);
                if needed <= 1 {
                    return String::new();
                }
                let mut buf = vec![0u16; needed as usize];
                let ok = GetDefaultPrinterW(PWSTR(buf.as_mut_ptr()), &mut needed);
                if ok.as_bool() {
                    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                    String::from_utf16_lossy(&buf[..len])
                } else {
                    String::new()
                }
            }
        }

        /// Query segar per-printer via OpenPrinter + GetPrinter level 2.
        /// EnumPrinters kadang mengembalikan Status basi (0) untuk printer yang
        /// sebenarnya offline — query langsung ini yang memperbaiki kasus L120.
        /// Return (status, jobs, attributes).
        fn fresh_numbers(name: &str) -> Option<(u32, u32, u32)> {
            use windows::Win32::Graphics::Printing::{
                ClosePrinter, GetPrinterW, OpenPrinterW,
            };
            use windows::core::HSTRING;
            unsafe {
                let hname = HSTRING::from(name);
                let mut handle = Default::default();
                if OpenPrinterW(&hname, &mut handle, None).is_err() {
                    return None;
                }
                let mut needed: u32 = 0;
                let _ = GetPrinterW(handle, 2, None, &mut needed);
                if needed == 0 {
                    let _ = ClosePrinter(handle);
                    return None;
                }
                let mut buf = vec![0u8; needed as usize];
                let ok = GetPrinterW(handle, 2, Some(buf.as_mut_slice()), &mut needed)
                    .is_ok();
                let _ = ClosePrinter(handle);
                if !ok {
                    return None;
                }
                let info = &*(buf.as_ptr() as *const PRINTER_INFO_2W);
                Some((info.Status, info.cJobs, info.Attributes))
            }
        }

        unsafe {
            let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
            // --- Coba level 2 dulu (ada Status + cJobs + Port + Driver) ---
            let mut needed: u32 = 0;
            let mut returned: u32 = 0;
            let _ = EnumPrintersW(flags, None, 2, None, &mut needed, &mut returned);
            if needed > 0 {
                let mut buf = vec![0u8; needed as usize];
                if EnumPrintersW(
                    flags,
                    None,
                    2,
                    Some(buf.as_mut_slice()),
                    &mut needed,
                    &mut returned,
                )
                .is_ok()
                    && returned > 0
                {
                    let infos = std::slice::from_raw_parts(
                        buf.as_ptr() as *const PRINTER_INFO_2W,
                        returned as usize,
                    );
                    let def = default_name();
                    let mut out: Vec<PrinterInfo> = infos
                        .iter()
                        .map(|i| {
                            let name = pw(i.pPrinterName);
                            // Segarkan angka via OpenPrinter+GetPrinter (anti basi).
                            let (status, jobs, attributes) =
                                fresh_numbers(&name).unwrap_or((i.Status, i.cJobs, i.Attributes));
                            PrinterInfo {
                                is_default: !def.is_empty()
                                    && name.eq_ignore_ascii_case(&def),
                                name,
                                port: pw(i.pPortName),
                                driver: pw(i.pDriverName),
                                location: pw(i.pLocation),
                                comment: pw(i.pComment),
                                status,
                                attributes,
                                jobs,
                            }
                        })
                        .filter(|p| !p.name.is_empty())
                        .collect();
                    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                    return out;
                }
            }
            // --- Fallback level 1 (nama saja) ---
            let mut needed1: u32 = 0;
            let mut returned1: u32 = 0;
            let _ = EnumPrintersW(flags, None, 1, None, &mut needed1, &mut returned1);
            if needed1 == 0 {
                return Vec::new();
            }
            let mut buf1 = vec![0u8; needed1 as usize];
            if EnumPrintersW(
                flags,
                None,
                1,
                Some(buf1.as_mut_slice()),
                &mut needed1,
                &mut returned1,
            )
            .is_err()
            {
                return Vec::new();
            }
            let infos1 = std::slice::from_raw_parts(
                buf1.as_ptr() as *const PRINTER_INFO_1W,
                returned1 as usize,
            );
            let def = default_name();
            let mut out: Vec<PrinterInfo> = infos1
                .iter()
                .map(|i| {
                    let name = pw(i.pName);
                    let (status, jobs, attributes) =
                        fresh_numbers(&name).unwrap_or((0, 0, 0));
                    PrinterInfo {
                        is_default: !def.is_empty()
                            && name.eq_ignore_ascii_case(&def),
                        name,
                        port: String::new(),
                        driver: String::new(),
                        location: String::new(),
                        comment: String::new(),
                        status,
                        attributes,
                        jobs,
                    }
                })
                .filter(|p| !p.name.is_empty())
                .collect();
            out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
            out
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

/// Kirim byte RAW ke printer Windows. `doc` muncul di antrean spooler.
pub fn send_raw(printer: &str, bytes: &[u8], doc: &str) -> Result<usize, String> {
    if printer.trim().is_empty() {
        return Err("Pilih / isi nama printer dulu.".to_string());
    }
    raw_printer::write_to_device(printer, bytes, Some(doc)).map_err(|e| format!("{}", e))
}

/// Tebak printer dot-matrix untuk auto-select (LX-310 dsb).
pub fn guess_dotmatrix(printers: &[PrinterInfo]) -> Option<usize> {
    const KEYS: [&str; 5] = ["lx-310", "lx-300", "lx300", "epson", "l310"];
    for (i, p) in printers.iter().enumerate() {
        let l = p.name.to_lowercase();
        if KEYS.iter().any(|k| l.contains(k)) {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mm_steps_sane() -> () {
        // 25.4mm = 1 inch = 216 step
        assert_eq!(mm_to_steps(25.4), 216);
        // 5mm ~= 43 step
        assert!((mm_to_steps(5.0) as i32 - 43).abs() <= 1);
    }

    #[test]
    fn reverse_form_feed_is_66_lines() {
        // 66 baris x 3 byte = 198 byte, tiap perintah ESC j 36.
        let b = cmd_reverse_form_feed();
        assert_eq!(b.len(), (LINES_PER_FORM as usize) * 3);
        assert_eq!(b.len() % 3, 0);
        for chunk in b.chunks(3) {
            assert_eq!(chunk, &[ESC, 0x6A, STEPS_PER_LINE]);
        }
    }

    #[test]
    fn chunking_max_255() {
        // 100mm ~= 850 step -> harus > 3 perintah
        let b = build_forward_mm(100.0);
        assert_eq!(b.len() % 3, 0);
        for chunk in b.chunks(3) {
            assert_eq!(chunk[0], 0x1B);
            assert_eq!(chunk[1], 0x4A);
            assert!(chunk[2] >= 1);
        }
    }

    #[test]
    fn status_classification() {
        use super::status_bits as S;
        assert_eq!(classify_status(0), PrinterKind::Ready);
        assert_eq!(classify_status(S::OFFLINE), PrinterKind::Offline);
        assert_eq!(classify_status(S::PAUSED), PrinterKind::Paused);
        assert_eq!(classify_status(S::PAPER_OUT), PrinterKind::PaperOut);
        assert_eq!(
            classify_status(S::PAPER_JAM | S::PAPER_PROBLEM),
            PrinterKind::Error
        );
        assert_eq!(classify_status(S::PRINTING), PrinterKind::Busy);
        assert_eq!(classify_status(S::ERROR), PrinterKind::Error);
    }

    #[test]
    fn offline_via_attributes_wins_over_zero_status() {
        // Regresi: Epson L120 offline tapi Status=0 → Attributes WORK_OFFLINE.
        use super::attr_bits as A;
        assert_eq!(classify_overall(0, 0), PrinterKind::Ready);
        assert_eq!(classify_overall(0, A::WORK_OFFLINE), PrinterKind::Offline);
        // Status error tetap error bila tidak ada WORK_OFFLINE.
        assert_eq!(
            classify_overall(super::status_bits::OFFLINE, 0),
            PrinterKind::Offline
        );
    }

    #[test]
    fn status_text_and_detail_line() {
        let p = PrinterInfo {
            name: "EPSON LX-310 ESC/P".to_string(),
            port: "USB001".to_string(),
            driver: "EPSON LX-310 ESC/P".to_string(),
            location: String::new(),
            comment: String::new(),
            status: 0,
            attributes: 0,
            jobs: 2,
            is_default: true,
        };
        assert!(p.is_ready());
        assert_eq!(p.status_text(), "READY");
        assert!(p.detail_line().contains("USB001"));
        assert!(p.detail_line().contains("antrean 2"));

        // Offline via attributes walau Status=0.
        let q = PrinterInfo {
            status: 0,
            attributes: super::attr_bits::WORK_OFFLINE,
            ..p.clone()
        };
        assert!(!q.is_ready());
        assert_eq!(q.kind(), PrinterKind::Offline);
        assert_eq!(q.status_text(), "OFFLINE");
    }
}
