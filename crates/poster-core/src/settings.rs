use crate::units::Unit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Paper {
    A5,
    A4,
    A3,
    A2,
    A1,
    Letter,
    Legal,
    Custom,
}

impl Paper {
    /// Размер в портретной ориентации, мм.
    pub fn size_mm(self, custom: (f64, f64)) -> (f64, f64) {
        match self {
            Paper::A5 => (148.0, 210.0),
            Paper::A4 => (210.0, 297.0),
            Paper::A3 => (297.0, 420.0),
            Paper::A2 => (420.0, 594.0),
            Paper::A1 => (594.0, 841.0),
            Paper::Letter => (215.9, 279.4),
            Paper::Legal => (215.9, 355.6),
            Paper::Custom => custom,
        }
    }

    pub fn parse(s: &str) -> Option<Paper> {
        match s.trim().to_lowercase().as_str() {
            "a5" => Some(Paper::A5),
            "a4" => Some(Paper::A4),
            "a3" => Some(Paper::A3),
            "a2" => Some(Paper::A2),
            "a1" => Some(Paper::A1),
            "letter" => Some(Paper::Letter),
            "legal" => Some(Paper::Legal),
            "custom" => Some(Paper::Custom),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Orientation {
    Portrait,
    Landscape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum ScaleMode {
    /// Изображение целиком внутри постера (возможны пустые поля).
    Fit,
    /// Изображение заполняет постер целиком (края обрезаются).
    Fill,
    /// Растянуть до размеров постера без сохранения пропорций.
    Stretch,
}

impl ScaleMode {
    pub fn parse(s: &str) -> Option<ScaleMode> {
        match s.trim().to_lowercase().as_str() {
            "fit" => Some(ScaleMode::Fit),
            "fill" => Some(ScaleMode::Fill),
            "stretch" => Some(ScaleMode::Stretch),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum MarkKind {
    Cross,
    Corner,
    Circle,
    None,
}

impl MarkKind {
    pub fn parse(s: &str) -> Option<MarkKind> {
        match s.trim().to_lowercase().as_str() {
            "cross" => Some(MarkKind::Cross),
            "corner" => Some(MarkKind::Corner),
            "circle" => Some(MarkKind::Circle),
            "none" | "off" => Some(MarkKind::None),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum NumberPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Все настройки проекта. Размеры хранятся в миллиметрах.
/// `serde(default)` позволяет читать старые файлы проектов после добавления новых полей.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", default))]
pub struct PosterSettings {
    // Бумага
    pub paper: Paper,
    pub custom_paper_width_mm: f64,
    pub custom_paper_height_mm: f64,
    pub orientation: Orientation,

    // Постер
    pub poster_width_mm: f64,
    pub poster_height_mm: f64,
    /// Единица, в которой пользователь видит размеры (на расчёты не влияет).
    pub display_unit: Unit,
    pub keep_aspect: bool,
    pub scale_mode: ScaleMode,
    /// Дополнительное увеличение изображения (>= 1.0 имеет смысл для Fit/Fill).
    pub image_zoom: f64,
    pub image_offset_x_mm: f64,
    pub image_offset_y_mm: f64,
    pub background_color: String,

    // Склейка
    /// Непечатаемое поле по краю каждого листа.
    pub margin_mm: f64,
    /// Перекрытие соседних листов.
    pub overlap_mm: f64,

    // Разметка
    pub cut_lines: bool,
    pub cut_line_width_mm: f64,
    pub cut_line_color: String,
    pub marks: MarkKind,
    pub mark_size_mm: f64,
    pub mark_color: String,
    pub numbers: bool,
    /// Высота цифр нумерации, мм.
    pub number_size_mm: f64,
    pub number_color: String,
    pub number_position: NumberPosition,
    /// Один цвет для всей разметки.
    pub unify_colors: bool,
    pub common_color: String,

    // Экспорт
    /// 0 = «оригинал» (по разрешению исходника, но не выше 600).
    pub export_dpi: u32,
    pub jpeg_quality: u8,
}

impl Default for PosterSettings {
    fn default() -> Self {
        Self {
            paper: Paper::A4,
            custom_paper_width_mm: 210.0,
            custom_paper_height_mm: 297.0,
            orientation: Orientation::Portrait,
            poster_width_mm: 500.0,
            poster_height_mm: 700.0,
            display_unit: Unit::Cm,
            keep_aspect: true,
            scale_mode: ScaleMode::Fit,
            image_zoom: 1.0,
            image_offset_x_mm: 0.0,
            image_offset_y_mm: 0.0,
            background_color: "#FFFFFF".into(),
            margin_mm: 5.0,
            overlap_mm: 5.0,
            cut_lines: true,
            cut_line_width_mm: 0.25,
            cut_line_color: "#FF0000".into(),
            marks: MarkKind::Cross,
            mark_size_mm: 6.0,
            mark_color: "#0000FF".into(),
            numbers: true,
            number_size_mm: 5.0,
            number_color: "#000000".into(),
            number_position: NumberPosition::BottomRight,
            unify_colors: false,
            common_color: "#E11D48".into(),
            export_dpi: 150,
            jpeg_quality: 90,
        }
    }
}

/// `#RRGGBB` или `#RGB` -> [r, g, b].
pub fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    match h.len() {
        6 => Some([byte(0)?, byte(2)?, byte(4)?]),
        3 => {
            let n = |i: usize| {
                u8::from_str_radix(h.get(i..i + 1)?, 16)
                    .ok()
                    .map(|v| v * 17)
            };
            Some([n(0)?, n(1)?, n(2)?])
        }
        _ => None,
    }
}

impl PosterSettings {
    /// Размер листа с учётом ориентации, мм.
    pub fn paper_size_mm(&self) -> (f64, f64) {
        let (w, h) = self
            .paper
            .size_mm((self.custom_paper_width_mm, self.custom_paper_height_mm));
        match self.orientation {
            Orientation::Portrait => (w, h),
            Orientation::Landscape => (h, w),
        }
    }

    pub fn cut_color(&self) -> &str {
        if self.unify_colors {
            &self.common_color
        } else {
            &self.cut_line_color
        }
    }
    pub fn mark_color(&self) -> &str {
        if self.unify_colors {
            &self.common_color
        } else {
            &self.mark_color
        }
    }
    pub fn number_color(&self) -> &str {
        if self.unify_colors {
            &self.common_color
        } else {
            &self.number_color
        }
    }

    /// Возвращает список проблем; пустой список = настройки корректны.
    pub fn validate(&self) -> Vec<String> {
        let mut e = Vec::new();
        let finite = |v: f64| v.is_finite();
        let pos = |name: &str, v: f64, e: &mut Vec<String>| {
            if !finite(v) || v <= 0.0 {
                e.push(format!("{name} должно быть больше нуля"));
            }
        };
        let non_neg = |name: &str, v: f64, e: &mut Vec<String>| {
            if !finite(v) || v < 0.0 {
                e.push(format!("{name} не может быть отрицательным"));
            }
        };
        pos("Ширина постера", self.poster_width_mm, &mut e);
        pos("Высота постера", self.poster_height_mm, &mut e);
        if self.paper == Paper::Custom {
            pos("Ширина листа", self.custom_paper_width_mm, &mut e);
            pos("Высота листа", self.custom_paper_height_mm, &mut e);
        }
        non_neg("Поле листа", self.margin_mm, &mut e);
        non_neg("Перекрытие", self.overlap_mm, &mut e);
        pos("Ширина линий разреза", self.cut_line_width_mm, &mut e);
        pos("Размер меток", self.mark_size_mm, &mut e);
        pos("Размер нумерации", self.number_size_mm, &mut e);
        pos("Масштаб изображения", self.image_zoom, &mut e);
        if !(10..=100).contains(&self.jpeg_quality) {
            e.push("Качество JPEG должно быть от 10 до 100".into());
        }
        if self.export_dpi != 0 && !(30..=1200).contains(&self.export_dpi) {
            e.push("DPI должен быть от 30 до 1200".into());
        }
        for (name, c) in [
            ("Цвет линий разреза", &self.cut_line_color),
            ("Цвет меток", &self.mark_color),
            ("Цвет нумерации", &self.number_color),
            ("Общий цвет разметки", &self.common_color),
            ("Цвет фона", &self.background_color),
        ] {
            if parse_hex(c).is_none() {
                e.push(format!("{name}: некорректный HEX-код «{c}»"));
            }
        }
        if e.is_empty() {
            let (pw, ph) = self.paper_size_mm();
            let printable_w = pw - 2.0 * self.margin_mm;
            let printable_h = ph - 2.0 * self.margin_mm;
            if printable_w <= 0.0 || printable_h <= 0.0 {
                e.push("Поля занимают весь лист — уменьшите поле листа".into());
            } else if self.overlap_mm >= printable_w.min(printable_h) {
                e.push("Перекрытие должно быть меньше печатной области листа".into());
            }
        }
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parsing() {
        assert_eq!(parse_hex("#FF0000"), Some([255, 0, 0]));
        assert_eq!(parse_hex("0a0B0c"), Some([10, 11, 12]));
        assert_eq!(parse_hex("#fff"), Some([255, 255, 255]));
        assert_eq!(parse_hex("#ggg"), None);
        assert_eq!(parse_hex("#12345"), None);
        assert_eq!(parse_hex(""), None);
    }

    #[test]
    fn defaults_are_valid() {
        assert!(PosterSettings::default().validate().is_empty());
    }

    #[test]
    fn orientation_swaps_paper() {
        let mut s = PosterSettings::default();
        assert_eq!(s.paper_size_mm(), (210.0, 297.0));
        s.orientation = Orientation::Landscape;
        assert_eq!(s.paper_size_mm(), (297.0, 210.0));
    }

    #[test]
    fn validation_catches_problems() {
        let mut s = PosterSettings::default();
        s.poster_width_mm = 0.0;
        s.cut_line_color = "red".into();
        let errs = s.validate();
        assert!(errs.iter().any(|m| m.contains("Ширина постера")));
        assert!(errs.iter().any(|m| m.contains("HEX")));

        let mut s = PosterSettings::default();
        s.overlap_mm = 250.0;
        assert!(s.validate().iter().any(|m| m.contains("Перекрытие")));

        let mut s = PosterSettings::default();
        s.margin_mm = 110.0;
        assert!(s.validate().iter().any(|m| m.contains("Поля")));
    }
}
