/* Jembatan typed ke command Rust (lihat src-tauri/src/commands.rs).
 * Satu-satunya file yang boleh import "@tauri-apps/api". */

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type PrinterKind = "ready" | "busy" | "paused" | "offline" | "paper" | "error";

export interface PrinterDto {
  name: string;
  port: string;
  driver: string;
  statusText: string;
  detailLine: string;
  debugLine: string;
  jobs: number;
  kind: PrinterKind;
  isReady: boolean;
  isDefault: boolean;
}

/** Bentuk serialisasi enum Selection Rust (externally tagged). */
export type Selection = { named: string } | { manual: string } | "none";

export interface HotkeyDto {
  combo: string;
  desc: string;
}

export interface UiState {
  selection: Selection;
  mm: number;
  nLines: number;
  hotkeyEnabled: boolean;
  hotkeys: HotkeyDto[];
  miniVisible: boolean;
  miniScale: number;
  feedMm: number;
}

export interface PaperResult {
  ok: boolean;
  message: string;
  bytes: number;
  hex: string;
}

export type PaperAction =
  | "fwd_line"
  | "rev_line"
  | "ff"
  | "fwd_mm"
  | "rev_mm"
  | "fwd_n"
  | "rev_n"
  | "fwd_feed"
  | "rev_feed";

export function selKind(sel: Selection): "named" | "manual" | "none" {
  if (sel === "none") return "none";
  return "named" in sel ? "named" : "manual";
}

export function selName(sel: Selection): string {
  if (sel === "none") return "";
  return "named" in sel ? sel.named : sel.manual;
}

/** Boleh kirim aksi kertas? false bila belum pilih / nama kosong /
 * printer terdaftar tapi tidak READY (offline/kertas habis/error).
 * Manual yang tak terdaftar di Windows tetap diizinkan (blind send,
 * fallback saat daftar kosong) — backend yang menolak bila gagal kirim. */
export function canPrintTarget(sel: Selection, printers: PrinterDto[]): boolean {
  if (sel === "none") return false;
  const name = selName(sel).trim();
  if (!name) return false;
  const found = printers.find((p) => p.name.toLowerCase() === name.toLowerCase());
  if (!found) return selKind(sel) === "manual";
  return found.isReady;
}

export const api = {
  listPrinters(): Promise<PrinterDto[]> {
    return invoke("list_printers");
  },
  getUiState(): Promise<UiState> {
    return invoke("get_ui_state");
  },
  setSelection(kind: "named" | "manual" | "none", name: string): Promise<UiState> {
    return invoke("set_selection", { kind, name });
  },
  setMm(mm: number): Promise<void> {
    return invoke("set_mm", { mm });
  },
  setNLines(n: number): Promise<void> {
    return invoke("set_n_lines", { n });
  },
  autoSelect(): Promise<UiState> {
    return invoke("auto_select");
  },
  setHotkeyEnabled(enabled: boolean): Promise<void> {
    return invoke("set_hotkey_enabled", { enabled });
  },
  setMiniScale(scale: number): Promise<number> {
    return invoke("set_mini_scale", { scale });
  },
  setFeedMm(feedMm: number): Promise<number> {
    return invoke("set_feed_mm", { feedMm });
  },
  paper(action: PaperAction): Promise<PaperResult> {
    return invoke("paper", { action });
  },
  getLog(): Promise<string> {
    return invoke("get_log");
  },
  clearLog(): Promise<string> {
    return invoke("clear_log");
  },
  showMain(): Promise<void> {
    return invoke("show_main");
  },
  setMini(visible: boolean): Promise<void> {
    return invoke("set_mini", { visible });
  },
  onPaperDone(cb: (r: PaperResult) => void): Promise<UnlistenFn> {
    return listen<PaperResult>("paper-done", (e) => cb(e.payload));
  },
  onMiniChanged(cb: (v: boolean) => void): Promise<UnlistenFn> {
    return listen<boolean>("mini-changed", (e) => cb(e.payload));
  },
  onMiniScale(cb: (v: number) => void): Promise<UnlistenFn> {
    return listen<number>("mini-scale", (e) => cb(e.payload));
  },
};
