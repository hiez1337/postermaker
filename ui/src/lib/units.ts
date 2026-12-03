import type { Settings, Unit } from "./types";

export const MM_PER_INCH = 25.4;

export const UNIT_LABEL: Record<Unit, string> = { mm: "мм", cm: "см", in: "дюйм", px: "px" };
export const UNIT_SHORT: Record<Unit, string> = { mm: "мм", cm: "см", in: "″", px: "px" };

/** DPI, по которому пиксели пересчитываются в миллиметры. */
export function pxDpi(s: Pick<Settings, "exportDpi">): number {
  return s.exportDpi > 0 ? s.exportDpi : 300;
}

export function toMm(v: number, unit: Unit, dpi: number): number {
  switch (unit) {
    case "mm": return v;
    case "cm": return v * 10;
    case "in": return v * MM_PER_INCH;
    case "px": return (v / dpi) * MM_PER_INCH;
  }
}

export function fromMm(mm: number, unit: Unit, dpi: number): number {
  switch (unit) {
    case "mm": return mm;
    case "cm": return mm / 10;
    case "in": return mm / MM_PER_INCH;
    case "px": return (mm / MM_PER_INCH) * dpi;
  }
}

/** Число без хвоста нулей: 12.50 -> "12.5". */
export function fmt(n: number, decimals = 2): string {
  if (!Number.isFinite(n)) return "—";
  return String(parseFloat(n.toFixed(decimals)));
}

export function decimalsFor(unit: Unit): number {
  return unit === "px" ? 0 : unit === "in" ? 2 : 1;
}

export function errMsg(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  try {
    return JSON.stringify(e);
  } catch {
    return "Неизвестная ошибка";
  }
}

export function baseName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

export function stemOf(path: string): string {
  const n = baseName(path);
  const i = n.lastIndexOf(".");
  return i > 0 ? n.slice(0, i) : n;
}

export function clamp(v: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, v));
}

/** «50x70», «50×70 см», «20x30in» -> размер в мм (по умолчанию см). Для командной палитры. */
export function parseSizeText(q: string): { wMm: number; hMm: number } | null {
  const m = q
    .trim()
    .toLowerCase()
    .replace(/,/g, ".")
    .match(/^(\d+(?:\.\d+)?)\s*[x×х]\s*(\d+(?:\.\d+)?)\s*(mm|мм|cm|см|in|дюйм)?$/);
  if (!m) return null;
  const unit: Unit = m[3] === "mm" || m[3] === "мм" ? "mm" : m[3] === "in" || m[3] === "дюйм" ? "in" : "cm";
  const w = toMm(parseFloat(m[1]), unit, 300);
  const h = toMm(parseFloat(m[2]), unit, 300);
  return w > 0 && h > 0 ? { wMm: w, hMm: h } : null;
}
