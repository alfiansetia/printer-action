/* Halaman Log: riwayat aksi dari %TEMP%\printer-action.log. */

import { api } from "../api/backend";
import { el } from "../ui/components";
import { icon } from "../ui/icons";

function tagFor(line: string): { cls: string; tag: string } {
  if (line.includes("[OK]")) return { cls: "tag-ok", tag: "OK" };
  if (line.includes("[GAGAL]") || line.includes("Peringatan")) return { cls: "tag-err", tag: "!!" };
  return { cls: "tag-info", tag: "••" };
}

export function renderLog(root: HTMLElement): () => void {
  const head = el("div", { class: "page-head" });
  const h1 = el("h1", {});
  h1.innerHTML = `${icon("list", 22)}<span>Log aktivitas</span>`;
  const sub = el("p", {});
  sub.textContent = "Riwayat aksi dan status pengiriman printer.";
  head.append(h1, sub);
  root.append(head);

  const row = el("div", { class: "field-row" });
  const refreshBtn = el("button", { class: "btn" }) as HTMLButtonElement;
  refreshBtn.innerHTML = `${icon("refresh", 15)}<span>Muat ulang</span>`;
  const autoLab = el("label", { class: "check-row" });
  const auto = document.createElement("input");
  auto.type = "checkbox";
  auto.checked = true;
  const autoTxt = el("span", { class: "small" });
  autoTxt.textContent = "Otomatis (2 dtk)";
  autoLab.append(auto, autoTxt);
  row.append(refreshBtn, autoLab);
  root.appendChild(row);

  const list = el("div", { class: "log-list" });
  root.appendChild(list);

  let timer = 0;
  async function load(): Promise<void> {
    try {
      const raw = await api.getLog();
      const rows = raw.split("\n").filter(Boolean).reverse().slice(0, 300);
      list.innerHTML = "";
      if (rows.length === 0) {
        const d = el("div", { class: "weak" });
        d.textContent = "Belum ada aktivitas.";
        list.appendChild(d);
        return;
      }
      for (const line of rows) {
        const { cls, tag } = tagFor(line);
        const r = el("div", { class: "log-row" });
        const t = el("span", { class: cls });
        t.textContent = `[${tag}]`;
        const m = el("span", {});
        m.textContent = line;
        r.append(t, m);
        list.appendChild(r);
      }
    } catch {
      /* abaikan */
    }
  }

  refreshBtn.addEventListener("click", () => void load());
  void load();
  timer = window.setInterval(() => {
    if (auto.checked) void load();
  }, 2000);

  return () => window.clearInterval(timer);
}
