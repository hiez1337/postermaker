//! Экспорт листов в PNG и многостраничный PDF. Листы рендерятся параллельно (rayon),
//! прогресс сообщается колбэком, отмена — через `AtomicBool`.

use crate::error::{CoreError, Result};
use crate::layout::{Layout, PosterCalculator};
use crate::markup::sheet_markup;
use crate::pdfwriter::{write_pdf, PdfImage, PdfPage};
use crate::render::{render_blit, render_sheet};
use crate::settings::{parse_hex, PosterSettings};
use crate::{bundle, image_io};
use image::RgbImage;
use rayon::prelude::*;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct ExportOptions {
    /// 0 = «оригинал»: по разрешению исходника, но в пределах 72..600.
    pub dpi: u32,
    /// Качество JPEG внутри PDF, 10..100.
    pub jpeg_quality: u8,
}

/// Колбэк прогресса: (готово, всего).
pub type ProgressFn<'a> = &'a (dyn Fn(usize, usize) + Sync);

pub fn resolve_dpi(opts: &ExportOptions, layout: &Layout, image_px: (u32, u32)) -> f64 {
    if opts.dpi == 0 {
        PosterCalculator::effective_dpi(layout, image_px).clamp(72.0, 600.0)
    } else {
        opts.dpi as f64
    }
}

fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err(CoreError::Cancelled)
    } else {
        Ok(())
    }
}

/// Имя файла листа: `<stem>_page_<ряд>_<столбец>.png`, нумерация с 01.
pub fn sheet_file_name(stem: &str, row: usize, col: usize) -> String {
    format!("{stem}_page_{:02}_{:02}.png", row + 1, col + 1)
}

fn write_png(path: &Path, img: &RgbImage, dpi: f64) -> Result<()> {
    let file = File::create(path).map_err(|e| CoreError::Io(format!("{}: {e}", path.display())))?;
    let mut enc = png::Encoder::new(BufWriter::new(file), img.width(), img.height());
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let ppm = (dpi / 0.0254).round() as u32; // пикселей на метр
    enc.set_pixel_dims(Some(png::PixelDimensions {
        xppu: ppm,
        yppu: ppm,
        unit: png::Unit::Meter,
    }));
    let mut writer = enc
        .write_header()
        .map_err(|e| CoreError::Image(e.to_string()))?;
    writer
        .write_image_data(img.as_raw())
        .map_err(|e| CoreError::Image(e.to_string()))?;
    writer
        .finish()
        .map_err(|e| CoreError::Image(e.to_string()))?;
    Ok(())
}

/// Каждый лист — отдельный PNG с разметкой. Возвращает список созданных файлов.
pub fn export_pngs(
    img: &RgbImage,
    settings: &PosterSettings,
    dir: &Path,
    stem: &str,
    opts: ExportOptions,
    on_progress: ProgressFn,
    cancel: &AtomicBool,
) -> Result<Vec<PathBuf>> {
    let b = bundle::build_bundle(settings, img.dimensions())?;
    let layout = &b.layout;
    let dpi = resolve_dpi(&opts, layout, img.dimensions());
    std::fs::create_dir_all(dir).map_err(|e| CoreError::Io(format!("{}: {e}", dir.display())))?;

    let total = layout.sheets.len();
    let done = AtomicUsize::new(0);
    on_progress(0, total);

    layout
        .sheets
        .par_iter()
        .map(|sheet| -> Result<PathBuf> {
            check_cancel(cancel)?;
            let page = render_sheet(img, layout, settings, sheet, dpi)?;
            let path = dir.join(sheet_file_name(stem, sheet.row, sheet.col));
            write_png(&path, &page, dpi)?;
            on_progress(done.fetch_add(1, Ordering::Relaxed) + 1, total);
            Ok(path)
        })
        .collect()
}

/// Многостраничный PDF: изображение как JPEG, разметка векторная.
pub fn export_pdf(
    img: &RgbImage,
    settings: &PosterSettings,
    path: &Path,
    opts: ExportOptions,
    on_progress: ProgressFn,
    cancel: &AtomicBool,
) -> Result<()> {
    let b = bundle::build_bundle(settings, img.dimensions())?;
    let layout = &b.layout;
    let dpi = resolve_dpi(&opts, layout, img.dimensions());
    let bg = parse_hex(&settings.background_color).unwrap_or([255, 255, 255]);

    let total = layout.sheets.len();
    let done = AtomicUsize::new(0);
    on_progress(0, total);

    let pages: Vec<PdfPage> = layout
        .sheets
        .par_iter()
        .map(|sheet| -> Result<PdfPage> {
            check_cancel(cancel)?;
            let image = match PosterCalculator::blit(layout, sheet, img.dimensions()) {
                Some(blit) => match render_blit(img, &blit, dpi) {
                    Some((tile, _, _)) => Some(PdfImage {
                        jpeg: image_io::encode_jpeg(&tile, opts.jpeg_quality)?,
                        px_w: tile.width(),
                        px_h: tile.height(),
                        rect: blit.dst,
                    }),
                    None => None,
                },
                None => None,
            };
            on_progress(done.fetch_add(1, Ordering::Relaxed) + 1, total);
            Ok(PdfPage {
                width_mm: layout.paper_width_mm,
                height_mm: layout.paper_height_mm,
                background: Some((sheet.paper_rect, bg)),
                image,
                primitives: sheet_markup(layout, settings, sheet),
            })
        })
        .collect::<Result<Vec<_>>>()?;

    check_cancel(cancel)?;
    let file = File::create(path).map_err(|e| CoreError::Io(format!("{}: {e}", path.display())))?;
    write_pdf(BufWriter::new(file), &pages)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_zero_padded() {
        assert_eq!(sheet_file_name("poster", 0, 0), "poster_page_01_01.png");
        assert_eq!(sheet_file_name("poster", 9, 11), "poster_page_10_12.png");
    }

    #[test]
    fn dpi_resolution() {
        let s = PosterSettings::default();
        let layout = PosterCalculator::compute(&s, (6000, 8400)).unwrap();
        let fixed = ExportOptions {
            dpi: 300,
            jpeg_quality: 90,
        };
        assert_eq!(resolve_dpi(&fixed, &layout, (6000, 8400)), 300.0);
        let native = ExportOptions {
            dpi: 0,
            jpeg_quality: 90,
        };
        let d = resolve_dpi(&native, &layout, (6000, 8400));
        assert!((72.0..=600.0).contains(&d));
        // очень большое изображение: потолок 600
        assert_eq!(resolve_dpi(&native, &layout, (60000, 84000)), 600.0);
    }

    #[test]
    fn export_end_to_end() {
        let mut s = PosterSettings::default();
        s.poster_width_mm = 300.0;
        s.poster_height_mm = 400.0;
        s.overlap_mm = 10.0;
        let img = RgbImage::from_fn(300, 400, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 128])
        });
        let dir = std::env::temp_dir().join("postermaker_core_test");
        let _ = std::fs::remove_dir_all(&dir);
        let opts = ExportOptions {
            dpi: 50,
            jpeg_quality: 80,
        };
        let cancel = AtomicBool::new(false);
        let files = export_pngs(&img, &s, &dir, "t", opts, &|_, _| {}, &cancel).unwrap();
        assert_eq!(files.len(), 4);
        assert!(files.iter().all(|f| f.exists()));

        let pdf = dir.join("t.pdf");
        export_pdf(&img, &s, &pdf, opts, &|_, _| {}, &cancel).unwrap();
        let bytes = std::fs::read(&pdf).unwrap();
        assert!(bytes.starts_with(b"%PDF-1.4"));

        // отмена
        let cancelled = AtomicBool::new(true);
        let r = export_pdf(&img, &s, &dir.join("c.pdf"), opts, &|_, _| {}, &cancelled);
        assert_eq!(r, Err(CoreError::Cancelled));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
