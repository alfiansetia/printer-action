/* Widget melayang (mini.html): 3 tombol instan + drag + expand/hide.
 * Window transparan; drag memakai startDragging WebView. */

import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, type PaperAction } from "../api/backend";
import { el } from "../ui/components";
import { icon, type IconName } from "../ui/icons";

async function paper(action: PaperAction): Promise<void> {
  try {
    await api.paper(action);
  } catch {
    /* status terlihat di jendela utama; widget tetap ringan */
  }
}

export function renderMini(mount: HTMLElement): void {
  const win = getCurrentWebviewWindow();
  const card = el("div", { class: "mini-card" });

  // Baris atas: label printer (area drag) + tombol expand/hide.
  const top = el("div", { class: "mini-top" });
  const drag = el("div", { class: "mini-drag", title: "Geser untuk memindahkan" });
  drag.textContent = "…";
  drag.addEventListener("mousedown", () => void win.startDragging());
  top.appendChild(drag);

  const mkIcon = (name: IconName, title: string, fn: () => void): HTMLElement => {
    const b = el("button", { class: "mini-icon-btn", title }) as HTMLButtonElement;
    b.innerHTML = icon(name, 15);
    b.addEventListener("click", fn);
    return b;
  };
  top.appendChild(mkIcon("expand", "Jendela penuh", () => void api.showMain()));
  top.appendChild(mkIcon("minus", "Sembunyi ke tray", () => void api.setMini(false)));
  card.appendChild(top);

  // Tiga tombol instan.
  const actions = el("div", { class: "mini-actions" });
  const defs: { icon: IconName; label: string; sub: string; act: PaperAction }[] = [
    { icon: "up", label: "Maju", sub: "1 baris", act: "fwd_line" },
    { icon: "down", label: "Mundur", sub: "1 baris", act: "rev_line" },
    { icon: "eject", label: "Feed", sub: "form feed", act: "ff" },
  ];
  for (const d of defs) {
    const b = el("button", { class: "mini-btn" }) as HTMLButtonElement;
    b.innerHTML = `${icon(d.icon, 20)}<span></span><small></small>`;
    (b.querySelector("span") as HTMLElement).textContent = d.label;
    (b.querySelector("small") as HTMLElement).textContent = d.sub;
    b.addEventListener("click", () => void paper(d.act));
    actions.appendChild(b);
  }
  card.appendChild(actions);
  mount.appendChild(card);

  // Nama printer efektif (tanpa status, hemat tempat).
  void api.getUiState().then((ui) => {
    const sel = ui.selection;
    drag.textContent =
      sel === "none" ? "(belum pilih)" : "named" in sel ? sel.named : `${sel.manual} (manual)`;
  });
}
