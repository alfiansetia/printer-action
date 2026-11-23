"""Generate ikon Tauri dari algoritma yang sama dengan src/icon.rs.

Port 1:1 fungsi sample() Rust ke Python, render master 512px (SS=2),
lalu turunkan ke semua ukuran yang dibutuhkan Tauri + tray icon.
Jalankan:  python tauri/scripts/gen_icons.py
"""

from PIL import Image

BG = (30, 64, 175, 255)
PAPER = (255, 255, 255, 255)
LINE = (96, 165, 250, 255)
LED = (74, 222, 128, 255)


def in_rect(x, y, x0, y0, x1, y1):
    return x0 <= x <= x1 and y0 <= y <= y1


def in_round_rect(x, y, x0, y0, x1, y1, r):
    if not (x0 <= x <= x1 and y0 <= y <= y1):
        return False
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def in_circle(x, y, cx, cy, r):
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def sample(x, y):
    if not in_round_rect(x, y, 0.0, 0.0, 1.0, 1.0, 0.22):
        return (0, 0, 0, 0)
    c = BG
    if in_round_rect(x, y, 0.30, 0.12, 0.70, 0.52, 0.02):
        c = PAPER
    if in_rect(x, y, 0.37, 0.215, 0.63, 0.265) or in_rect(
        x, y, 0.37, 0.305, 0.63, 0.355
    ):
        c = LINE
    if in_round_rect(x, y, 0.12, 0.42, 0.88, 0.84, 0.075):
        c = PAPER
    if in_round_rect(x, y, 0.22, 0.47, 0.78, 0.57, 0.03):
        c = BG
    if in_circle(x, y, 0.79, 0.765, 0.032):
        c = LED
    return c


def render(size, ss):
    img = Image.new("RGBA", (size, size))
    px = img.load()
    n = ss * ss
    inv = 1.0 / (size * ss)
    for py in range(size):
        for pxx in range(size):
            acc = [0.0, 0.0, 0.0, 0.0]
            for sy in range(ss):
                for sx in range(ss):
                    x = (pxx * ss + sx) * inv
                    y = (py * ss + sy) * inv
                    c = sample(x, y)
                    a = c[3] / 255.0
                    acc[0] += c[0] * a
                    acc[1] += c[1] * a
                    acc[2] += c[2] * a
                    acc[3] += a
            alpha = acc[3] / n
            if alpha > 0:
                r = round(acc[0] / acc[3])
                g = round(acc[1] / acc[3])
                b = round(acc[2] / acc[3])
            else:
                r = g = b = 0
            px[pxx, py] = (r, g, b, round(alpha * 255))
    return img


def main():
    import os

    out = os.path.join(os.path.dirname(__file__), "..", "src-tauri", "icons")
    os.makedirs(out, exist_ok=True)

    print("render master 512px ...", flush=True)
    master = render(512, 2)
    master.save(os.path.join(out, "icon.png"))

    for name, size in [("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256)]:
        master.resize((size, size), Image.LANCZOS).save(os.path.join(out, name))

    master.save(
        os.path.join(out, "icon.ico"),
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    # Ikon tray khusus 32px (dipakai include_bytes! di tray.rs).
    master.resize((32, 32), Image.LANCZOS).save(os.path.join(out, "tray-32.png"))
    print("icons OK ->", out, flush=True)


if __name__ == "__main__":
    main()
