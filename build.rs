#![allow(dead_code)]
// Build script: gambar ikon dari `src/icon.rs`, lalu embed ke exe supaya
// Explorer/taskbar menampilkan ikon aplikasi (bukan ikon default).
include!("src/icon.rs");

fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("printer-action.ico");
    std::fs::write(&out, ico(&[16, 24, 32, 48, 64, 128, 256])).expect("tulis ikon .ico");

    let mut res = winres::WindowsResource::new();
    res.set_icon(out.to_str().expect("path ikon"));
    res.compile().expect("compile resource Windows");
}
