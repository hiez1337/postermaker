import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { SUPPORTED_EXT } from "./files";
import type { Bundle, ImageInfo, ProjectFile, Settings } from "./types";

/** Тонкая обёртка над командами Tauri (см. src-tauri/src/main.rs). */
export const api = {
  defaultSettings: () => invoke<Settings>("default_settings"),
  openImage: (path: string) => invoke<ImageInfo>("open_image", { path }),
  computeLayout: (settings: Settings, imageWidth: number, imageHeight: number) =>
    invoke<Bundle>("compute_layout", { settings, imageWidth, imageHeight }),
  exportPdf: (settings: Settings, path: string, dpi: number, jpegQuality: number) =>
    invoke<string>("export_pdf", { settings, path, dpi, jpegQuality }),
  exportPng: (settings: Settings, dir: string, stem: string, dpi: number) =>
    invoke<number>("export_png", { settings, dir, stem, dpi }),
  cancelExport: () => invoke<void>("cancel_export"),
  saveProject: (path: string, imagePath: string | null, settings: Settings) =>
    invoke<void>("save_project", { path, imagePath, settings }),
  loadProject: (path: string) => invoke<ProjectFile>("load_project", { path }),
  savePreset: (path: string, settings: Settings) => invoke<void>("save_preset", { path, settings }),
  loadPreset: (path: string) => invoke<Settings>("load_preset", { path }),
  onProgress: (cb: (p: { done: number; total: number }) => void) =>
    listen<{ done: number; total: number }>("export-progress", (e) => cb(e.payload)),
};

const JSON_FILTER = [{ name: "Проект PosterMaker", extensions: ["json"] }];

/** Диалоги выбора файлов. Возвращают путь или null, если пользователь отменил. */
export const dialogs = {
  async pickImage(): Promise<string | null> {
    const r = await open({
      multiple: false,
      filters: [{ name: "Изображения", extensions: SUPPORTED_EXT }],
    });
    return typeof r === "string" ? r : null;
  },
  async pickProject(): Promise<string | null> {
    const r = await open({ multiple: false, filters: JSON_FILTER });
    return typeof r === "string" ? r : null;
  },
  async pickFolder(): Promise<string | null> {
    const r = await open({ directory: true, multiple: false });
    return typeof r === "string" ? r : null;
  },
  saveProject: (defaultPath: string) => save({ defaultPath, filters: JSON_FILTER }),
  savePdf: (defaultPath: string) => save({ defaultPath, filters: [{ name: "PDF", extensions: ["pdf"] }] }),
  savePreset: (defaultPath: string) => save({ defaultPath, filters: JSON_FILTER }),
};
