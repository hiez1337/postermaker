//! Растеризация листов. Исходник режется по нужному фрагменту (crop), поэтому память
//! на лист зависит от размера листа, а не от размера всего постера.

use crate::error::{CoreError, Result};
use crate::layout::{Blit, Layout, PosterCalculator, Sheet};
use crate::markup::{sheet_markup, Primitive};
use crate::settings::{parse_hex, PosterSettings};
use crate::units::MM_PER_INCH;
use image::{imageops::FilterType, Rgb, RgbImage, RgbaImage};
use tiny_skia::{
    FillRule, IntSize, LineCap, Paint, PathBuilder, Pixmap, Stroke, StrokeDash, Transform,
};

pub fn mm_to_px(mm: f64, dpi: f64) -> f64 {
    mm / MM_PER_INCH * dpi
}

/// Размер страницы в пикселях при заданном DPI.
pub fn page_px(layout: &Layout, dpi: f64) -> (u32, u32) {
    (
        (mm_to_px(layout.paper_width_mm, dpi).round() as u32).max(1),
        (mm_to_px(layout.paper_height_mm, dpi).round() as u32).max(1),
    )
}

/// Вырезает область исходника и масштабирует её под размер на листе.
/// Возвращает картинку и целочисленную позицию её левого верхнего угла на странице (пиксели).
pub fn render_blit(img: &RgbImage, blit: &Blit, dpi: f64) -> Option<(RgbImage, i64, i64)> {
    let (iw, ih) = img.dimensions();
    let x0 = blit.src.x.floor().clamp(0.0, iw as f64) as u32;
    let y0 = blit.src.y.floor().clamp(0.0, ih as f64) as u32;
    let x1 = blit.src.right().ceil().clamp(0.0, iw as f64) as u32;
    let y1 = blit.src.bottom().ceil().clamp(0.0, ih as f64) as u32;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let crop = image::imageops::crop_imm(img, x0, y0, x1 - x0, y1 - y0).to_image();

    // Размер результата считаем из границ в мм, а не из ширины, чтобы
    // соседние листы не накапливали ошибку округления.
    let left = mm_to_px(blit.dst.x, dpi).round();
    let top = mm_to_px(blit.dst.y, dpi).round();
    let right = mm_to_px(blit.dst.right(), dpi).round();
    let bottom = mm_to_px(blit.dst.bottom(), dpi).round();
    let dw = ((right - left) as i64).max(1) as u32;
    let dh = ((bottom - top) as i64).max(1) as u32;

    // Если с пикселя до подрезки округление сдвинуло область, подправляем масштаб:
    // растягиваем вырезку ровно на целевой прямоугольник.
    let resized = if (crop.width(), crop.height()) == (dw, dh) {
        crop
    } else {
        image::imageops::resize(&crop, dw, dh, FilterType::Lanczos3)
    };
    Some((resized, left as i64, top as i64))
}

fn paint_for(color: &str) -> Paint<'static> {
    let c = parse_hex(color).unwrap_or([0, 0, 0]);
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], 255);
    p.anti_alias = true;
    p
}

fn draw_primitives(pix: &mut Pixmap, prims: &[Primitive], dpi: f64) {
    for prim in prims {
        match prim {
            Primitive::Line {
                x1,
                y1,
                x2,
                y2,
                width,
                color,
                dash,
            } => {
                let mut pb = PathBuilder::new();
                pb.move_to(mm_to_px(*x1, dpi) as f32, mm_to_px(*y1, dpi) as f32);
                pb.line_to(mm_to_px(*x2, dpi) as f32, mm_to_px(*y2, dpi) as f32);
                let Some(path) = pb.finish() else { continue };
                let mut stroke = Stroke {
                    width: (mm_to_px(*width, dpi) as f32).max(1.0),
                    line_cap: LineCap::Butt,
                    ..Stroke::default()
                };
                if let Some((a, b)) = dash {
                    stroke.dash = StrokeDash::new(
                        vec![mm_to_px(*a, dpi) as f32, mm_to_px(*b, dpi) as f32],
                        0.0,
                    );
                }
                pix.stroke_path(
                    &path,
                    &paint_for(color),
                    &stroke,
                    Transform::identity(),
                    None,
                );
            }
            Primitive::Circle {
                cx,
                cy,
                r,
                width,
                color,
                fill,
            } => {
                let Some(path) = PathBuilder::from_circle(
                    mm_to_px(*cx, dpi) as f32,
                    mm_to_px(*cy, dpi) as f32,
                    mm_to_px(*r, dpi) as f32,
                ) else {
                    continue;
                };
                let paint = paint_for(color);
                if *fill {
                    pix.fill_path(
                        &path,
                        &paint,
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
                let stroke = Stroke {
                    width: (mm_to_px(*width, dpi) as f32).max(1.0),
                    ..Stroke::default()
                };
                pix.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
            }
        }
    }
}

/// Полная растровая страница листа: фон, изображение и разметка.
pub fn render_sheet(
    img: &RgbImage,
    layout: &Layout,
    settings: &PosterSettings,
    sheet: &Sheet,
    dpi: f64,
) -> Result<RgbImage> {
    let (pw, ph) = page_px(layout, dpi);
    let mut page = RgbaImage::from_pixel(pw, ph, image::Rgba([255, 255, 255, 255]));

    // Фон окна постера (видим при режиме Fit, когда картинка не закрывает всё).
    let bg = parse_hex(&settings.background_color).unwrap_or([255, 255, 255]);
    let r = sheet.paper_rect;
    let bx0 = mm_to_px(r.x, dpi).round().max(0.0) as u32;
    let by0 = mm_to_px(r.y, dpi).round().max(0.0) as u32;
    let bx1 = (mm_to_px(r.right(), dpi).round() as u32).min(pw);
    let by1 = (mm_to_px(r.bottom(), dpi).round() as u32).min(ph);
    for y in by0..by1 {
        for x in bx0..bx1 {
            page.put_pixel(x, y, image::Rgba([bg[0], bg[1], bg[2], 255]));
        }
    }

    if let Some(blit) = PosterCalculator::blit(layout, sheet, img.dimensions()) {
        if let Some((tile, ox, oy)) = render_blit(img, &blit, dpi) {
            for (x, y, p) in tile.enumerate_pixels() {
                let (px, py) = (ox + x as i64, oy + y as i64);
                if px >= 0 && py >= 0 && (px as u32) < pw && (py as u32) < ph {
                    page.put_pixel(px as u32, py as u32, image::Rgba([p[0], p[1], p[2], 255]));
                }
            }
        }
    }

    let size = IntSize::from_wh(pw, ph)
        .ok_or_else(|| CoreError::Image("нулевой размер страницы".into()))?;
    let mut pix = Pixmap::from_vec(page.into_raw(), size)
        .ok_or_else(|| CoreError::Image("не удалось создать холст".into()))?;
    draw_primitives(&mut pix, &sheet_markup(layout, settings, sheet), dpi);

    let raw = pix.data();
    let mut out = RgbImage::new(pw, ph);
    for (i, p) in out.pixels_mut().enumerate() {
        *p = Rgb([raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2]]);
    }
    Ok(out)
}
