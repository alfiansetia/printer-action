/* Store kecil: state + subscribe. Satu-satunya tempat yang
 * memanggil API backend untuk window utama. View cukup subscribe
 * lalu render ulang (render function murni, tanpa fetch sendiri). */

import {
  api,
  canPrintTarget,
  selKind,
  selName,
  type HotkeyDto,
  type PaperAction,
  type PrinterDto,
  type Selection,
} from "../api/backend";
import { toast } from "../ui/components";

export interface StatusMsg {
  ok: boolean;
  message: string;
}

export interface StoreState {
  printers: PrinterDto[];
  selection: Selection;
  mm: number;
  nLines: number;
  hotkeyEnabled: boolean;
  hotkeys: HotkeyDto[];
  miniVisible: boolean;
  miniScale: number;
  feedMm: number;
  status: StatusMsg | null;
  loading: boolean;
}

type Listener = (s: StoreState) => void;

const initial: StoreState = {
  printers: [],
  selection: "none",
  mm: 5,
  nLines: 3,
  hotkeyEnabled: true,
  hotkeys: [],
  miniVisible: false,
  miniScale: 1,
  feedMm: 140,
  status: null,
  loading: true,
};

class Store {
  private state: StoreState = { ...initial };
  private listeners = new Set<Listener>();
  private paperUnlisten: (() => void) | null = null;
  private miniUnlisten: (() => void) | null = null;
  private scaleUnlisten: (() => void) | null = null;

  subscribe(fn: Listener): () => void {
    this.listeners.add(fn);
    fn(this.state);
    return () => this.listeners.delete(fn);
  }

  get(): StoreState {
    return this.state;
  }

  private set(patch: Partial<StoreState>): void {
    this.state = { ...this.state, ...patch };
    for (const fn of this.listeners) fn(this.state);
  }

  /** Muat awal: state backend + daftar printer + auto-select sekali. */
  async load(): Promise<void> {
    try {
      const [ui, printers] = await Promise.all([api.getUiState(), api.listPrinters()]);
      let selection = ui.selection;
      if (selection === "none" && printers.length > 0) {
        const auto = await api.autoSelect();
        selection = auto.selection;
      }
      this.set({
        printers,
        selection,
        mm: ui.mm,
        nLines: ui.nLines,
        hotkeyEnabled: ui.hotkeyEnabled,
        hotkeys: ui.hotkeys,
        miniVisible: ui.miniVisible,
        miniScale: ui.miniScale ?? 1,
        feedMm: ui.feedMm ?? 140,
        loading: false,
      });
    } catch (e) {
      this.set({ loading: false, status: { ok: false, message: String(e) } });
    }
    if (!this.paperUnlisten) {
      this.paperUnlisten = await api.onPaperDone((r) => {
        this.set({ status: { ok: r.ok, message: r.message } });
        toast(r.message, r.ok ? "ok" : "err");
        void this.refreshPrinters();
      });
    }
    // Sinkron 2 arah: tray / hotkey / tombol di mini mengubah visibilitas
    // lewat backend → event ini yang mengupdate Pengaturan. Tanpa invoke
    // ulang (cukup set state) agar tidak loop.
    if (!this.miniUnlisten) {
      this.miniUnlisten = await api.onMiniChanged((v) => {
        this.set({ miniVisible: v });
      });
    }
    if (!this.scaleUnlisten) {
      this.scaleUnlisten = await api.onMiniScale((v) => {
        if (typeof v === "number" && isFinite(v)) this.set({ miniScale: v });
      });
    }
  }

  async refreshPrinters(): Promise<void> {
    try {
      this.set({ printers: await api.listPrinters() });
    } catch {
      /* biarkan daftar lama */
    }
  }

  async selectNamed(name: string): Promise<void> {
    const ui = await api.setSelection("named", name);
    this.set({ selection: ui.selection });
  }

  async setManualMode(on: boolean): Promise<void> {
    if (on) {
      const ui = await api.setSelection("manual", selName(this.state.selection));
      this.set({ selection: ui.selection });
    } else {
      // Kembali ke dropdown: pilih printer pertama bila ada.
      const first = this.state.printers[0]?.name ?? "";
      const ui = await api.setSelection(first ? "named" : "none", first);
      this.set({ selection: ui.selection });
    }
  }

  async setManualName(name: string): Promise<void> {
    const ui = await api.setSelection("manual", name);
    this.set({ selection: ui.selection });
  }

  manualActive(): boolean {
    return selKind(this.state.selection) === "manual";
  }

  /** Tombol aksi dikunci bila printer offline / belum dipilih. */
  canPrint(): boolean {
    return canPrintTarget(this.state.selection, this.state.printers);
  }

  selectedName(): string {
    return selName(this.state.selection);
  }

  async setMm(mm: number): Promise<void> {
    await api.setMm(mm);
    this.set({ mm });
  }

  async setNLines(n: number): Promise<void> {
    await api.setNLines(n);
    this.set({ nLines: n });
  }

  async setHotkeyEnabled(on: boolean): Promise<void> {
    await api.setHotkeyEnabled(on);
    this.set({ hotkeyEnabled: on });
  }

  async doPaper(action: PaperAction): Promise<void> {
    try {
      const r = await api.paper(action);
      this.set({ status: { ok: r.ok, message: r.message } });
    } catch (e) {
      const message = String(e);
      this.set({ status: { ok: false, message } });
      toast(message, "err");
    }
  }

  async setMiniScale(scale: number): Promise<void> {
    const v = await api.setMiniScale(scale);
    this.set({ miniScale: v });
  }

  async setFeedMm(feedMm: number): Promise<void> {
    const v = await api.setFeedMm(feedMm);
    this.set({ feedMm: v });
  }

  async setMini(visible: boolean): Promise<void> {
    await api.setMini(visible);
    this.set({ miniVisible: visible });
  }
}

export const store = new Store();
