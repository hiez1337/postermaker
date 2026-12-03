//! Разметка листа в виде векторных примитивов (координаты бумаги, мм).
//! Предпросмотр, PNG и PDF только рисуют этот список, поэтому на экране и на печати
//! результат совпадает. Цифры нумерации тоже переводятся в линии (штриховой шрифт),
//! так что внешние шрифты не нужны.

use crate::layout::{Layout, Rect, Sheet};
use crate::settings::{MarkKind, NumberPosition, PosterSettings};

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "camelCase"))]
pub enum Primitive {
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        width: f64,
        color: String,
        /// (штрих, пробел) в мм; `None` = сплошная линия.
        dash: Option<(f64, f64)>,
    },
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
        width: f64,
        color: String,
        fill: bool,
    },
}

fn line(
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    width: f64,
    color: &str,
    dash: Option<(f64, f64)>,
) -> Primitive {
    Primitive::Line {
        x1,
        y1,
        x2,
        y2,
        width,
        color: color.to_string(),
        dash,
    }
}

// --- Штриховой шрифт ----------------------------------------------------------------------
// Глиф задан в долях высоты: ширина цифры 0.6, высота 1.0, ось Y вниз.

const GLYPH_W: f64 = 0.6;
const GLYPH_GAP: f64 = 0.25;

type Seg = ((f64, f64), (f64, f64));

fn seven_segment(c: char) -> Option<&'static str> {
    // a — верх, b — верхняя правая, c — нижняя правая, d — низ, e — нижняя левая, f — верхняя левая, g — середина
    Some(match c {
        '0' => "abcdef",
        '1' => "bc",
        '2' => "abged",
        '3' => "abgcd",
        '4' => "fgbc",
        '5' => "afgcd",
        '6' => "afgedc",
        '7' => "abc",
        '8' => "abcdefg",
        '9' => "abcdfg",
        '-' => "g",
        _ => return None,
    })
}

fn segment(name: char) -> Seg {
    let w = GLYPH_W;
    match name {
        'a' => ((0.0, 0.0), (w, 0.0)),
        'b' => ((w, 0.0), (w, 0.5)),
        'c' => ((w, 0.5), (w, 1.0)),
        'd' => ((0.0, 1.0), (w, 1.0)),
        'e' => ((0.0, 0.5), (0.0, 1.0)),
        'f' => ((0.0, 0.0), (0.0, 0.5)),
        _ => ((0.0, 0.5), (w, 0.5)), // g
    }
}

fn glyph_segments(c: char) -> Vec<Seg> {
    if let Some(names) = seven_segment(c) {
        return names.chars().map(segment).collect();
    }
    match c {
        '(' => vec![
            ((0.35, 0.0), (0.12, 0.3)),
            ((0.12, 0.3), (0.12, 0.7)),
            ((0.12, 0.7), (0.35, 1.0)),
        ],
        ')' => vec![
            ((0.25, 0.0), (0.48, 0.3)),
            ((0.48, 0.3), (0.48, 0.7)),
            ((0.48, 0.7), (0.25, 1.0)),
        ],
        '/' => vec![((0.0, 1.0), (GLYPH_W, 0.0))],
        _ => vec![], // пробел и неизвестные символы
    }
}

/// Ширина строки при заданной высоте символов, мм.
pub fn text_width(text: &str, height: f64) -> f64 {
    let n = text.chars().count() as f64;
    if n == 0.0 {
        0.0
    } else {
        (n * GLYPH_W + (n - 1.0) * GLYPH_GAP) * height
    }
}

/// Строка -> линии. (x, y) — левый верхний угол текста.
pub fn text_lines(
    text: &str,
    x: f64,
    y: f64,
    height: f64,
    width: f64,
    color: &str,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    let mut cx = x;
    for c in text.chars() {
        for ((ax, ay), (bx, by)) in glyph_segments(c) {
            out.push(line(
                cx + ax * height,
                y + ay * height,
                cx + bx * height,
                y + by * height,
                width,
                color,
                None,
            ));
        }
        cx += (GLYPH_W + GLYPH_GAP) * height;
    }
    out
}

// --- Разметка листа -----------------------------------------------------------------------

/// Подпись листа: «5 (2-1)» = порядковый номер (ряд-столбец).
pub fn sheet_label(sheet: &Sheet) -> String {
    format!("{} ({}-{})", sheet.index, sheet.row + 1, sheet.col + 1)
}

pub fn sheet_markup(_layout: &Layout, s: &PosterSettings, sheet: &Sheet) -> Vec<Primitive> {
    let mut out = Vec::new();
    let r = sheet.paper_rect;
    let corners = [
        (r.x, r.y),
        (r.right(), r.y),
        (r.x, r.bottom()),
        (r.right(), r.bottom()),
    ];

    // Линии разреза: контур печатной части листа.
    if s.cut_lines {
        let c = s.cut_color();
        let w = s.cut_line_width_mm;
        let dash = Some((2.0, 1.5));
        out.push(line(r.x, r.y, r.right(), r.y, w, c, dash));
        out.push(line(r.right(), r.y, r.right(), r.bottom(), w, c, dash));
        out.push(line(r.right(), r.bottom(), r.x, r.bottom(), w, c, dash));
        out.push(line(r.x, r.bottom(), r.x, r.y, w, c, dash));
    }

    // Метки совмещения в углах окна листа.
    let m = s.mark_size_mm;
    let mw = s.cut_line_width_mm.max(0.25);
    let mc = s.mark_color();
    match s.marks {
        MarkKind::None => {}
        MarkKind::Cross => {
            for &(x, y) in &corners {
                out.push(line(x - m / 2.0, y, x + m / 2.0, y, mw, mc, None));
                out.push(line(x, y - m / 2.0, x, y + m / 2.0, mw, mc, None));
            }
        }
        MarkKind::Corner => {
            // Г-образные метки внутри окна, вдоль его сторон.
            for &(x, y) in &corners {
                let dx = if x <= r.x + 1e-9 { m } else { -m };
                let dy = if y <= r.y + 1e-9 { m } else { -m };
                out.push(line(x, y, x + dx, y, mw, mc, None));
                out.push(line(x, y, x, y + dy, mw, mc, None));
            }
        }
        MarkKind::Circle => {
            for &(x, y) in &corners {
                out.push(Primitive::Circle {
                    cx: x,
                    cy: y,
                    r: m / 2.0,
                    width: mw,
                    color: mc.to_string(),
                    fill: false,
                });
                out.push(line(x - m / 2.0, y, x + m / 2.0, y, mw * 0.6, mc, None));
                out.push(line(x, y - m / 2.0, x, y + m / 2.0, mw * 0.6, mc, None));
            }
        }
    }

    // Нумерация: в выбранном углу окна, с отступом.
    if s.numbers {
        let text = sheet_label(sheet);
        let h = s.number_size_mm;
        let tw = text_width(&text, h);
        let inset = (h * 0.8).max(2.0)
            + if s.marks == MarkKind::None {
                0.0
            } else {
                m / 2.0
            };
        let x = match s.number_position {
            NumberPosition::TopLeft | NumberPosition::BottomLeft => r.x + inset,
            _ => r.right() - inset - tw,
        };
        let y = match s.number_position {
            NumberPosition::TopLeft | NumberPosition::TopRight => r.y + inset,
            _ => r.bottom() - inset - h,
        };
        out.extend(text_lines(
            &text,
            x,
            y,
            h,
            (h * 0.1).max(0.2),
            s.number_color(),
        ));
    }

    out
}

/// Зоны перекрытия листа (координаты бумаги): полоса справа и полоса снизу,
/// если на этой стороне есть соседний лист. Нужны для подсветки в предпросмотре.
pub fn overlap_zones(layout: &Layout, s: &PosterSettings, sheet: &Sheet) -> Vec<Rect> {
    let mut z = Vec::new();
    let ov = s.overlap_mm;
    if ov <= 0.0 {
        return z;
    }
    let r = sheet.paper_rect;
    if sheet.col + 1 < layout.cols {
        z.push(Rect::new(r.right() - ov, r.y, ov, r.h));
    }
    if sheet.row + 1 < layout.rows {
        z.push(Rect::new(r.x, r.bottom() - ov, r.w, ov));
    }
    z
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::PosterCalculator;

    fn layout_for(s: &PosterSettings) -> Layout {
        PosterCalculator::compute(s, (1000, 1000)).unwrap()
    }

    #[test]
    fn text_has_expected_geometry() {
        // «8» = 7 сегментов, «1» = 2 сегмента
        assert_eq!(text_lines("8", 0.0, 0.0, 10.0, 0.2, "#000").len(), 7);
        assert_eq!(text_lines("1", 0.0, 0.0, 10.0, 0.2, "#000").len(), 2);
        assert_eq!(text_lines(" ", 0.0, 0.0, 10.0, 0.2, "#000").len(), 0);
        assert!((text_width("12", 10.0) - (2.0 * 0.6 + 0.25) * 10.0).abs() < 1e-9);
        assert_eq!(text_width("", 10.0), 0.0);
    }

    #[test]
    fn every_character_of_label_is_drawable() {
        // подпись состоит только из цифр, пробела, скобок и дефиса — у каждого есть глиф
        let mut s = PosterSettings::default();
        s.poster_width_mm = 900.0;
        s.poster_height_mm = 900.0;
        let l = layout_for(&s);
        for sh in &l.sheets {
            for c in sheet_label(sh).chars() {
                if c != ' ' {
                    assert!(!glyph_segments(c).is_empty(), "нет глифа для {c:?}");
                }
            }
        }
    }

    #[test]
    fn markup_respects_toggles() {
        let mut s = PosterSettings::default();
        s.poster_width_mm = 400.0;
        s.poster_height_mm = 400.0;
        let l = layout_for(&s);
        let all = sheet_markup(&l, &s, &l.sheets[0]);
        assert!(!all.is_empty());

        s.cut_lines = false;
        s.marks = MarkKind::None;
        s.numbers = false;
        assert!(sheet_markup(&l, &s, &l.sheets[0]).is_empty());

        s.cut_lines = true;
        assert_eq!(sheet_markup(&l, &s, &l.sheets[0]).len(), 4);

        s.cut_lines = false;
        s.marks = MarkKind::Cross;
        assert_eq!(sheet_markup(&l, &s, &l.sheets[0]).len(), 8);
        s.marks = MarkKind::Corner;
        assert_eq!(sheet_markup(&l, &s, &l.sheets[0]).len(), 8);
        s.marks = MarkKind::Circle;
        let c = sheet_markup(&l, &s, &l.sheets[0]);
        assert_eq!(
            c.iter()
                .filter(|p| matches!(p, Primitive::Circle { .. }))
                .count(),
            4
        );
    }

    #[test]
    fn unified_color_overrides_individual_colors() {
        let mut s = PosterSettings::default();
        s.unify_colors = true;
        s.common_color = "#123456".into();
        let l = layout_for(&s);
        for p in sheet_markup(&l, &s, &l.sheets[0]) {
            let c = match p {
                Primitive::Line { color, .. } => color,
                Primitive::Circle { color, .. } => color,
            };
            assert_eq!(c, "#123456");
        }
    }

    #[test]
    fn numbers_stay_inside_sheet_in_all_corners() {
        for pos in [
            NumberPosition::TopLeft,
            NumberPosition::TopRight,
            NumberPosition::BottomLeft,
            NumberPosition::BottomRight,
        ] {
            let mut s = PosterSettings::default();
            s.cut_lines = false;
            s.marks = MarkKind::None;
            s.number_position = pos;
            s.poster_width_mm = 900.0;
            s.poster_height_mm = 900.0;
            let l = layout_for(&s);
            let sh = &l.sheets[l.sheets.len() - 1];
            for p in sheet_markup(&l, &s, sh) {
                if let Primitive::Line { x1, y1, x2, y2, .. } = p {
                    for (x, y) in [(x1, y1), (x2, y2)] {
                        assert!(x >= 0.0 && x <= l.paper_width_mm, "{pos:?}: x={x}");
                        assert!(y >= 0.0 && y <= l.paper_height_mm, "{pos:?}: y={y}");
                    }
                }
            }
        }
    }

    #[test]
    fn overlap_zones_only_where_neighbors_exist() {
        let mut s = PosterSettings::default();
        s.overlap_mm = 10.0;
        s.poster_width_mm = 500.0;
        s.poster_height_mm = 700.0;
        let l = layout_for(&s);
        assert_eq!((l.cols, l.rows), (3, 3));
        let first = overlap_zones(&l, &s, &l.sheets[0]);
        assert_eq!(first.len(), 2);
        let last = overlap_zones(&l, &s, &l.sheets[8]);
        assert!(last.is_empty());
        s.overlap_mm = 0.0;
        assert!(overlap_zones(&l, &s, &l.sheets[0]).is_empty());
    }

    #[test]
    fn label_format() {
        let mut s = PosterSettings::default();
        s.poster_width_mm = 900.0;
        s.poster_height_mm = 900.0;
        let l = layout_for(&s);
        assert_eq!(sheet_label(&l.sheets[0]), "1 (1-1)");
        assert_eq!(
            sheet_label(&l.sheets[l.cols]),
            format!("{} (2-1)", l.cols + 1)
        );
    }
}
