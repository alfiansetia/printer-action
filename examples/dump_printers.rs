//! Probe diagnostik: dump nilai mentah printer (Status/Attributes/Jobs/Port)
//! untuk memverifikasi klasifikasi status.
//! Jalankan: cargo run --example dump_printers
//!
//! Contoh output untuk printer USB yang dimatikan:
//! `EPSON L120 Series  S=0  A=3648  jobs=5  kind=Offline`
//! (3648 mengandung bit 1024 = PRINTER_ATTRIBUTE_WORK_OFFLINE)
#![allow(dead_code)]

#[path = "../src/printer.rs"]
mod printer;

fn main() {
    let list = printer::list_printers_detailed();
    if list.is_empty() {
        println!("Tidak ada printer terdeteksi.");
        return;
    }
    for p in list {
        println!(
            "{:<28} S={:<6} A={:<6} jobs={:<3} port={:<16} kind={:?}  [{}]",
            p.name,
            p.status,
            p.attributes,
            p.jobs,
            p.port,
            p.kind(),
            p.status_text()
        );
    }
}
