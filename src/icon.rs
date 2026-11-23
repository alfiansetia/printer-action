// Ikon aplikasi digambar prosedural (tanpa file aset) supaya build tetap 1 exe.
// Dipakai untuk ikon window & tray, dan oleh `build.rs` untuk ikon exe.
//
// Catatan: file ini juga di-`include!` oleh `build.rs`, jadi jangan pakai
// dependensi crate lain dan jangan pakai doc-comment `//!` di bagian atas.

pub const BG: [u8; 4] = [30, 64, 175, 255]; // biru tua
pub const PAPER: [u8; 4] = [255, 255, 255, 255]; // kertas / badan printer
pub const LINE: [u8; 4] = [96, 165, 250, 255]; // garis teks biru muda
pub const LED: [u8; 4] = [74, 222, 128, 255]; // lampu status hijau

fn in_rect(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
    x >= x0 && x <= x1 && y >= y0 && y <= y1
}

fn in_round_rect(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return false;
    }
    let cx = x.clamp(x0 + r, x1 - r);
    let cy = y.clamp(y0 + r, y1 - r);
    let dx = x - cx;
    let dy = y - cy;
    dx * dx + dy * dy <= r * r
}

fn in_circle(x: f32, y: f32, cx: f32, cy: f32, r: f32) -> bool {
    let dx = x - cx;
    let dy = y - cy;
    dx * dx + dy * dy <= r * r
}

// Warna pada satu titik (0..1). Urutan gambar: latar -> kertas -> garis ->
// badan printer -> slot -> lampu status.
fn sample(x: f32, y: f32) -> [u8; 4] {
    if !in_round_rect(x, y, 0.0, 0.0, 1.0, 1.0, 0.22) {
        return [0, 0, 0, 0];
    }
    let mut c = BG;
    if in_round_rect(x, y, 0.30, 0.12, 0.70, 0.52, 0.02) {
        c = PAPER;
    }
    if in_rect(x, y, 0.37, 0.215, 0.63, 0.265) || in_rect(x, y, 0.37, 0.305, 0.63, 0.355) {
        c = LINE;
    }
    if in_round_rect(x, y, 0.12, 0.42, 0.88, 0.84, 0.075) {
        c = PAPER;
    }
    if in_round_rect(x, y, 0.22, 0.47, 0.78, 0.57, 0.03) {
        c = BG;
    }
    if in_circle(x, y, 0.79, 0.765, 0.032) {
        c = LED;
    }
    c
}

/// Ikon RGBA (baris atas ke bawah) dengan ukuran `size` x `size`.
/// Supersampling 4x supaya tepi tetap halus di ukuran kecil.
pub fn rgba(size: usize) -> Vec<u8> {
    const SS: usize = 4;
    let mut out = Vec::with_capacity(size * size * 4);
    let inv = 1.0 / (size * SS) as f32;
    let n = (SS * SS) as f32;
    for py in 0..size {
        for px in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px * SS + sx) as f32 * inv;
                    let y = (py * SS + sy) as f32 * inv;
                    let c = sample(x, y);
                    let a = c[3] as f32 / 255.0;
                    acc[0] += c[0] as f32 * a;
                    acc[1] += c[1] as f32 * a;
                    acc[2] += c[2] as f32 * a;
                    acc[3] += a;
                }
            }
            let alpha = acc[3] / n;
            let (r, g, b) = if alpha > 0.0 {
                (
                    (acc[0] / acc[3]).round(),
                    (acc[1] / acc[3]).round(),
                    (acc[2] / acc[3]).round(),
                )
            } else {
                (0.0, 0.0, 0.0)
            };
            out.push(r as u8);
            out.push(g as u8);
            out.push(b as u8);
            out.push((alpha * 255.0).round() as u8);
        }
    }
    out
}

#[allow(dead_code)] // dipakai `build.rs` untuk ikon exe, bukan saat runtime
fn bmp_frame(size: u32) -> Vec<u8> {
    let s = size as usize;
    let pixels = rgba(s);
    let mask_stride = ((s + 31) / 32) * 4;
    let xor_len = s * s * 4;
    let mut out = Vec::with_capacity(40 + xor_len + mask_stride * s);

    // BITMAPINFOHEADER (biHeight = 2x karena ada AND mask).
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(s as i32).to_le_bytes());
    out.extend_from_slice(&((s * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&((xor_len + mask_stride * s) as u32).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    // Piksel BGRA, baris bawah dulu.
    for y in (0..s).rev() {
        for x in 0..s {
            let i = (y * s + x) * 4;
            out.push(pixels[i + 2]);
            out.push(pixels[i + 1]);
            out.push(pixels[i]);
            out.push(pixels[i + 3]);
        }
    }

    // AND mask (transparansi ditangani alpha, jadi semua nol).
    out.extend(std::iter::repeat(0u8).take(mask_stride * s));
    out
}

/// File `.ico` multi-ukuran (BMP frame) untuk di-embed ke exe.
#[allow(dead_code)] // dipakai `build.rs`, bukan saat runtime
pub fn ico(sizes: &[u32]) -> Vec<u8> {
    let frames: Vec<(u32, Vec<u8>)> = sizes.iter().map(|&s| (s, bmp_frame(s))).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    out.extend_from_slice(&(frames.len() as u16).to_le_bytes());

    let mut offset = 6 + 16 * frames.len() as u32;
    for (s, data) in &frames {
        let dim = if *s >= 256 { 0 } else { *s as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bit count
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &frames {
        out.extend_from_slice(data);
    }
    out
}
