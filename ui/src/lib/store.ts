import { create } from "zustand";
import { api, dialogs } from "./api";
import { isProjectPath } from "./files";
import type {
  Accent, Bundle, ImageInfo, Preset, RecentItem, Settings, Theme, Toast, Tool,
} from "./types";
import { baseName, errMsg, stemOf } from "./units";

const HISTORY_LIMIT = 100;
/** Правки одного поля в течение этого времени сливаются в один шаг undo. */
const MERGE_MS = 800;

interface Snapshot {
  settings: Settings;
  imagePath: string | null;
}

interface ExportState {
  kind: "pdf" | "png";
  done: number;
  total: number;
}

interface Store {
  ready: boolean;
  settings: Settings;
  image: ImageInfo | null;
  bundle: Bundle | null;
  layoutError: string | null;
  busy: boolean;
  status: string;

  past: Snapshot[];
  future: Snapshot[];
  lastKey: string | null;
  lastAt: number;

  projectPath: string | null;
  dirty: boolean;

  showMarkup: boolean;
  tool: Tool;
  hoverSheet: number | null;
  fitNonce: number;
  paletteOpen: boolean;

  theme: Theme;
  accent: Accent;
  presets: Preset[];
  recent: RecentItem[];
  exporting: ExportState | null;
  toasts: Toast[];

  init: () => Promise<void>;
  update: (patch: Partial<Settings>, key?: string) => void;
  setPosterSize: (dim: "w" | "h", mm: number) => void;
  undo: () => void;
  redo: () => void;
  resetSettings: () => Promise<void>;

  openImage: (path: string) => Promise<void>;
  pickAndOpenImage: () => Promise<void>;
  openProject: (path?: string) => Promise<void>;
  saveProject: (saveAs?: boolean) => Promise<void>;
  openPath: (path: string) => Promise<void>;

  exportPdf: () => Promise<void>;
  exportPng: () => Promise<void>;
  cancelExport: () => void;

  savePreset: (name: string) => void;
  applyPreset: (name: string) => void;
  deletePreset: (name: string) => void;
  importPresetFile: () => Promise<void>;
  exportPresetFile: () => Promise<void>;

  toggleMarkup: () => void;
  setTool: (t: Tool) => void;
  setHover: (i: number | null) => void;
  requestFit: () => void;
  setPalette: (open: boolean) => void;
  setTheme: (t: Theme) => void;
  setAccent: (a: Accent) => void;
  toast: (kind: Toast["kind"], text: string) => void;
  dismissToast: (id: number) => void;
}

// --- localStorage ----------------------------------------------------------------------------

function readLS<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : fallback;
  } catch {
    return fallback;
  }
}

function writeLS(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    /* хранилище может быть недоступно — это не критично */
  }
}

function applyTheme(theme: Theme, accent: Accent) {
  document.documentElement.dataset.theme = theme;
  document.documentElement.dataset.accent = accent;
}

// --- Пересчёт раскладки (debounce + защита от устаревших ответов) -----------------------------

let recomputeTimer: ReturnType<typeof setTimeout> | undefined;
let recomputeId = 0;
let toastId = 0;

export const useStore = create<Store>()((set, get) => {
  const snap = (): Snapshot => ({
    settings: get().settings,
    imagePath: get().image?.path ?? null,
  });

  const scheduleRecompute = () => {
    clearTimeout(recomputeTimer);
    recomputeTimer = setTimeout(async () => {
      const { image, settings } = get();
      if (!image) {
        set({ bundle: null, layoutError: null });
        return;
      }
      const id = ++recomputeId;
      try {
        const bundle = await api.computeLayout(settings, image.width, image.height);
        if (id === recomputeId) set({ bundle, layoutError: null });
      } catch (e) {
        // Старую раскладку не убираем: пока человек печатает число, холст не должен мигать.
        if (id === recomputeId) set({ layoutError: errMsg(e) });
      }
    }, 40);
  };

  const pushRecent = (item: RecentItem) => {
    const recent = [item, ...get().recent.filter((r) => r.path !== item.path)].slice(0, 8);
    set({ recent });
    writeLS("pm.recent", recent);
  };

  /** Загружает изображение. `record: false` нужен для undo/redo и открытия проекта. */
  const loadImage = async (path: string, opts: { record: boolean; adaptSize: boolean }) => {
    set({ busy: true, status: `Загрузка ${baseName(path)}…` });
    try {
      const info = await api.openImage(path);
      const st = get();
      let settings = st.settings;
      if (opts.adaptSize && settings.keepAspect) {
        settings = {
          ...settings,
          posterHeightMm: (settings.posterWidthMm * info.height) / info.width,
          imageOffsetXMm: 0,
          imageOffsetYMm: 0,
        };
      }
      set({
        image: info,
        settings,
        busy: false,
        fitNonce: st.fitNonce + 1,
        status: `Изображение загружено: ${info.name} · ${info.width}×${info.height} px`,
        ...(opts.record
          ? { past: [...st.past, snap()].slice(-HISTORY_LIMIT), future: [], dirty: true, lastKey: null }
          : {}),
      });
      pushRecent({ path, name: info.name, kind: "image" });
      scheduleRecompute();
    } catch (e) {
      set({ busy: false, status: errMsg(e) });
      get().toast("error", errMsg(e));
    }
  };

  const restore = async (target: Snapshot) => {
    const current = get().image?.path ?? null;
    set({ settings: target.settings, lastKey: null, dirty: true });
    if (target.imagePath !== current) {
      if (target.imagePath) await loadImage(target.imagePath, { record: false, adaptSize: false });
      else set({ image: null, bundle: null });
    }
    scheduleRecompute();
  };

  const theme0 = readLS<Theme>("pm.theme", "dark");
  const accent0 = readLS<Accent>("pm.accent", "purple");

  return {
    ready: false,
    settings: {} as Settings, // заполняется в init(); до этого App показывает заставку
    image: null,
    bundle: null,
    layoutError: null,
    busy: false,
    status: "Запуск…",

    past: [],
    future: [],
    lastKey: null,
    lastAt: 0,

    projectPath: null,
    dirty: false,

    showMarkup: true,
    tool: "pan",
    hoverSheet: null,
    fitNonce: 0,
    paletteOpen: false,

    theme: theme0,
    accent: accent0,
    presets: readLS<Preset[]>("pm.presets", []),
    recent: readLS<RecentItem[]>("pm.recent", []),
    exporting: null,
    toasts: [],

    init: async () => {
      applyTheme(theme0, accent0);
      try {
        const settings = await api.defaultSettings();
        await api.onProgress((p) =>
          set((s) => (s.exporting ? { exporting: { ...s.exporting, ...p } } : {})),
        );
        set({ settings, ready: true, status: "Готов к работе" });
      } catch (e) {
        set({ ready: false, status: errMsg(e) });
        throw e;
      }
    },

    update: (patch, key) => {
      const st = get();
      const now = Date.now();
      const merge = key !== undefined && key === st.lastKey && now - st.lastAt < MERGE_MS;
      set({
        settings: { ...st.settings, ...patch },
        past: merge ? st.past : [...st.past, snap()].slice(-HISTORY_LIMIT),
        future: [],
        lastKey: key ?? null,
        lastAt: now,
        dirty: true,
      });
      scheduleRecompute();
    },

    setPosterSize: (dim, mm) => {
      const { settings, image } = get();
      let w = settings.posterWidthMm;
      let h = settings.posterHeightMm;
      if (dim === "w") {
        w = mm;
        if (settings.keepAspect && image) h = (mm * image.height) / image.width;
      } else {
        h = mm;
        if (settings.keepAspect && image) w = (mm * image.width) / image.height;
      }
      get().update({ posterWidthMm: w, posterHeightMm: h }, "poster-size");
    },

    undo: () => {
      const { past, future } = get();
      if (!past.length) return;
      const prev = past[past.length - 1];
      set({ past: past.slice(0, -1), future: [snap(), ...future] });
      void restore(prev);
    },

    redo: () => {
      const { past, future } = get();
      if (!future.length) return;
      const next = future[0];
      set({ future: future.slice(1), past: [...past, snap()] });
      void restore(next);
    },

    resetSettings: async () => {
      try {
        get().update(await api.defaultSettings());
        get().toast("info", "Настройки сброшены");
      } catch (e) {
        get().toast("error", errMsg(e));
      }
    },

    openImage: (path) => loadImage(path, { record: true, adaptSize: true }),

    pickAndOpenImage: async () => {
      const path = await dialogs.pickImage();
      if (path) await get().openImage(path);
    },

    openPath: async (path) => {
      if (isProjectPath(path)) await get().openProject(path);
      else await get().openImage(path);
    },

    openProject: async (given) => {
      const path = given ?? (await dialogs.pickProject());
      if (!path) return;
      try {
        const project = await api.loadProject(path);
        set({
          settings: project.settings,
          past: [],
          future: [],
          lastKey: null,
          projectPath: path,
          dirty: false,
          image: null,
          bundle: null,
        });
        if (project.imagePath) {
          await loadImage(project.imagePath, { record: false, adaptSize: false });
          set({ dirty: false });
        } else {
          get().toast("info", "В проекте нет изображения — откройте его заново");
        }
        pushRecent({ path, name: baseName(path), kind: "project" });
        set({ status: `Проект открыт: ${baseName(path)}` });
      } catch (e) {
        get().toast("error", errMsg(e));
      }
    },

    saveProject: async (saveAs = false) => {
      const { settings, image, projectPath } = get();
      let path = saveAs ? null : projectPath;
      if (!path) {
        path = await dialogs.saveProject(`${image ? stemOf(image.path) : "poster"}.postermaker.json`);
        if (!path) return;
      }
      try {
        await api.saveProject(path, image?.path ?? null, settings);
        set({ projectPath: path, dirty: false, status: `Проект сохранён: ${baseName(path)}` });
        pushRecent({ path, name: baseName(path), kind: "project" });
        get().toast("success", "Проект сохранён");
      } catch (e) {
        get().toast("error", errMsg(e));
      }
    },

    exportPdf: async () => {
      const { image, settings, bundle, layoutError } = get();
      if (!image) return get().toast("error", "Сначала откройте изображение");
      if (layoutError) return get().toast("error", layoutError);
      const path = await dialogs.savePdf(`${stemOf(image.path)}_poster.pdf`);
      if (!path) return;
      set({ exporting: { kind: "pdf", done: 0, total: bundle?.layout.sheets.length ?? 0 } });
      try {
        await api.exportPdf(settings, path, settings.exportDpi, settings.jpegQuality);
        set({ status: `Экспорт завершён: ${baseName(path)}` });
        get().toast("success", `PDF сохранён: ${baseName(path)}`);
      } catch (e) {
        const m = errMsg(e);
        get().toast(m.includes("отменена") ? "info" : "error", m);
      } finally {
        set({ exporting: null });
      }
    },

    exportPng: async () => {
      const { image, settings, bundle, layoutError } = get();
      if (!image) return get().toast("error", "Сначала откройте изображение");
      if (layoutError) return get().toast("error", layoutError);
      const dir = await dialogs.pickFolder();
      if (!dir) return;
      set({ exporting: { kind: "png", done: 0, total: bundle?.layout.sheets.length ?? 0 } });
      try {
        const n = await api.exportPng(settings, dir, stemOf(image.path), settings.exportDpi);
        set({ status: `Экспорт завершён: ${n} файлов` });
        get().toast("success", `Сохранено листов: ${n}`);
      } catch (e) {
        const m = errMsg(e);
        get().toast(m.includes("отменена") ? "info" : "error", m);
      } finally {
        set({ exporting: null });
      }
    },

    cancelExport: () => {
      void api.cancelExport();
    },

    savePreset: (name) => {
      const clean = name.trim();
      if (!clean) return;
      const presets = [...get().presets.filter((p) => p.name !== clean), { name: clean, settings: get().settings }];
      set({ presets });
      writeLS("pm.presets", presets);
      get().toast("success", `Пресет «${clean}» сохранён`);
    },

    applyPreset: (name) => {
      const p = get().presets.find((x) => x.name === name);
      if (!p) return;
      get().update(p.settings);
      get().toast("info", `Применён пресет «${name}»`);
    },

    deletePreset: (name) => {
      const presets = get().presets.filter((p) => p.name !== name);
      set({ presets });
      writeLS("pm.presets", presets);
    },

    importPresetFile: async () => {
      const path = await dialogs.pickProject();
      if (!path) return;
      try {
        get().update(await api.loadPreset(path));
        get().toast("success", `Пресет загружен: ${baseName(path)}`);
      } catch (e) {
        get().toast("error", errMsg(e));
      }
    },

    exportPresetFile: async () => {
      const path = await dialogs.savePreset("preset.json");
      if (!path) return;
      try {
        await api.savePreset(path, get().settings);
        get().toast("success", `Пресет сохранён: ${baseName(path)}`);
      } catch (e) {
        get().toast("error", errMsg(e));
      }
    },

    toggleMarkup: () => set((s) => ({ showMarkup: !s.showMarkup })),
    setTool: (tool) => set({ tool }),
    setHover: (hoverSheet) => {
      if (get().hoverSheet !== hoverSheet) set({ hoverSheet });
    },
    requestFit: () => set((s) => ({ fitNonce: s.fitNonce + 1 })),
    setPalette: (paletteOpen) => set({ paletteOpen }),

    setTheme: (theme) => {
      set({ theme });
      writeLS("pm.theme", theme);
      applyTheme(theme, get().accent);
    },
    setAccent: (accent) => {
      set({ accent });
      writeLS("pm.accent", accent);
      applyTheme(get().theme, accent);
    },

    toast: (kind, text) => {
      const id = ++toastId;
      set((s) => ({ toasts: [...s.toasts, { id, kind, text }].slice(-4) }));
      setTimeout(() => get().dismissToast(id), kind === "error" ? 7000 : 4000);
    },
    dismissToast: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
  };
});
