/* Beranda: 1 kartu status printer di atas, grid kartu aksi di bawah.
 * Tombol aksi dikunci saat printer offline / belum dipilih. */

import type { PaperAction } from "../api/backend";
import { store } from "../state/store";
import { actionButton, el, emptyState, statusBadge } from "../ui/components";
import { icon } from "../ui/icons";

const LOCK_TITLE = "Terkunci: printer offline / belum dipilih";

function bigButton(d: { icon: "up" | "down" | "eject"; label: string; hint: string; act: PaperAction }): HTMLButtonElement {
  const b = actionButton({
    icon: d.icon,
    label: d.label,
    hint: d.hint,
    primary: true,
    onClick: () => void store.doPaper(d.act),
  }) as HTMLButtonElement;
  if (!store.canPrint()) {
    b.disabled = true;
    b.title = LOCK_TITLE;
  }
  return b;
}

/** Kartu status: nama + badge + detail + pemilih + mode manual + banner kunci. */
function statusCard(): HTMLElement {
  const s = store.get();
  const card = el("section", { class: "card home-status" });

  // Kepala: ikon + nama + badge status.
  const head = el("div", { class: "home-printer-head" });
  const pic = el("div", { class: "home-picon" });
  pic.innerHTML = icon("printer", 22);
  const meta = el("div", { class: "home-printer-meta" });
  const nameRow = el("div", { class: "home-name-row" });
  const nameEl = el("span", { class: "home-printer-name" });

  const sel = s.selection;
  const manual = store.manualActive();
  const curName = store.selectedName().trim();
  const found = curName
    ? s.printers.find((p) => p.name.toLowerCase() === curName.toLowerCase())
    : undefined;

  let badge: HTMLElement;
  if (!curName) {
    nameEl.textContent = "Belum pilih printer";
    badge = el("span", { class: "badge badge-offline" });
    badge.textContent = "BELUM PILIH";
  } else if (found) {
    nameEl.textContent = found.name;
    badge = statusBadge(found.kind, found.statusText);
  } else if (manual) {
    nameEl.textContent = curName;
    badge = el("span", { class: "badge badge-offline" });
    badge.textContent = "MANUAL";
  } else {
    nameEl.textContent = curName;
    badge = el("span", { class: "badge badge-error" });
    badge.textContent = "HILANG";
  }
  pic.classList.toggle("is-off", !store.canPrint());
  nameRow.append(nameEl, badge);

  const detail = el("div", { class: "home-printer-detail" });
  if (found) {
    const readyCount = s.printers.filter((p) => p.isReady).length;
    detail.textContent = `${found.detailLine}  •  ${readyCount}/${s.printers.length} ready`;
  } else if (s.printers.length > 0 && !manual) {
    detail.textContent = "Pilih printer di bawah, atau aktifkan mode manual.";
  } else {
    detail.textContent = "Ketik nama persis seperti di Settings Windows.";
  }
  meta.append(nameRow, detail);
  head.append(pic, meta);
  card.appendChild(head);

  // Pemilih printer + refresh.
  const pick = el("div", { class: "home-pick" });
  if (!manual) {
    if (s.printers.length === 0) {
      const warn = el("span", { class: "badge badge-error" });
      warn.textContent = "tidak terdeteksi";
      pick.appendChild(warn);
    } else {
      const dropdown = document.createElement("select");
      dropdown.setAttribute("aria-label", "Printer");
      const empty = document.createElement("option");
      empty.value = "";
      empty.textContent = "- pilih printer -";
      dropdown.appendChild(empty);
      for (const p of s.printers) {
        const o = document.createElement("option");
        o.value = p.name;
        o.textContent = `${p.isReady ? "●" : "○"} ${p.name}  [${p.statusText}]`;
        if (sel !== "none" && "named" in sel && sel.named === p.name) o.selected = true;
        dropdown.appendChild(o);
      }
      dropdown.addEventListener("change", () => {
        void store.selectNamed(dropdown.value);
      });
      pick.appendChild(dropdown);
    }
  }
  const refresh = el("button", { class: "btn" }) as HTMLButtonElement;
  refresh.innerHTML = `${icon("refresh", 15)}<span>Refresh</span>`;
  refresh.addEventListener("click", () => void store.refreshPrinters());
  pick.appendChild(refresh);
  card.appendChild(pick);

  // Mode manual (compact, satu baris).
  const manRow = el("label", { class: "home-manual" });
  const check = document.createElement("input");
  check.type = "checkbox";
  check.checked = manual;
  check.addEventListener("change", () => void store.setManualMode(check.checked));
  const checkTxt = el("span", {});
  checkTxt.textContent = "Nama manual";
  manRow.append(check, checkTxt);
  if (manual) {
    const inp = document.createElement("input");
    inp.type = "text";
    inp.placeholder = "Nama persis di Settings Windows";
    inp.value = store.selectedName();
    inp.addEventListener("change", () => void store.setManualName(inp.value));
    manRow.appendChild(inp);
  }
  card.appendChild(manRow);

  // Satu banner kunci (dulu muncul 3× di tiap seksi).
  if (!store.canPrint()) {
    const lock = el("div", { class: "home-lock" });
    lock.innerHTML = `${icon("warn", 15)}<span></span>`;
    (lock.querySelector("span") as HTMLElement).textContent =
      "Terkunci: printer offline / belum dipilih — tombol aktif lagi saat printer READY.";
    card.appendChild(lock);
  }
  return card;
}

/** Grid 3 kartu aksi: gerak kertas (full) + presisi mm + multi-baris. */
function actionsGrid(): HTMLElement {
  const s = store.get();
  const grid = el("div", { class: "home-grid" });

  const move = el("section", { class: "card home-card home-span" });
  move.innerHTML = `<h2></h2>`;
  (move.querySelector("h2") as HTMLElement).innerHTML = `${icon("up", 16)}<span>Gerak kertas</span>`;
  const row = el("div", { class: "btn-row" });
  // Hanya langkah kecil + eject maju. Mundur halaman-penuh dihapus:
  // bablas & mencopot kertas tractor (batasan fisik, bukan bug).
  const defs: { icon: "up" | "down" | "eject"; label: string; hint: string; act: PaperAction; warn?: string }[] = [
    { icon: "up", label: "Maju 1 baris", hint: "LF  (Ctrl+Alt+Up)", act: "fwd_line" },
    { icon: "down", label: "Mundur 1 baris", hint: "ESC j  (Ctrl+Alt+Down)", act: "rev_line" },
    { icon: "eject", label: "Eject 1 halaman", hint: "FF  (Ctrl+Alt+Right)", act: "ff", warn: "Eject 1 halaman penuh (panjang ikut setting printer) — jangan dipakai untuk alignment" },
  ];
  for (const d of defs) {
    const b = bigButton(d);
    if (d.warn && !b.disabled) b.title = d.warn;
    row.appendChild(b);
  }
  move.appendChild(row);
  grid.appendChild(move);

  const mm = el("section", { class: "card home-card" });
  (mm as HTMLElement).innerHTML = `<h2></h2>`;
  (mm.querySelector("h2") as HTMLElement).innerHTML = `${icon("minus", 16)}<span>Presisi (mm)</span>`;
  const mmRow = el("div", { class: "btn-row" });
  const mmInp = document.createElement("input");
  mmInp.type = "number";
  mmInp.min = "0.5";
  mmInp.max = "200";
  mmInp.step = "0.5";
  mmInp.value = String(s.mm);
  mmInp.className = "home-num";
  mmInp.setAttribute("aria-label", "Jarak (mm)");
  mmInp.addEventListener("change", () => void store.setMm(Number(mmInp.value)));
  mmRow.appendChild(mmInp);
  const steps = el("span", { class: "home-step" });
  steps.textContent = `= ${Math.round((s.mm / 25.4) * 216)} step`;
  mm.append(mmRow, steps);
  const mmBtns = el("div", { class: "btn-row" });
  mmBtns.append(
    bigButton({ icon: "up", label: `Maju ${s.mm} mm`, hint: "ESC J", act: "fwd_mm" }),
    bigButton({ icon: "down", label: `Mundur ${s.mm} mm`, hint: "ESC j", act: "rev_mm" }),
  );
  mm.appendChild(mmBtns);
  grid.appendChild(mm);

  const ml = el("section", { class: "card home-card" });
  (ml as HTMLElement).innerHTML = `<h2></h2>`;
  (ml.querySelector("h2") as HTMLElement).innerHTML = `${icon("plus", 16)}<span>Multi-baris</span>`;
  const mlRow = el("div", { class: "btn-row" });
  const mlInp = document.createElement("input");
  mlInp.type = "number";
  mlInp.min = "1";
  mlInp.max = "200";
  mlInp.step = "1";
  mlInp.value = String(s.nLines);
  mlInp.className = "home-num";
  mlInp.setAttribute("aria-label", "Jumlah baris");
  mlInp.addEventListener("change", () => void store.setNLines(Number(mlInp.value)));
  mlRow.appendChild(mlInp);
  ml.appendChild(mlRow);
  const mlBtns = el("div", { class: "btn-row" });
  const b1 = bigButton({ icon: "up", label: `Maju ${s.nLines}`, hint: "baris", act: "fwd_n" });
  const b2 = bigButton({ icon: "down", label: `Mundur ${s.nLines}`, hint: "baris", act: "rev_n" });
  mlBtns.append(b1, b2);
  ml.appendChild(mlBtns);
  grid.appendChild(ml);

  // Feed custom: jarak sekali-tekan untuk alur 1/2 halaman
  // (cetak setengah → sobek → mundurkan pakai lagi). Tombol yang sama
  // ada di widget. Default 140mm ≈ 1/2 kwarto.
  const feed = el("section", { class: "card home-card home-span" });
  (feed as HTMLElement).innerHTML = `<h2></h2>`;
  (feed.querySelector("h2") as HTMLElement).innerHTML = `${icon("eject", 16)}<span>Feed custom (1/2 halaman)</span>`;
  const feedRow = el("div", { class: "btn-row" });
  const feedInp = document.createElement("input");
  feedInp.type = "number";
  feedInp.min = "10";
  feedInp.max = "400";
  feedInp.step = "5";
  feedInp.value = String(s.feedMm);
  feedInp.className = "home-num";
  feedInp.setAttribute("aria-label", "Jarak feed (mm)");
  feedInp.addEventListener("change", () => void store.setFeedMm(Number(feedInp.value)));
  feedRow.appendChild(feedInp);
  const feedSteps = el("span", { class: "home-step" });
  feedSteps.textContent = `mm  •  ≈ ${(s.feedMm / 4.233).toFixed(0)} baris  •  dipakai tombol feed widget`;
  feed.append(feedRow, feedSteps);
  const feedBtns = el("div", { class: "btn-row" });
  feedBtns.append(
    bigButton({ icon: "up", label: `Maju ${s.feedMm} mm`, hint: "feed custom", act: "fwd_feed" }),
    bigButton({ icon: "down", label: `Mundur ${s.feedMm} mm`, hint: "1/2 halaman", act: "rev_feed" }),
  );
  feed.appendChild(feedBtns);
  grid.appendChild(feed);

  return grid;
}

function statusBlock(): HTMLElement {
  const s = store.get();
  const wrap = el("div", { class: "home-status-line" });
  if (s.status) {
    const line = el("div", { class: `status-line ${s.status.ok ? "ok" : "err"}` });
    line.textContent = `Status: ${s.status.message}`;
    wrap.appendChild(line);
  }
  return wrap;
}

/** Render Beranda. Kembalikan fungsi cleanup (interval pantau status). */
export function renderHome(root: HTMLElement): () => void {
  const head = el("div", { class: "page-head" });
  const h1 = el("h1", {});
  h1.innerHTML = `${icon("printer", 22)}<span>Beranda</span>`;
  const sub = el("p", {});
  sub.textContent = "Tombol virtual maju / mundur kertas (pengganti LF/FF/Load di printer).";
  head.append(h1, sub);
  root.append(head);

  const s = store.get();
  if (s.loading) {
    const l = el("div", { class: "weak" });
    l.textContent = "Memuat daftar printer…";
    root.append(l);
  } else {
    if (s.printers.length === 0 && !store.manualActive()) {
      root.append(emptyState("Tidak ada printer terdeteksi. Klik Refresh atau ketik nama manual."));
    }
    root.append(statusCard(), actionsGrid(), statusBlock());
  }

  const foot = el("div", { class: "small weak home-foot" });
  foot.textContent =
    "LX-310: Mundur (ESC j) hanya jalan di mode Tractor, tidak di mode Friction (batasan firmware Epson). " +
    "Untuk alignment pakai 1 baris / N baris / mm saja — jangan mundur jauh, kertas tractor bisa copot. " +
    "Eject (FF) selalu 1 halaman penuh ikut setting printer. Riwayat: %TEMP%\\printer-action.log";
  root.append(foot);

  // Pantau status live: kunci/buka tombol saat printer offline ↔ READY.
  // renderPage memanggil cleanup tiap render ulang, jadi tidak bocor.
  const timer = window.setInterval(() => {
    if (document.activeElement?.tagName !== "INPUT") void store.refreshPrinters();
  }, 3000);
  return () => window.clearInterval(timer);
}
