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

  // --- Feed custom (1/2 halaman) ---
  root.appendChild(sectionHeader("eject", "Feed custom"));
  const feedInfo = el("div", { class: "small weak" });
  feedInfo.textContent =
    "Jarak sekali-tekan tombol feed di widget & Beranda. Default 140mm ≈ 1/2 kwarto (cetak setengah → sobek → mundurkan pakai lagi).";
  root.appendChild(feedInfo);
  const feedRow = el("div", { class: "field-row" });
  const feedLab = el("label", {});
  feedLab.textContent = "Jarak feed (mm):";
  const feedInp = document.createElement("input");
  feedInp.type = "number";
  feedInp.min = "10";
  feedInp.max = "400";
  feedInp.step = "5";
  feedInp.value = String(store.get().feedMm);
  feedInp.className = "home-num";
  feedInp.addEventListener("change", () => void store.setFeedMm(Number(feedInp.value)));
  feedRow.append(feedLab, feedInp);
  root.appendChild(feedRow);
  root.appendChild(el("hr", { class: "hr" }));

  // --- Ukuran widget melayang ---
  root.appendChild(sectionHeader("expand", "Ukuran widget melayang"));
  const scaleInfo = el("div", { class: "small weak" });
  scaleInfo.textContent =
    "Atur besar-kecil widget (tersimpan, berlaku setelah restart juga). Tepi widget juga bisa di-drag manual untuk resize.";
  root.appendChild(scaleInfo);
  const presetRow = el("div", { class: "btn-row" });
  const presets: { label: string; scale: number }[] = [
    { label: "Mini", scale: 0.65 },
    { label: "Kecil", scale: 0.8 },
    { label: "Normal", scale: 1 },
    { label: "Besar", scale: 1.3 },
  ];
  for (const p of presets) {
    const b = el("button", { class: "btn" }) as HTMLButtonElement;
    const cur = store.get().miniScale;
    b.textContent = Math.abs(cur - p.scale) < 0.01 ? `● ${p.label}` : p.label;
    b.title = `${Math.round(p.scale * 100)}%`;
    b.addEventListener("click", () => void store.setMiniScale(p.scale));
    presetRow.appendChild(b);
  }
  root.appendChild(presetRow);
  const sliderRow = el("div", { class: "field-row" });
  const sliderLab = el("label", {});
  const sliderVal = el("span", { class: "small weak" });
  const slider = document.createElement("input");
  slider.type = "range";
  slider.min = "60";
  slider.max = "160";
  slider.step = "5";
  slider.value = String(Math.round(store.get().miniScale * 100));
  slider.setAttribute("aria-label", "Skala widget (%)");
  const paintSlider = (): void => {
    sliderVal.textContent = `${slider.value}%`;
    sliderLab.textContent = "Skala custom:";
  };
  paintSlider();
  slider.addEventListener("input", paintSlider);
  slider.addEventListener("change", () => void store.setMiniScale(Number(slider.value) / 100));
  sliderRow.append(sliderLab, slider, sliderVal);
  root.appendChild(sliderRow);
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
