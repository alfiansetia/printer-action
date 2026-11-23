/* Halaman Beranda: pilih printer, aksi cepat, micro-feed, multi-baris. */

import { selKind, type PaperAction } from "../api/backend";
import { store } from "../state/store";
import {
  actionButton,
  el,
  emptyState,
  fieldRow,
  printerSummaryCard,
  sectionHeader,
} from "../ui/components";
import { icon } from "../ui/icons";

function printerPicker(): HTMLElement {
  const wrap = el("div");
  const s = store.get();

  const row = el("div", { class: "printer-pick" });
  const lab = el("label", {});
  lab.textContent = "Pilih:";
  row.appendChild(lab);

  if (s.printers.length === 0) {
    const warn = el("span", { class: "badge badge-error" });
    warn.textContent = "tidak terdeteksi";
    row.appendChild(warn);
  } else if (selKind(s.selection) === "named" || s.selection === "none") {
    const sel = document.createElement("select");
    sel.setAttribute("aria-label", "Printer");
    const cur = s.selection === "none" ? "" : (s.selection as { named: string }).named;
    const empty = document.createElement("option");
    empty.value = "";
    empty.textContent = "- pilih -";
    sel.appendChild(empty);
    for (const p of s.printers) {
      const o = document.createElement("option");
      o.value = p.name;
      o.textContent = `${p.isReady ? "●" : "○"} ${p.name}  [${p.statusText}]`;
      if (p.name === cur) o.selected = true;
      sel.appendChild(o);
    }
    sel.addEventListener("change", () => {
      void store.selectNamed(sel.value);
    });
    row.appendChild(sel);
  }

  const refresh = el("button", { class: "btn" }) as HTMLButtonElement;
  refresh.innerHTML = `${icon("refresh", 15)}<span>Refresh</span>`;
  refresh.addEventListener("click", () => void store.refreshPrinters());
  row.appendChild(refresh);
  wrap.appendChild(row);

  // Kartu ringkasan printer terpilih.
  if (selKind(s.selection) === "named" && s.selection !== "none") {
    const name = (s.selection as { named: string }).named;
    const p = s.printers.find((x) => x.name === name);
    if (p) {
      wrap.appendChild(printerSummaryCard(p));
      if (!p.isReady) {
        const note = el("div", { class: "small weak" });
        note.textContent = `${p.statusText} — tombol aksi dikunci sampai printer READY.`;
        wrap.appendChild(note);
      }
    }
  }

  // Mode ketik manual.
  const manualRow = el("div", { class: "field-row" });
  const check = document.createElement("input");
  check.type = "checkbox";
  check.checked = store.manualActive();
  check.id = "manual-check";
  const checkLab = el("label", { for: "manual-check", class: "check-row" });
  checkLab.textContent = "Ketik nama manual";
  manualRow.append(check, checkLab);
  if (store.manualActive()) {
    const inp = document.createElement("input");
    inp.type = "text";
    inp.placeholder = "Nama persis di Settings Windows";
    inp.value = store.selectedName();
    inp.style.width = "260px";
    inp.addEventListener("change", () => void store.setManualName(inp.value));
    manualRow.appendChild(inp);
  }
  check.addEventListener("change", () => void store.setManualMode(check.checked));
  wrap.appendChild(manualRow);
  return wrap;
}

function quickActions(): HTMLElement {
  const wrap = el("div");
  wrap.appendChild(sectionHeader("up", "Aksi cepat"));
  const locked = !store.canPrint();
  const row = el("div", { class: "btn-row" });
  const defs: { icon: "up" | "down" | "eject"; label: string; hint: string; act: PaperAction }[] = [
    { icon: "up", label: "Maju 1 baris", hint: "LF  (Ctrl+Alt+Up)", act: "fwd_line" },
    { icon: "down", label: "Mundur 1 baris", hint: "ESC j  (Ctrl+Alt+Down)", act: "rev_line" },
    { icon: "eject", label: "Form Feed", hint: "Eject  (Ctrl+Alt+Right)", act: "ff" },
  ];
  for (const d of defs) {
    const b = actionButton({ icon: d.icon, label: d.label, hint: d.hint, primary: true, onClick: () => void store.doPaper(d.act) }) as HTMLButtonElement;
    if (locked) {
      b.disabled = true;
      b.title = "Terkunci: printer offline / belum dipilih";
    }
    row.appendChild(b);
  }
  wrap.appendChild(row);
  if (locked) wrap.appendChild(lockedNote());
  return wrap;
}

function lockedNote(): HTMLElement {
  const note = el("div", { class: "small weak" });
  note.textContent = "Terkunci: printer offline / belum dipilih — tombol aktif lagi saat printer READY.";
  return note;
}

function microFeed(): HTMLElement {
  const wrap = el("div");
  wrap.appendChild(sectionHeader("minus", "Micro-feed presisi (mm)"));
  const s = store.get();
  const row = fieldRow("Jarak:");
  const inp = document.createElement("input");
  inp.type = "number";
  inp.min = "0.5";
  inp.max = "200";
  inp.step = "0.5";
  inp.value = String(s.mm);
  inp.style.width = "110px";
  inp.addEventListener("change", () => void store.setMm(Number(inp.value)));
  const steps = el("span", { class: "small weak" });
  steps.textContent = `= ${Math.round((s.mm / 25.4) * 216)} step (1/216")`;
  row.append(inp, steps);
  wrap.appendChild(row);

  const btns = el("div", { class: "btn-row" });
  const locked = !store.canPrint();
  const lockTitle = "Terkunci: printer offline / belum dipilih";
  const bu = actionButton({ icon: "up", label: `Maju ${s.mm} mm`, hint: "ESC J", onClick: () => void store.doPaper("fwd_mm") }) as HTMLButtonElement;
  const bd = actionButton({ icon: "down", label: `Mundur ${s.mm} mm`, hint: "ESC j", onClick: () => void store.doPaper("rev_mm") }) as HTMLButtonElement;
  if (locked) {
    bu.disabled = true;
    bu.title = lockTitle;
    bd.disabled = true;
    bd.title = lockTitle;
  }
  btns.append(bu, bd);
  wrap.appendChild(btns);
  if (locked) wrap.appendChild(lockedNote());
  return wrap;
}

function multiLine(): HTMLElement {
  const wrap = el("div");
  wrap.appendChild(sectionHeader("plus", "Multi-baris"));
  const s = store.get();
  const row = fieldRow("Jumlah:");
  const inp = document.createElement("input");
  inp.type = "number";
  inp.min = "1";
  inp.max = "200";
  inp.step = "1";
  inp.value = String(s.nLines);
  inp.style.width = "90px";
  inp.addEventListener("change", () => void store.setNLines(Number(inp.value)));
  const b1 = el("button", { class: "btn" }) as HTMLButtonElement;
  b1.textContent = `Maju ${s.nLines} baris`;
  b1.addEventListener("click", () => void store.doPaper("fwd_n"));
  const b2 = el("button", { class: "btn" }) as HTMLButtonElement;
  b2.textContent = `Mundur ${s.nLines} baris`;
  b2.addEventListener("click", () => void store.doPaper("rev_n"));
  const locked = !store.canPrint();
  if (locked) {
    b1.disabled = true;
    b1.title = "Terkunci: printer offline / belum dipilih";
    b2.disabled = true;
    b2.title = "Terkunci: printer offline / belum dipilih";
  }
  row.append(inp, b1, b2);
  wrap.appendChild(row);
  if (locked) wrap.appendChild(lockedNote());
  return wrap;
}

function statusBlock(): HTMLElement {
  const s = store.get();
  const wrap = el("div");
  const hr = el("hr", { class: "hr" });
  wrap.appendChild(hr);
  if (s.status) {
    const line = el("div", { class: `status-line ${s.status.ok ? "ok" : "err"}` });
    line.textContent = `Status: ${s.status.message}`;
    wrap.appendChild(line);
  }
  const note = el("div", { class: "small weak" });
  note.textContent = "Riwayat pengiriman tersimpan di %TEMP%\\printer-action.log";
  wrap.appendChild(note);
  return wrap;
}

/** Render Beranda. Kembalikan fungsi cleanup (tidak ada di sini). */
export function renderHome(root: HTMLElement): () => void {
  const head = el("div", { class: "page-head" });
  const h1 = el("h1", {});
  h1.innerHTML = `${icon("printer", 22)}<span>Printer Action — Dot Matrix</span>`;
  const sub = el("p", {});
  sub.textContent = "Tombol virtual maju / mundur kertas (pengganti tombol LF/FF/Load di printer).";
  head.append(h1, sub);
  root.append(head);

  const s = store.get();
  const secPrinter = sectionHeader("printer", `Printer (${s.printers.length} terdeteksi, ${s.printers.filter((p) => p.isReady).length} ready)`);
  root.append(secPrinter);

  if (s.loading) {
    const l = el("div", { class: "weak" });
    l.textContent = "Memuat daftar printer…";
    root.append(l);
  } else if (s.printers.length === 0 && !store.manualActive()) {
    root.append(emptyState("Tidak ada printer terdeteksi. Klik Refresh atau ketik nama manual."));
  }
  root.append(printerPicker(), quickActions(), microFeed(), multiLine(), statusBlock());

  const foot = el("div", { class: "small weak" });
  foot.textContent =
    "Catatan LX-310: Mundur (ESC j) hanya jalan di mode Tractor (kertas continuous), tidak jalan di mode Friction. Itu batasan firmware Epson, bukan bug app.";
  root.append(el("hr", { class: "hr" }), foot);

  // Pantau status live: kunci/buka tombol saat printer offline ↔ READY.
  // renderPage memanggil cleanup tiap render ulang, jadi tidak bocor.
  const timer = window.setInterval(() => {
    if (document.activeElement?.tagName !== "INPUT") void store.refreshPrinters();
  }, 3000);
  return () => window.clearInterval(timer);
}
