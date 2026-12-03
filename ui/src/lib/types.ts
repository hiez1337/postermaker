// Типы зеркалят структуры Rust (serde, camelCase). Источник правды — poster-core.

export type Paper = "a5" | "a4" | "a3" | "a2" | "a1" | "letter" | "legal" | "custom";
export type Orientation = "portrait" | "landscape";
export type ScaleMode = "fit" | "fill" | "stretch";
export type MarkKind = "cross" | "corner" | "circle" | "none";
export type NumberPosition = "topLeft" | "topRight" | "bottomLeft" | "bottomRight";
export type Unit = "mm" | "cm" | "in" | "px";

export interface Settings {
  paper: Paper;
  customPaperWidthMm: number;
  customPaperHeightMm: number;
  orientation: Orientation;

  posterWidthMm: number;
  posterHeightMm: number;
  displayUnit: Unit;
  keepAspect: boolean;
  scaleMode: ScaleMode;
  imageZoom: number;
  imageOffsetXMm: number;
  imageOffsetYMm: number;
  backgroundColor: string;

  marginMm: number;
  overlapMm: number;

  cutLines: boolean;
  cutLineWidthMm: number;
  cutLineColor: string;
  marks: MarkKind;
  markSizeMm: number;
  markColor: string;
  numbers: boolean;
  numberSizeMm: number;
  numberColor: string;
  numberPosition: NumberPosition;
  unifyColors: boolean;
  commonColor: string;

  exportDpi: number;
  jpegQuality: number;
}

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Sheet {
  index: number;
  col: number;
  row: number;
  window: Rect;
  paperRect: Rect;
}

export interface Layout {
  paperWidthMm: number;
  paperHeightMm: number;
  printable: Rect;
  cols: number;
  rows: number;
  stepX: number;
  stepY: number;
  posterWidthMm: number;
  posterHeightMm: number;
  imageRect: Rect;
  sheets: Sheet[];
}

export type Primitive =
  | { kind: "line"; x1: number; y1: number; x2: number; y2: number; width: number; color: string; dash: [number, number] | null }
  | { kind: "circle"; cx: number; cy: number; r: number; width: number; color: string; fill: boolean };

export interface SheetMarkup {
  primitives: Primitive[];
  overlapZones: Rect[];
}

export interface Bundle {
  layout: Layout;
  sheets: SheetMarkup[];
  effectiveDpi: number;
  warnings: string[];
}

export interface ImageInfo {
  path: string;
  name: string;
  width: number;
  height: number;
  /** data URL с уменьшенной копией */
  preview: string;
}

export interface ProjectFile {
  version: number;
  imagePath: string | null;
  settings: Settings;
}

export type Theme = "dark" | "light";
export type Accent = "purple" | "blue" | "rose" | "green";
export type Tool = "pan" | "image";

export interface Preset {
  name: string;
  settings: Settings;
}

export interface RecentItem {
  path: string;
  name: string;
  kind: "image" | "project";
}

export interface Toast {
  id: number;
  kind: "info" | "success" | "error";
  text: string;
}
