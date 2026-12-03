//! Единицы измерения. Внутри ядра всё хранится и считается в миллиметрах,
//! а см / дюймы / пиксели существуют только на границе (UI, CLI).

pub const MM_PER_INCH: f64 = 25.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Unit {
    Mm,
    Cm,
    In,
    Px,
}

impl Unit {
    /// Перевод значения в миллиметры. `dpi` нужен только для пикселей.
    pub fn to_mm(self, v: f64, dpi: f64) -> f64 {
        match self {
            Unit::Mm => v,
            Unit::Cm => v * 10.0,
            Unit::In => v * MM_PER_INCH,
            Unit::Px => v / dpi * MM_PER_INCH,
        }
    }

    pub fn from_mm(self, mm: f64, dpi: f64) -> f64 {
        match self {
            Unit::Mm => mm,
            Unit::Cm => mm / 10.0,
            Unit::In => mm / MM_PER_INCH,
            Unit::Px => mm / MM_PER_INCH * dpi,
        }
    }

    pub fn parse(s: &str) -> Option<Unit> {
        match s.trim().to_lowercase().as_str() {
            "mm" | "мм" => Some(Unit::Mm),
            "cm" | "см" => Some(Unit::Cm),
            "in" | "inch" | "\"" | "дюйм" => Some(Unit::In),
            "px" | "пикс" => Some(Unit::Px),
            _ => None,
        }
    }
}

/// Разбор строки вида `50x70cm`, `50×70`, `20x30in` в миллиметры.
/// Если единица не указана, берётся `default_unit`.
pub fn parse_size(s: &str, default_unit: Unit, dpi: f64) -> Result<(f64, f64), String> {
    let norm = s
        .trim()
        .to_lowercase()
        .replace(['×', 'х'], "x") // кириллическая «х»
        .replace(' ', "");
    let split_at = norm
        .char_indices()
        .find(|(_, c)| c.is_alphabetic() && *c != 'x')
        .map(|(i, _)| i)
        .unwrap_or(norm.len());
    let (nums, unit_str) = norm.split_at(split_at);
    let unit = if unit_str.is_empty() {
        default_unit
    } else {
        Unit::parse(unit_str)
            .ok_or_else(|| format!("Неизвестная единица измерения: «{unit_str}»"))?
    };
    let mut parts = nums.split('x');
    let w = parts.next().unwrap_or("").replace(',', ".").parse::<f64>();
    let h = parts.next().unwrap_or("").replace(',', ".").parse::<f64>();
    match (w, h, parts.next()) {
        (Ok(w), Ok(h), None) if w > 0.0 && h > 0.0 => Ok((unit.to_mm(w, dpi), unit.to_mm(h, dpi))),
        _ => Err(format!(
            "Не удалось разобрать размер «{s}». Пример: 50x70cm"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_roundtrip() {
        for u in [Unit::Mm, Unit::Cm, Unit::In, Unit::Px] {
            let mm = u.to_mm(12.5, 300.0);
            assert!((u.from_mm(mm, 300.0) - 12.5).abs() < 1e-9);
        }
        assert!((Unit::In.to_mm(1.0, 96.0) - 25.4).abs() < 1e-9);
        assert!((Unit::Px.to_mm(300.0, 300.0) - 25.4).abs() < 1e-9);
    }

    #[test]
    fn parses_sizes() {
        assert_eq!(
            parse_size("50x70cm", Unit::Mm, 150.0).unwrap(),
            (500.0, 700.0)
        );
        assert_eq!(
            parse_size("50 × 70", Unit::Cm, 150.0).unwrap(),
            (500.0, 700.0)
        );
        assert_eq!(
            parse_size("60х90см", Unit::Mm, 150.0).unwrap(),
            (600.0, 900.0)
        );
        let (w, _) = parse_size("10x20in", Unit::Mm, 150.0).unwrap();
        assert!((w - 254.0).abs() < 1e-9);
        assert!(parse_size("abc", Unit::Mm, 150.0).is_err());
        assert!(parse_size("-5x10", Unit::Mm, 150.0).is_err());
        assert!(parse_size("5x10x3", Unit::Mm, 150.0).is_err());
    }
}
