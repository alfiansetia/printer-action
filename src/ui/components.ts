/* Factory komponen UI reusable. View dilarang merakit DOM mentah
 * untuk pola yang sudah ada di sini — pakai factory agar konsisten. */

import { icon, type IconName } from "./icons";
import type { PrinterDto } from "../api/backend";

/** Buat elemen dengan atribut + anak (string HTML aman-dari-kode kita). */
export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Record<string, string> = {},
  html = "",
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === "class") node.className = v;
    else node.setAttribute(k, v);
  }
  if (html) node.innerHTML = html;
  return node;
}

/** Judul seksi: [ikon] JUDUL. */
export function sectionHeader(iconName: IconName, title: string): HTMLElement {
  const h = el("div", { class: "section-head" });
  h.innerHTML = `${icon(iconName)}<h2></h2>`;
  h.querySelector("h2")!.textContent = title;
  return h;
}

export interface ActionButtonOpts {
  icon: IconName;
  label: string;
  hint?: string;
  primary?: boolean;
  title?: string;
  onClick: () => void;
}

/** Tombol aksi dua baris: label + hint kecil. */
export function actionButton(opts: ActionButtonOpts): HTMLButtonElement {
  const b = el("button", {
    class: `btn btn-big${opts.primary ? " btn-primary" : ""}`,
    ...(opts.title ? { title: opts.title } : {}),
  }) as HTMLButtonElement;
  b.innerHTML =
    `<span class="btn-label">${icon(opts.icon)}<span></span></span>` +
    (opts.hint ? `<span class="btn-hint"></span>` : "");
  (b.querySelector(".btn-label span:last-child") as HTMLElement).textContent = opts.label;
  if (opts.hint) (b.querySelector(".btn-hint") as HTMLElement).textContent = opts.hint;
  b.addEventListener("click", opts.onClick);
  return b;
}

/** Badge status printer. kind: ready|busy|paused|offline|paper|error. */
export function statusBadge(kind: string, text: string): HTMLElement {
  const s = el("span", { class: `badge badge-${kind}` });
  s.innerHTML = `<span class="dot"></span><span></span>`;
  (s.querySelector("span:last-child") as HTMLElement).textContent = text;
  return s;
}

/** Kartu ringkasan printer terpilih. */
export function printerSummaryCard(p: PrinterDto): HTMLElement {
  const card = el("div", { class: "card printer-summary" });
  card.innerHTML = `<div class="p-icon">${icon("printer", 24)}</div><div class="p-body"></div>`;
  const body = card.querySelector(".p-body") as HTMLElement;

  const nameRow = el("div", { class: "p-name" });
  nameRow.textContent = p.name + (p.jobs > 0 ? `  (antrean ${p.jobs})` : "");
  const detail = el("div", { class: "p-detail" });
  detail.textContent = p.detailLine;
  body.append(nameRow, detail, statusBadge(p.kind, p.statusText));
  return card;
}

/** Baris field label + kontrol. */
export function fieldRow(label: string, ...controls: HTMLElement[]): HTMLElement {
  const row = el("div", { class: "field-row" });
  const lab = el("label", {});
  lab.textContent = label;
  row.append(lab, ...controls);
  return row;
}

export function emptyState(message: string): HTMLElement {
  const d = el("div", { class: "empty" });
  d.textContent = message;
  return d;
}

/** Toast kanan-bawah, hilang otomatis 4 detik. */
export function toast(message: string, kind: "ok" | "err" | "info" = "info"): void {
  let host = document.getElementById("toast-host");
  if (!host) {
    host = el("div", { id: "toast-host" });
    document.body.appendChild(host);
  }
  const t = el("div", { class: `toast ${kind}` });
  t.textContent = message;
  host.appendChild(t);
  window.setTimeout(() => t.remove(), 4000);
}
