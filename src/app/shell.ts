/* Kerangka jendela utama: sidebar navigasi + router halaman.
 * Halaman dirender oleh modul views/*; shell hanya menyediakan
 * slot konten + tema + toast + daftar printer ringkas. */

import { getVersion } from "@tauri-apps/api/app";
import { store } from "../state/store";
import { el } from "../ui/components";
import { icon, type IconName } from "../ui/icons";
import { renderHome } from "../views/home";
import { renderSettings } from "../views/settings";
import { renderLog } from "../views/log";

export type Page = "home" | "settings" | "log";

const NAV: { id: Page; icon: IconName; label: string }[] = [
  { id: "home", icon: "home", label: "Beranda" },
  { id: "settings", icon: "gear", label: "Pengaturan" },
  { id: "log", icon: "list", label: "Log aktivitas" },
];

let current: Page = "home";
let cleanup: (() => void) | null = null;

/** Terapkan tema: auto (ikut OS) / light / dark. */
export function applyTheme(mode: string): void {
  document.documentElement.dataset.theme = mode;
  try {
    localStorage.setItem("pa-theme", mode);
  } catch {
    /* abaikan */
  }
}

export function currentTheme(): string {
  try {
    return localStorage.getItem("pa-theme") ?? "auto";
  } catch {
    return "auto";
  }
}

function renderPage(): void {
  cleanup?.();
  cleanup = null;
  const content = document.getElementById("page-content")!;
  content.innerHTML = "";
  document
    .querySelectorAll(".nav-item")
    .forEach((b) => b.classList.toggle("active", (b as HTMLElement).dataset.page === current));
  if (current === "home") cleanup = renderHome(content);
  else if (current === "settings") cleanup = renderSettings(content);
  else cleanup = renderLog(content);
}

function navItem(id: Page, iconName: IconName, label: string): HTMLButtonElement {
  const b = el("button", { class: "nav-item", "data-page": id }) as HTMLButtonElement;
  b.innerHTML = `${icon(iconName)}<span></span>`;
  (b.querySelector("span") as HTMLElement).textContent = label;
  b.addEventListener("click", () => {
    current = id;
    renderPage();
  });
  return b;
}

export function bootShell(mount: HTMLElement): void {
  applyTheme(currentTheme());

  const shell = el("div", { class: "app-shell" });
  const side = el("aside", { class: "sidebar" });

  const brand = el("div", { class: "brand" });
  brand.innerHTML =
    `<span class="brand-icon">${icon("printer", 18)}</span>` +
    `<span><strong>Printer Action</strong><small>Tombol virtual ESC/P</small></span>`;
  side.appendChild(brand);

  const navLabel = el("div", { class: "nav-label" });
  navLabel.textContent = "Navigasi";
  side.appendChild(navLabel);
  for (const n of NAV) side.appendChild(navItem(n.id, n.icon, n.label));

  const sideFoot = el("div", { class: "side-foot" });
  sideFoot.innerHTML = `<span id="side-printers">… printer</span><span>Tray aktif • X = sembunyi</span><span id="app-version" class="faint small"></span>`;
  side.appendChild(sideFoot);

  const content = el("main", { class: "content", id: "page-content" });
  shell.append(side, content);
  mount.appendChild(shell);

  store.subscribe((s) => {
    const elCount = document.getElementById("side-printers");
    if (elCount) elCount.textContent = `${s.printers.length} printer terdeteksi`;
    // Render ulang hanya bila halaman butuh data segar dan bukan sedang mengetik.
    const typing = document.activeElement?.tagName === "INPUT";
    if (!typing) renderPage();
  });

  void store.load();
  void getVersion()
    .then((v) => {
      const ver = document.getElementById("app-version");
      if (ver) ver.textContent = `v${v}`;
    })
    .catch(() => {
      /* abaikan: versi tetap kosong */
    });
  renderPage();
}
