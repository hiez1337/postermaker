/** Расширения, которые умеет открывать ядро (см. poster_core::image_io::SUPPORTED_EXTENSIONS). */
export const SUPPORTED_EXT = ["jpg", "jpeg", "png", "bmp", "webp", "tif", "tiff", "gif"];

export function extOf(path: string): string {
  const i = path.lastIndexOf(".");
  return i < 0 ? "" : path.slice(i + 1).toLowerCase();
}

export function isImagePath(path: string): boolean {
  return SUPPORTED_EXT.includes(extOf(path));
}

export function isProjectPath(path: string): boolean {
  return extOf(path) === "json";
}
