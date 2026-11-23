/* Halaman Pengaturan: hotkey, printer manual, tema, jendela & tray. */

import { getVersion } from "@tauri-apps/api/app";
import { store } from "../state/store";
import { el, sectionHeader } from "../ui/components";
import { icon } from "../ui/icons";
import { applyTheme, currentTheme } from "../app/shell";

export function renderSettings(root: HTMLElement): () => void {
  const head = el("div", { class: "page-head" });
  const h1 = el("h1", {});
  h1.innerHTML = `${icon("gear", 22)}<span>Pengaturan</span>`;
  const sub = el("p", {});
  sub.textContent = "Preferensi aplikasi dan pintasan keyboard.";
  head.append(h1, sub);
  root.append(head);

  // --- Hotkey global ---
  root.appendChild(sectionHeader("keyboard", "Hotkey global"));
  const s = store.get();
  const checkRow = el("label", { class: "check-row" });
  const check = document.createElement("input");
  check.type = "checkbox";
  check.checked = s.hotkeyEnabled;
  check.addEventListener("change", () => void store.setHotkeyEnabled(check.checked));
  const checkTxt = el("span", {});
  checkTxt.textContent = "Aktifkan hotkey global (berlaku walau jendela tidak fokus)";
  checkRow.append(check, checkTxt);
  root.appendChild(checkRow);

  const table = document.createElement("table");
  table.className = "hotkey-table";
  for (const h of s.hotkeys) {
    const tr = document.createElement("tr");
    const tdK = document.createElement("td");
    const kbd = el("kbd", {});
    kbd.textContent = h.combo;
    tdK.appendChild(kbd);
    const tdD = document.createElement("td");
    tdD.textContent = h.desc;
    tr.append(tdK, tdD);
    table.appendChild(tr);
  }
  root.appendChild(table);
  root.appendChild(el("hr", { class: "hr" }));

  // --- Printer ---
  root.appendChild(sectionHeader("printer", "Pemilihan printer"));
  const manualRow = el("label", { class: "check-row" });
  const mCheck = document.createElement("input");
  mCheck.type = "checkbox";
  mCheck.checked = store.manualActive();
  mCheck.addEventListener("change", () => void store.setManualMode(mCheck.checked));
  const mTxt = el("span", {});
  mTxt.textContent = "Ketik nama printer manual";
  manualRow.append(mCheck, mTxt);
  root.appendChild(manualRow);
  const mNote = el("div", { class: "small weak" });
  mNote.textContent = "Gunakan nama persis seperti di Settings Windows > Bluetooth & devices > Printers.";
  root.appendChild(mNote);
  root.appendChild(el("hr", { class: "hr" }));

  // --- Tampilan ---
  root.appendChild(sectionHeader("home", "Tampilan"));
  const themeRow = el("div", { class: "field-row" });
  const themeLab = el("label", {});
  themeLab.textContent = "Tema:";
  const themeSel = document.createElement("select");
  for (const [v, t] of [["auto", "Otomatis (ikut Windows)"], ["light", "Terang"], ["dark", "Gelap"]] as const) {
    const o = document.createElement("option");
    o.value = v;
    o.textContent = t;
    if (v === currentTheme()) o.selected = true;
    themeSel.appendChild(o);
  }
  themeSel.addEventListener("change", () => applyTheme(themeSel.value));
  themeRow.append(themeLab, themeSel);
  root.appendChild(themeRow);
  root.appendChild(el("hr", { class: "hr" }));

  // --- Jendela & tray ---
  root.appendChild(sectionHeader("tray", "Jendela & tray"));
  const info = el("div", { class: "small weak" });
  info.textContent =
    "Saat dibuka hanya widget melayang yang tampil; window utama ada di tray. " +
    "Tombol X menyembunyikan window utama ke tray. Widget bisa diaktifkan dari menu tray atau Ctrl+Alt+M.";
  root.appendChild(info);
  const miniBtn = el("button", { class: "btn" }) as HTMLButtonElement;
  miniBtn.textContent = s.miniVisible ? "Tutup widget melayang" : "Buka widget melayang";
  miniBtn.addEventListener("click", () => void store.setMini(!store.get().miniVisible));
  root.appendChild(miniBtn);
  root.appendChild(el("hr", { class: "hr" }));

  // Versi aplikasi (dari tauri.conf.json).
  const verRow = el("div", { class: "small faint" });
  verRow.textContent = "Versi …";
  root.appendChild(verRow);
  void getVersion()
    .then((v) => {
      verRow.textContent = `Printer Action v${v}`;
    })
    .catch(() => {
      verRow.textContent = "Printer Action";
    });

  return () => {};
}
