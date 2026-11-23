/* Widget melayang (mini.html): 3 tombol instan + drag + expand/hide.
 * Window frameless; drag = mousedown → startDragging (perintah eksplisit,
 * tidak tergantung hit-test) + region native sebagai cadangan. */

import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, canPrintTarget, selKind, selName, type PaperAction } from "../api/backend";
import { el } from "../ui/components";
import { icon, type IconName } from "../ui/icons";

async function paper(action: PaperAction): Promise<void> {
  try {
    await api.paper(action);
  } catch {
    /* status terlihat di jendela utama; widget tetap ringan */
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

  // Tiga tombol instan. Default terkunci sampai polling pertama
  // memastikan printer READY (jangan bisa dipencet saat offline).
  const actions = el("div", { class: "mini-actions" });
  const defs: { icon: IconName; label: string; sub: string; act: PaperAction }[] = [
    { icon: "up", label: "Maju", sub: "1 baris", act: "fwd_line" },
    { icon: "down", label: "Mundur", sub: "1 baris", act: "rev_line" },
    { icon: "eject", label: "Feed", sub: "form feed", act: "ff" },
  ];
  const btns: HTMLButtonElement[] = [];
  for (const d of defs) {
    const b = el("button", { class: "mini-btn" }) as HTMLButtonElement;
    b.innerHTML = `${icon(d.icon, 20)}<span></span><small></small>`;
    (b.querySelector("span") as HTMLElement).textContent = d.label;
    (b.querySelector("small") as HTMLElement).textContent = d.sub;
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
      for (const b of btns) {
        b.disabled = !can;
        b.title = can ? "" : "Terkunci: printer offline / belum dipilih";
      }
    } catch {
      /* biarkan kunci; coba lagi interval berikut */
    }
  }

  void refresh();
  const timer = window.setInterval(() => void refresh(), 2000);
  return () => window.clearInterval(timer);
}
