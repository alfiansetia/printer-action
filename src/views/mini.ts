/* Widget melayang (mini.html): 4 tombol instan + drag + expand/hide.
 * Window frameless; drag = mousedown → startDragging (perintah eksplisit,
 * tidak tergantung hit-test) + region native sebagai cadangan.
 * Skala widget (zoom + ukuran window) mengikuti Pengaturan → backend
 * (`mini-scale`), diterapkan live di sini. */

import { getCurrentWindow } from "@tauri-apps/api/window";
import { LogicalSize } from "@tauri-apps/api/dpi";
import { listen } from "@tauri-apps/api/event";
import { api, canPrintTarget, selKind, selName, type PaperAction } from "../api/backend";
import { el } from "../ui/components";
import { icon, type IconName } from "../ui/icons";

/** Ukuran dasar window mini — harus sama dengan MINI_BASE_W/H di backend. */
const BASE_W = 272;
const BASE_H = 116;

async function paper(action: PaperAction): Promise<void> {
  try {
    await api.paper(action);
  } catch {
    /* status terlihat di jendela utama; widget tetap ringan */
  }
}

/** Terapkan skala widget: zoom CSS + samakan ukuran window.
 * Resize window penting saat startup: window dibuka seukuran default
 * tauri.conf, sedangkan isi di-zoom ke skala tersimpan — tanpa ini
 * sisa area transparan muncul di bawah/kanan widget. */
let appliedScale = 0;
function applyScale(scale: number, win: ReturnType<typeof getCurrentWindow>): void {
  const s = Math.min(1.6, Math.max(0.6, scale || 1));
  document.body.style.setProperty("zoom", String(s));
  if (Math.abs(s - appliedScale) > 0.001) {
    appliedScale = s;
    void win.setSize(new LogicalSize(BASE_W * s, BASE_H * s)).catch(() => {});
  }
}

/** Ikuti tema dari Pengaturan (localStorage milik origin yang sama).
 * Inline script di mini.html menangani paint pertama; ini menangani
 * perubahan live (user ganti tema di window utama saat mini terbuka)
 * karena tiap window punya document sendiri. */
function syncTheme(): void {
  let mode = "auto";
  try {
    mode = localStorage.getItem("pa-theme") ?? "auto";
  } catch {
    /* abaikan */
  }
  if (document.documentElement.dataset.theme !== mode) {
    document.documentElement.dataset.theme = mode;
  }
}
export function renderMini(mount: HTMLElement): () => void {
  const win = getCurrentWindow();
  const card = el("div", { class: "mini-card" });
  syncTheme();

  // Baris atas: gagang drag (ikon grip + nama printer) + badge status +
  // tombol expand/hide. Seluruh gagang = region native sehingga bisa
  // digeser dari mana saja di area itu (bukan cuma teksnya).
  const top = el("div", { class: "mini-top" });
  const drag = el("div", {
    class: "mini-drag",
    title: "Geser untuk memindahkan",
    "data-tauri-drag-region": "",
  });
  const grip = el("span", { class: "mini-grip", "data-tauri-drag-region": "" });
  grip.innerHTML = icon("grip", 14);
  const dragName = el("span", { class: "mini-drag-name", "data-tauri-drag-region": "" });
  dragName.textContent = "…";
  drag.append(grip, dragName);
  // Klik-kiri di gagang = geser window (OS-native). Guard button!==0 agar
  // klik kanan tidak ikut memicu drag. `.catch` agar tolak izin tak berisik.
  drag.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    void win.startDragging().catch(() => {});
  });
  top.appendChild(drag);

  // Badge status printer: hijau READY, kuning sibuk/pause,
  // MERAH offline/kertas habis/error, abu-abu belum pilih/manual.
  const statusEl = el("span", { class: "mini-status st-gray" });
  statusEl.textContent = "…";
  top.appendChild(statusEl);

  function setStatus(cls: string, text: string, title: string): void {
    statusEl.className = `mini-status ${cls}`;
    statusEl.textContent = text;
    statusEl.title = title;
  }

  const mkIcon = (name: IconName, title: string, fn: () => void): HTMLElement => {
    const b = el("button", { class: "mini-icon-btn", title }) as HTMLButtonElement;
    b.innerHTML = icon(name, 15);
    b.addEventListener("click", fn);
    return b;
  };
  // "Jendela penuh" = pindah ke utama, mini ditutup (ganti window).
  top.appendChild(
    mkIcon("expand", "Jendela penuh", () => {
      void (async () => {
        await api.showMain();
        await api.setMini(false);
      })();
    }),
  );
  top.appendChild(mkIcon("minus", "Sembunyi ke tray", () => void api.setMini(false)));
  card.appendChild(top);

  // 4 tombol ikon: 1 baris + feed custom (jarak ikut setting Feed custom,
  // default 140mm ≈ 1/2 kwarto untuk alur cetak-setengah → sobek → mundurkan).
  // Default terkunci sampai polling pertama memastikan printer READY
  // (jangan bisa dipencet saat offline).
  const actions = el("div", { class: "mini-actions" });
  const defs: { icon: IconName; tip: (feedMm: number) => string; act: PaperAction; flip?: boolean }[] = [
    { icon: "up", tip: () => "Maju 1 baris (LF)", act: "fwd_line" },
    { icon: "down", tip: () => "Mundur 1 baris (ESC j)", act: "rev_line" },
    { icon: "eject", tip: (m) => `Maju ${m} mm (feed custom)`, act: "fwd_feed" },
    { icon: "eject", tip: (m) => `Mundur ${m} mm (pakai lagi 1/2-nya)`, act: "rev_feed", flip: true },
  ];
  const btns: HTMLButtonElement[] = [];
  for (const d of defs) {
    const b = el("button", {
      class: "mini-btn" + (d.flip ? " flip-y" : ""),
      "aria-label": d.tip(3),
    }) as HTMLButtonElement;
    b.innerHTML = icon(d.icon, 20);
    b.disabled = true;
    b.addEventListener("click", () => void paper(d.act));
    actions.appendChild(b);
    btns.push(b);
  }
  card.appendChild(actions);
  mount.appendChild(card);

  // Status live: label printer + kunci tombol saat offline.
  // Polling ringan tiap 2 dtk agar selaras dengan Beranda/tray
  // (pilihan ganti di window utama, kabel dicabut, dsb).
  async function refresh(): Promise<void> {
    syncTheme();
    try {
      const [ui, printers] = await Promise.all([api.getUiState(), api.listPrinters()]);
      if (typeof ui.miniScale === "number") applyScale(ui.miniScale, win);
      const sel = ui.selection;
      const name = selName(sel).trim();
      if (sel === "none" || !name) {
        dragName.textContent = "(belum pilih)";
        setStatus("st-gray", "BELUM PILIH", "Belum pilih printer");
      } else {
        const isManual = selKind(sel) === "manual";
        dragName.textContent = isManual ? `${name} (manual)` : name;
        const found = printers.find((p) => p.name.toLowerCase() === name.toLowerCase());
        if (!found) {
          if (isManual) setStatus("st-gray", "MANUAL", `${name} — tak terverifikasi`);
          else setStatus("st-red", "HILANG", `${name} tak terdeteksi di Windows`);
        } else if (found.isReady) {
          setStatus("st-green", "READY", found.detailLine || "READY");
        } else if (found.kind === "busy" || found.kind === "paused") {
          setStatus("st-amber", found.statusText, found.detailLine);
        } else {
          // OFFLINE / KERTAS HABIS / ERROR → merah.
          setStatus("st-red", found.statusText, found.detailLine);
        }
      }
      const can = canPrintTarget(sel, printers);
      const feedMm = ui.feedMm ?? 140;
      for (let i = 0; i < btns.length; i++) {
        btns[i].disabled = !can;
        const tip = defs[i].tip(feedMm);
        btns[i].title = can ? tip : `Terkunci: printer offline / belum dipilih — ${tip}`;
        btns[i].setAttribute("aria-label", tip);
      }
    } catch {
      /* biarkan kunci; coba lagi interval berikut */
    }
  }

  void refresh();
  const timer = window.setInterval(() => void refresh(), 2000);
  // Skala dari Pengaturan diterapkan seketika (tanpa tunggu polling).
  let unlisten: (() => void) | null = null;
  void listen<number>("mini-scale", (e) => applyScale(e.payload, win)).then((fn) => {
    unlisten = fn;
  });
  return () => {
    window.clearInterval(timer);
    unlisten?.();
  };
}
