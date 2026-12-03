import type { Paper } from "./types";

export interface SizeTemplate {
  label: string;
  wMm: number;
  hMm: number;
}

/** Популярные размеры постеров (книжная ориентация). */
export const SIZE_TEMPLATES: SizeTemplate[] = [
  { label: "A2", wMm: 420, hMm: 594 },
  { label: "A1", wMm: 594, hMm: 841 },
  { label: "A0", wMm: 841, hMm: 1189 },
  { label: "40×60", wMm: 400, hMm: 600 },
  { label: "50×70", wMm: 500, hMm: 700 },
  { label: "60×90", wMm: 600, hMm: 900 },
  { label: "70×100", wMm: 700, hMm: 1000 },
];

export const PAPER_OPTIONS: { value: Paper; label: string }[] = [
  { value: "a5", label: "A5 · 148×210" },
  { value: "a4", label: "A4 · 210×297" },
  { value: "a3", label: "A3 · 297×420" },
  { value: "a2", label: "A2 · 420×594" },
  { value: "a1", label: "A1 · 594×841" },
  { value: "letter", label: "Letter · 216×279" },
  { value: "legal", label: "Legal · 216×356" },
  { value: "custom", label: "Свой размер" },
];

export const DPI_PRESETS: { value: number; label: string }[] = [
  { value: 100, label: "Низкое" },
  { value: 150, label: "Среднее" },
  { value: 300, label: "Высокое" },
  { value: 0, label: "Оригинал" },
];
