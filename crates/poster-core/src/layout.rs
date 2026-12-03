//! Раскладка постера на листы. Всё в миллиметрах, без зависимостей от GUI и изображений.
//!
//! Системы координат:
//! * «постер» — начало в левом верхнем углу постера;
//! * «бумага» — начало в левом верхнем углу листа.
//!
//! Каждый лист печатает окно постера размером с печатную область
//! (лист минус поля), соседние окна перекрываются на `overlap_mm`.

use crate::error::{CoreError, Result};
use crate::settings::{PosterSettings, ScaleMode};

const EPS: f64 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    pub fn intersect(&self, o: &Rect) -> Option<Rect> {
        let x0 = self.x.max(o.x);
        let y0 = self.y.max(o.y);
        let x1 = self.right().min(o.right());
        let y1 = self.bottom().min(o.bottom());
        if x1 - x0 > EPS && y1 - y0 > EPS {
            Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Sheet {
    /// Порядковый номер, с 1, слева направо и сверху вниз.
    pub index: usize,
    pub col: usize,
    pub row: usize,
    /// Какая часть постера печатается на листе (координаты постера).
    pub window: Rect,
    /// Куда это окно попадает на листе (координаты бумаги).
    pub paper_rect: Rect,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Layout {
    pub paper_width_mm: f64,
    pub paper_height_mm: f64,
    /// Печатная область листа (координаты бумаги).
    pub printable: Rect,
    pub cols: usize,
    pub rows: usize,
    pub step_x: f64,
    pub step_y: f64,
    pub poster_width_mm: f64,
    pub poster_height_mm: f64,
    /// Где изображение лежит на постере (координаты постера).
    pub image_rect: Rect,
    pub sheets: Vec<Sheet>,
}

/// Что вырезать из исходника и куда положить на листе.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blit {
    /// Область исходного изображения в пикселях.
    pub src: Rect,
    /// Область на листе в миллиметрах (координаты бумаги).
    pub dst: Rect,
}

pub struct PosterCalculator;

impl PosterCalculator {
    pub fn compute(s: &PosterSettings, image_px: (u32, u32)) -> Result<Layout> {
        let errs = s.validate();
        if !errs.is_empty() {
            return Err(CoreError::Invalid(errs));
        }
        if image_px.0 == 0 || image_px.1 == 0 {
            return Err(CoreError::Invalid(vec![
                "Изображение имеет нулевой размер".into()
            ]));
        }

        let (paper_w, paper_h) = s.paper_size_mm();
        let printable = Rect::new(
            s.margin_mm,
            s.margin_mm,
            paper_w - 2.0 * s.margin_mm,
            paper_h - 2.0 * s.margin_mm,
        );
        let step_x = printable.w - s.overlap_mm;
        let step_y = printable.h - s.overlap_mm;

        let cols = Self::count(s.poster_width_mm, printable.w, step_x);
        let rows = Self::count(s.poster_height_mm, printable.h, step_y);

        let mut sheets = Vec::with_capacity(cols * rows);
        for row in 0..rows {
            for col in 0..cols {
                let x0 = col as f64 * step_x;
                let y0 = row as f64 * step_y;
                let window = Rect::new(
                    x0,
                    y0,
                    printable.w.min(s.poster_width_mm - x0),
                    printable.h.min(s.poster_height_mm - y0),
                );
                sheets.push(Sheet {
                    index: row * cols + col + 1,
                    col,
                    row,
                    window,
                    paper_rect: Rect::new(printable.x, printable.y, window.w, window.h),
                });
            }
        }

        Ok(Layout {
            paper_width_mm: paper_w,
            paper_height_mm: paper_h,
            printable,
            cols,
            rows,
            step_x,
            step_y,
            poster_width_mm: s.poster_width_mm,
            poster_height_mm: s.poster_height_mm,
            image_rect: Self::image_rect(s, image_px),
            sheets,
        })
    }

    /// Сколько листов нужно, чтобы покрыть `total` мм при печатной области `printable`
    /// и шаге `step` (= printable - overlap).
    fn count(total: f64, printable: f64, step: f64) -> usize {
        if total <= printable + EPS {
            1
        } else {
            let n = ((total - (printable - step)) / step - EPS).ceil();
            (n as usize).max(1)
        }
    }

    /// Прямоугольник изображения на постере с учётом режима, масштаба и смещения.
    pub fn image_rect(s: &PosterSettings, image_px: (u32, u32)) -> Rect {
        let (iw, ih) = (image_px.0 as f64, image_px.1 as f64);
        let (pw, ph) = (s.poster_width_mm, s.poster_height_mm);
        let (w, h) = match s.scale_mode {
            ScaleMode::Stretch => (pw * s.image_zoom, ph * s.image_zoom),
            ScaleMode::Fit => {
                let k = (pw / iw).min(ph / ih) * s.image_zoom;
                (iw * k, ih * k)
            }
            ScaleMode::Fill => {
                let k = (pw / iw).max(ph / ih) * s.image_zoom;
                (iw * k, ih * k)
            }
        };
        Rect::new(
            (pw - w) / 2.0 + s.image_offset_x_mm,
            (ph - h) / 2.0 + s.image_offset_y_mm,
            w,
            h,
        )
    }

    /// Какую часть исходника печатать на листе. `None`, если окно листа целиком вне изображения.
    pub fn blit(layout: &Layout, sheet: &Sheet, image_px: (u32, u32)) -> Option<Blit> {
        let img = layout.image_rect;
        let vis = sheet.window.intersect(&img)?;
        let (iw, ih) = (image_px.0 as f64, image_px.1 as f64);
        let kx = iw / img.w;
        let ky = ih / img.h;
        let src = Rect::new(
            (vis.x - img.x) * kx,
            (vis.y - img.y) * ky,
            vis.w * kx,
            vis.h * ky,
        );
        let dst = Rect::new(
            sheet.paper_rect.x + (vis.x - sheet.window.x),
            sheet.paper_rect.y + (vis.y - sheet.window.y),
            vis.w,
            vis.h,
        );
        Some(Blit { src, dst })
    }

    /// Разрешение исходника при печати (пикс/дюйм), берётся минимум по осям.
    pub fn effective_dpi(layout: &Layout, image_px: (u32, u32)) -> f64 {
        let r = layout.image_rect;
        let dx = image_px.0 as f64 / (r.w / 25.4);
        let dy = image_px.1 as f64 / (r.h / 25.4);
        dx.min(dy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Orientation;

    fn base() -> PosterSettings {
        let mut s = PosterSettings::default();
        s.margin_mm = 0.0;
        s.overlap_mm = 0.0;
        s
    }

    #[test]
    fn exact_fit_is_2x2_without_overlap() {
        let mut s = base();
        s.poster_width_mm = 420.0;
        s.poster_height_mm = 594.0;
        let l = PosterCalculator::compute(&s, (1000, 1000)).unwrap();
        assert_eq!((l.cols, l.rows), (2, 2));
        assert_eq!(l.sheets.len(), 4);
        assert_eq!(l.sheets[3].index, 4);
        // последний лист заполнен целиком
        assert!((l.sheets[3].window.w - 210.0).abs() < 1e-9);
        assert!((l.sheets[3].window.h - 297.0).abs() < 1e-9);
    }

    #[test]
    fn tiny_float_noise_does_not_add_a_sheet() {
        let mut s = base();
        s.poster_width_mm = 210.0 * 3.0 + 1e-9;
        s.poster_height_mm = 297.0;
        let l = PosterCalculator::compute(&s, (100, 100)).unwrap();
        assert_eq!(l.cols, 3);
    }

    #[test]
    fn margin_and_overlap_change_grid() {
        let mut s = PosterSettings::default(); // margin 5, overlap 5 -> overlap задаём 10
        s.overlap_mm = 10.0;
        s.poster_width_mm = 500.0;
        s.poster_height_mm = 700.0;
        let l = PosterCalculator::compute(&s, (1000, 1400)).unwrap();
        // печатная область 200 x 287, шаг 190 x 277
        assert!((l.printable.w - 200.0).abs() < 1e-9);
        assert!((l.step_x - 190.0).abs() < 1e-9);
        assert_eq!((l.cols, l.rows), (3, 3));
        // последний столбец: x0 = 380, ширина = 500 - 380 = 120
        let last = &l.sheets[2];
        assert!((last.window.x - 380.0).abs() < 1e-9);
        assert!((last.window.w - 120.0).abs() < 1e-9);
        // соседние окна реально перекрываются на overlap
        let a = &l.sheets[0].window;
        let b = &l.sheets[1].window;
        assert!((a.right() - b.x - 10.0).abs() < 1e-9);
    }

    #[test]
    fn every_poster_point_is_covered() {
        let mut s = PosterSettings::default();
        s.overlap_mm = 7.5;
        s.poster_width_mm = 777.0;
        s.poster_height_mm = 913.0;
        let l = PosterCalculator::compute(&s, (100, 100)).unwrap();
        let max_r = l
            .sheets
            .iter()
            .map(|sh| sh.window.right())
            .fold(0.0, f64::max);
        let max_b = l
            .sheets
            .iter()
            .map(|sh| sh.window.bottom())
            .fold(0.0, f64::max);
        assert!((max_r - 777.0).abs() < 1e-9);
        assert!((max_b - 913.0).abs() < 1e-9);
        // минимальное число листов: на один меньше уже не покрывает постер
        let covered_x = (l.cols - 1) as f64 * l.step_x;
        assert!(covered_x + l.printable.w >= 777.0 - 1e-9);
        assert!((l.cols as f64 - 2.0) * l.step_x + l.printable.w < 777.0);
    }

    #[test]
    fn landscape_swaps_dimensions() {
        let mut s = base();
        s.orientation = Orientation::Landscape;
        s.poster_width_mm = 594.0;
        s.poster_height_mm = 420.0;
        let l = PosterCalculator::compute(&s, (10, 10)).unwrap();
        assert_eq!((l.paper_width_mm, l.paper_height_mm), (297.0, 210.0));
        assert_eq!((l.cols, l.rows), (2, 2));
    }

    #[test]
    fn single_sheet_when_poster_fits() {
        let mut s = base();
        s.poster_width_mm = 100.0;
        s.poster_height_mm = 100.0;
        let l = PosterCalculator::compute(&s, (10, 10)).unwrap();
        assert_eq!((l.cols, l.rows), (1, 1));
        assert!((l.sheets[0].window.w - 100.0).abs() < 1e-9);
    }

    #[test]
    fn fit_fill_stretch_rects() {
        let mut s = base();
        s.poster_width_mm = 400.0;
        s.poster_height_mm = 400.0;
        // широкое изображение 2:1
        s.scale_mode = ScaleMode::Fit;
        let r = PosterCalculator::image_rect(&s, (2000, 1000));
        assert!((r.w - 400.0).abs() < 1e-9 && (r.h - 200.0).abs() < 1e-9);
        assert!((r.y - 100.0).abs() < 1e-9);

        s.scale_mode = ScaleMode::Fill;
        let r = PosterCalculator::image_rect(&s, (2000, 1000));
        assert!((r.h - 400.0).abs() < 1e-9 && (r.w - 800.0).abs() < 1e-9);
        assert!((r.x + 200.0).abs() < 1e-9);

        s.scale_mode = ScaleMode::Stretch;
        let r = PosterCalculator::image_rect(&s, (2000, 1000));
        assert_eq!(r, Rect::new(0.0, 0.0, 400.0, 400.0));

        // смещение и зум
        s.scale_mode = ScaleMode::Fit;
        s.image_zoom = 2.0;
        s.image_offset_x_mm = 10.0;
        let r = PosterCalculator::image_rect(&s, (1000, 1000));
        assert!((r.w - 800.0).abs() < 1e-9);
        assert!((r.x - (-200.0 + 10.0)).abs() < 1e-9);
    }

    #[test]
    fn blit_maps_pixels_and_paper_coordinates() {
        let mut s = base();
        s.poster_width_mm = 420.0;
        s.poster_height_mm = 594.0;
        s.scale_mode = ScaleMode::Stretch;
        let l = PosterCalculator::compute(&s, (4200, 5940)).unwrap();
        // 10 пикселей на миллиметр
        let b = PosterCalculator::blit(&l, &l.sheets[3], (4200, 5940)).unwrap();
        assert!((b.src.x - 2100.0).abs() < 1e-6);
        assert!((b.src.y - 2970.0).abs() < 1e-6);
        assert!((b.src.w - 2100.0).abs() < 1e-6);
        assert!((b.dst.x - 0.0).abs() < 1e-9 && (b.dst.w - 210.0).abs() < 1e-9);
    }

    #[test]
    fn blit_handles_letterbox_and_offscreen_sheets() {
        let mut s = base();
        s.poster_width_mm = 420.0;
        s.poster_height_mm = 594.0;
        s.scale_mode = ScaleMode::Fit;
        // квадратное изображение: 420x420 по центру по вертикали, y от 87 до 507
        let l = PosterCalculator::compute(&s, (1000, 1000)).unwrap();
        let top_left = PosterCalculator::blit(&l, &l.sheets[0], (1000, 1000)).unwrap();
        // окно 0..297 по y пересекает изображение с y=87: на листе картинка сдвинута на 87 мм
        assert!((top_left.dst.y - 87.0).abs() < 1e-9);
        assert!((top_left.src.y - 0.0).abs() < 1e-9);

        // изображение, лежащее далеко вне постера: пересечений нет
        s.image_offset_x_mm = 5000.0;
        let l = PosterCalculator::compute(&s, (1000, 1000)).unwrap();
        assert!(PosterCalculator::blit(&l, &l.sheets[0], (1000, 1000)).is_none());
    }

    #[test]
    fn effective_dpi_is_sane() {
        let mut s = base();
        s.poster_width_mm = 254.0; // 10 дюймов
        s.poster_height_mm = 254.0;
        let l = PosterCalculator::compute(&s, (3000, 3000)).unwrap();
        assert!((PosterCalculator::effective_dpi(&l, (3000, 3000)) - 300.0).abs() < 1e-6);
    }

    #[test]
    fn invalid_settings_are_rejected() {
        let mut s = base();
        s.poster_width_mm = -5.0;
        assert!(matches!(
            PosterCalculator::compute(&s, (10, 10)),
            Err(CoreError::Invalid(_))
        ));
        let s = base();
        assert!(PosterCalculator::compute(&s, (0, 10)).is_err());
    }
}
